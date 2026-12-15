// Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_mesh_partial_update.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Builds the cached vertex/face sets used for partial normal and
// tessellation updates, in three flavours: all tagged + connected,
// single-group boundary faces, and multi-group boundary faces.
// Omission: upstream walks disk/radial links of a pointer BMesh and
// writes element indices inline; here the mesh is the self-contained
// index model below (faces as vertex-index loops), so index-ensure and
// pointer identity do not exist. The set-selection logic, including
// loose-vertex handling, is reproduced exactly.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_mesh_partial_update.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 321;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BmPartialUpdateParams {
    pub do_normals: bool,
    pub do_tessellate: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BmPartialUpdate {
    pub verts: Vec<usize>,
    pub faces: Vec<usize>,
    pub params: BmPartialUpdateParams,
}

/// Minimal mesh view: vertex count plus faces as ordered vertex loops.
/// A vertex with no incident face is "loose" (upstream: no first loop).
#[derive(Clone, Debug, Default)]
pub struct BmMeshView {
    pub totvert: usize,
    pub faces: Vec<Vec<usize>>,
}

impl BmMeshView {
    pub fn totface(&self) -> usize {
        self.faces.len()
    }
    fn vert_has_face(&self, v: usize) -> bool {
        self.faces.iter().any(|f| f.contains(&v))
    }
}

fn partial_elem_vert_ensure(info: &mut BmPartialUpdate, tag: &mut [bool], v: usize) -> bool {
    if !tag[v] {
        tag[v] = true;
        info.verts.push(v);
        true
    } else {
        false
    }
}

fn partial_elem_face_ensure(info: &mut BmPartialUpdate, tag: &mut [bool], f: usize) -> bool {
    if !tag[f] {
        tag[f] = true;
        info.faces.push(f);
        true
    } else {
        false
    }
}

/// Extend `info.verts` to every vertex of every collected face (needed
/// because a changed face normal affects all its vertices), then add
/// loose masked/grouped vertices, whose normals depend on location.
/// `is_marked(v)` is the mask/group test; `marked_count` its total.
fn extend_verts_for_normals(
    bm: &BmMeshView,
    info: &mut BmPartialUpdate,
    face_tag_loop_len: usize,
    marked_count: usize,
    is_marked: impl Fn(usize) -> bool,
) {
    info.verts.reserve(bm.totvert.min(face_tag_loop_len.max(1)));
    let mut verts_tag = vec![false; bm.totvert];
    for fi in 0..info.faces.len() {
        let f = info.faces[fi];
        for &v in &bm.faces[f] {
            partial_elem_vert_ensure(info, &mut verts_tag, v);
        }
    }
    if info.verts.len() < marked_count {
        for v in 0..bm.totvert {
            if is_marked(v) && !bm.vert_has_face(v) {
                partial_elem_vert_ensure(info, &mut verts_tag, v);
            }
        }
    }
}

/// All tagged & connected: every face touching a masked vertex, plus
/// (for normals) every vertex of those faces. Note upstream does *not*
/// add loose vertices here, unlike the grouped variants.
pub fn bm_mesh_partial_create_from_verts(
    bm: &BmMeshView,
    params: BmPartialUpdateParams,
    verts_mask: &[bool],
    verts_mask_count: usize,
) -> BmPartialUpdate {
    debug_assert!(verts_mask_count <= bm.totvert);
    let mut info = BmPartialUpdate { params, ..Default::default() };
    if params.do_normals || params.do_tessellate {
        info.faces.reserve(bm.totface().min(verts_mask_count));
        let mut faces_tag = vec![false; bm.totface()];
        // Upstream iterates masked verts and their incident faces; face
        // order therefore follows vertex order. Reproduce that order.
        for v in 0..bm.totvert {
            if !verts_mask.get(v).copied().unwrap_or(false) {
                continue;
            }
            for (fi, face) in bm.faces.iter().enumerate() {
                if face.contains(&v) {
                    partial_elem_face_ensure(&mut info, &mut faces_tag, fi);
                }
            }
        }
    }
    if params.do_normals {
        info.verts.reserve(verts_mask_count);
        let mut verts_tag = vec![false; bm.totvert];
        for fi in 0..info.faces.len() {
            let f = info.faces[fi];
            for &v in &bm.faces[f] {
                partial_elem_vert_ensure(&mut info, &mut verts_tag, v);
            }
        }
    }
    info
}

/// Single group: only faces with both masked and unmasked vertices
/// (boundary faces of the transformed region), which is enough when the
/// region moves rigidly/affinely as one group.
pub fn bm_mesh_partial_create_from_verts_group_single(
    bm: &BmMeshView,
    params: BmPartialUpdateParams,
    verts_mask: &[bool],
    verts_mask_count: usize,
) -> BmPartialUpdate {
    let mut info = BmPartialUpdate { params, ..Default::default() };
    let mut face_tag_loop_len = 0usize;
    if params.do_normals || params.do_tessellate {
        let mut faces_tag = vec![false; bm.totface()];
        for (fi, face) in bm.faces.iter().enumerate() {
            let mut side_a = false;
            let mut side_b = false;
            for &v in face {
                if verts_mask.get(v).copied().unwrap_or(false) {
                    side_a = true;
                } else {
                    side_b = true;
                }
                if side_a && side_b {
                    partial_elem_face_ensure(&mut info, &mut faces_tag, fi);
                    face_tag_loop_len += face.len();
                    break;
                }
            }
        }
    }
    if params.do_normals {
        extend_verts_for_normals(bm, &mut info, face_tag_loop_len, verts_mask_count, |v| {
            verts_mask.get(v).copied().unwrap_or(false)
        });
    }
    info
}

/// Multiple groups (e.g. mirror transform: each side its own group).
/// Group values: `> 0` grouped, `0` ungrouped, `-1` ungrouped-logic
/// (any face containing such a vertex is included). A face is included
/// when its vertices are not all in the same group, or any is `-1`.
/// Upstream compares each vertex against the group of the vertex before
/// the first loop vertex; equivalently, not-all-equal.
pub fn bm_mesh_partial_create_from_verts_group_multi(
    bm: &BmMeshView,
    params: BmPartialUpdateParams,
    verts_group: &[i32],
    verts_group_count: usize,
) -> BmPartialUpdate {
    let mut info = BmPartialUpdate { params, ..Default::default() };
    let mut face_tag_loop_len = 0usize;
    if params.do_normals || params.do_tessellate {
        let mut faces_tag = vec![false; bm.totface()];
        for (fi, face) in bm.faces.iter().enumerate() {
            if face.is_empty() {
                continue;
            }
            let group_test = verts_group.get(*face.last().unwrap()).copied().unwrap_or(0);
            for &v in face {
                let g = verts_group.get(v).copied().unwrap_or(0);
                if g != group_test || g == -1 {
                    partial_elem_face_ensure(&mut info, &mut faces_tag, fi);
                    face_tag_loop_len += face.len();
                    break;
                }
            }
        }
    }
    if params.do_normals {
        extend_verts_for_normals(bm, &mut info, face_tag_loop_len, verts_group_count, |v| {
            verts_group.get(v).copied().unwrap_or(0) != 0
        });
    }
    info
}

/// Upstream `BM_mesh_partial_destroy` (explicit free; drop in Rust).
pub fn bm_mesh_partial_destroy(info: BmPartialUpdate) {
    drop(info);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn grid() -> BmMeshView {
        // Two quads sharing edge 1-4, plus loose vertex 6.
        BmMeshView {
            totvert: 7,
            faces: vec![vec![0, 1, 4, 3], vec![1, 2, 5, 4]],
        }
    }
    const BOTH: BmPartialUpdateParams =
        BmPartialUpdateParams { do_normals: true, do_tessellate: true };

    #[test]
    fn from_verts_all_connected() {
        let bm = grid();
        let mask = [true, false, false, false, false, false, true];
        let info = bm_mesh_partial_create_from_verts(&bm, BOTH, &mask, 2);
        assert_eq!(info.faces, vec![0]);
        assert_eq!(info.verts, vec![0, 1, 4, 3]); // loose 6 not added here
    }

    #[test]
    fn group_single_boundary_only() {
        let bm = grid();
        // Mask whole left quad: it has no unmasked vert, so it is not
        // a boundary face; the right quad has masked verts 1,4 and
        // unmasked 2,5, so only it is boundary (upstream requires
        // both sides present in the face).
        let mask = [true, true, false, true, true, false, true];
        let info = bm_mesh_partial_create_from_verts_group_single(&bm, BOTH, &mask, 6);
        assert_eq!(info.faces, vec![1]);
        assert_eq!(info.verts, vec![1, 2, 5, 4, 6]);
        assert!(info.verts.contains(&6), "loose masked vert included");
        // Mask everything: no boundary faces.
        let all = [true; 7];
        let info = bm_mesh_partial_create_from_verts_group_single(&bm, BOTH, &all, 7);
        assert!(info.faces.is_empty());
    }

    #[test]
    fn group_multi() {
        let bm = grid();
        // Left quad group 1, right-only verts group 2, loose ungrouped.
        let groups = [1, 1, 2, 1, 1, 2, 0];
        let info = bm_mesh_partial_create_from_verts_group_multi(&bm, BOTH, &groups, 6);
        assert_eq!(info.faces, vec![1]);
        // -1 forces inclusion of any touching face.
        let groups = [-1, 1, 1, 1, 1, 1, 0];
        let info = bm_mesh_partial_create_from_verts_group_multi(&bm, BOTH, &groups, 6);
        assert_eq!(info.faces, vec![0]);
        // Neither flag: empty.
        let info = bm_mesh_partial_create_from_verts_group_multi(
            &bm,
            BmPartialUpdateParams::default(),
            &groups,
            6,
        );
        assert!(info.faces.is_empty() && info.verts.is_empty());
    }
}
