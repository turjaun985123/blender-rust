//! Rust port of upstream Blender file
//! `source/blender/bmesh/intern/bmesh_mesh_convert.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! Mesh <-> BMesh conversion API declarations. `Mesh`, `Main` and
//! `CustomData_MeshMasks` come from elsewhere in Blender; minimal local
//! copies keep this file self-contained, with miniature conversions
//! (positions, topology, select/hide/sharp/seam/material flags). The full
//! port with attributes and shape keys is `bmesh_mesh_convert_cc.rs`.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_mesh_convert.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 103;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const BM_ELEM_SELECT: u8 = 1 << 0;
pub const BM_ELEM_HIDDEN: u8 = 1 << 1;
pub const BM_ELEM_SEAM: u8 = 1 << 2;
pub const BM_ELEM_SMOOTH: u8 = 1 << 3;
pub const BM_ELEM_SELECT_UV: u8 = 1 << 5;

pub type Float3 = [f32; 3];

/// `CustomData_MeshMasks`: per-domain custom-data type masks. The mask
/// values are upstream `CD_MASK_*` bit sets; here they are carried
/// opaquely (the `.cc` port interprets layer names instead).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CustomDataMeshMasks {
    pub vmask: u64,
    pub emask: u64,
    pub pmask: u64,
    pub lmask: u64,
}

/// Selection-history entry (`MSelect`): type tag plus element index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MSelect {
    /// `ME_VSEL` / `ME_ESEL` / `ME_FSEL` values (1/2/4 upstream).
    pub sel_type: i16,
    pub index: i32,
}

pub const ME_VSEL: i16 = 1;
pub const ME_ESEL: i16 = 2;
pub const ME_FSEL: i16 = 4;

/// Minimal local `Mesh` (array-based, as upstream).
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub positions: Vec<Float3>,
    pub edges: Vec<[i32; 2]>,
    /// Face corner offsets, length `faces + 1` when present.
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub select_vert: Vec<bool>,
    pub select_edge: Vec<bool>,
    pub select_poly: Vec<bool>,
    pub hide_vert: Vec<bool>,
    pub hide_edge: Vec<bool>,
    pub hide_poly: Vec<bool>,
    pub sharp_edge: Vec<bool>,
    pub sharp_face: Vec<bool>,
    pub uv_seam: Vec<bool>,
    pub material_index: Vec<i32>,
    pub act_face: i32,
    pub mselect: Vec<MSelect>,
    /// Loose-element caches: `Some(false)` means "known none".
    pub loose_verts: Option<bool>,
    pub loose_edges: Option<bool>,
}

impl Mesh {
    pub fn verts_num(&self) -> i32 {
        self.positions.len() as i32
    }
    pub fn edges_num(&self) -> i32 {
        self.edges.len() as i32
    }
    pub fn corners_num(&self) -> i32 {
        self.corner_verts.len() as i32
    }
    pub fn faces_num(&self) -> i32 {
        if self.face_offsets.is_empty() {
            0
        } else {
            self.face_offsets.len() as i32 - 1
        }
    }
    /// Corner range of face `i`.
    pub fn face_range(&self, i: usize) -> std::ops::Range<usize> {
        self.face_offsets[i] as usize..self.face_offsets[i + 1] as usize
    }
}

/// Minimal local `Main`: only what object-remap needs (objects holding
/// vertex references), carried as index lists per object.
#[derive(Clone, Debug, Default)]
pub struct Main {
    pub object_vert_refs: Vec<Vec<i32>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMHeader {
    pub index: i32,
    pub htype: u8,
    pub hflag: u8,
}

impl BMHeader {
    pub fn flag_test(&self, flag: u8) -> bool {
        self.hflag & flag != 0
    }
    pub fn flag_enable(&mut self, flag: u8) {
        self.hflag |= flag;
    }
}

#[derive(Clone, Debug, Default)]
pub struct BMVert {
    pub head: BMHeader,
    pub co: Float3,
    pub no: Float3,
}

#[derive(Clone, Debug, Default)]
pub struct BMEdge {
    pub head: BMHeader,
    pub v1: usize,
    pub v2: usize,
}

#[derive(Clone, Debug, Default)]
pub struct BMLoop {
    pub head: BMHeader,
    pub v: usize,
    pub e: usize,
    pub f: usize,
}

#[derive(Clone, Debug, Default)]
pub struct BMFace {
    pub head: BMHeader,
    pub loops: Vec<usize>,
    pub no: Float3,
    pub mat_nr: i16,
}

/// Selection-history entry in BMesh terms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BMEditSelection {
    pub htype: u8,
    pub index: usize,
}

pub const BM_VERT: u8 = 1;
pub const BM_EDGE: u8 = 2;
pub const BM_FACE: u8 = 8;

/// Minimal local `BMesh`.
#[derive(Clone, Debug, Default)]
pub struct BMesh {
    pub verts: Vec<BMVert>,
    pub edges: Vec<BMEdge>,
    pub loops: Vec<BMLoop>,
    pub faces: Vec<BMFace>,
    pub totvertsel: i32,
    pub totedgesel: i32,
    pub totfacesel: i32,
    pub act_face: Option<usize>,
    pub selected: Vec<BMEditSelection>,
    pub shapenr: i32,
    pub uv_select_sync_valid: bool,
}

impl BMesh {
    pub fn totvert(&self) -> i32 {
        self.verts.len() as i32
    }
    pub fn totedge(&self) -> i32 {
        self.edges.len() as i32
    }
    pub fn totloop(&self) -> i32 {
        self.loops.len() as i32
    }
    pub fn totface(&self) -> i32 {
        self.faces.len() as i32
    }
}

/// `BM_attribute_stored_in_bmesh_builtin`: whether an attribute with this
/// name is stored in special BMesh flags/fields rather than custom data.
pub fn bm_attribute_stored_in_bmesh_builtin(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    if name.starts_with('.') {
        return matches!(
            name,
            ".edge_verts"
                | ".corner_vert"
                | ".corner_edge"
                | ".hide_vert"
                | ".hide_edge"
                | ".hide_poly"
                | ".select_vert"
                | ".select_edge"
                | ".select_poly"
                | ".uv_select_vert"
                | ".uv_select_edge"
                | ".uv_select_face"
        );
    }
    matches!(
        name,
        "position" | "uv_seam" | "material_index" | "sharp_face" | "sharp_edge"
    )
}

/// `BMeshFromMeshParams`.
#[derive(Clone, Copy, Debug, Default)]
pub struct BMeshFromMeshParams {
    pub calc_face_normal: bool,
    pub calc_vert_normal: bool,
    /// Add a vertex shape-key-index layer.
    pub add_key_index: bool,
    /// Set vertex coordinates from the shape key.
    pub use_shapekey: bool,
    /// Active shape key (index + 1).
    pub active_shapekey: i32,
    pub cd_mask_extra: CustomDataMeshMasks,
}

/// `BMeshToMeshParams`.
#[derive(Clone, Copy, Debug, Default)]
pub struct BMeshToMeshParams {
    /// Update object hook indices & vertex parents.
    pub calc_object_remap: bool,
    /// Re-assign shape-key indices (only when the BMesh keeps being used
    /// to update the mesh & shape key afterwards).
    pub update_shapekey_indices: bool,
    /// Copy `BMVert.co` directly to mesh positions instead of the basis
    /// shape key (used for reading undo data).
    pub active_shapekey_to_mvert: bool,
    pub cd_mask_extra: CustomDataMeshMasks,
}

fn face_normal(positions: &[Float3], verts: &[usize]) -> Float3 {
    // Newell's method, as in BM_face_calc_normal.
    let mut no = [0.0f32; 3];
    for i in 0..verts.len() {
        let a = positions[verts[i]];
        let b = positions[verts[(i + 1) % verts.len()]];
        no[0] += (a[1] - b[1]) * (a[2] + b[2]);
        no[1] += (a[2] - b[2]) * (a[0] + b[0]);
        no[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    let len = (no[0] * no[0] + no[1] * no[1] + no[2] * no[2]).sqrt();
    if len > 0.0 {
        no = [no[0] / len, no[1] / len, no[2] / len];
    }
    no
}

/// `BM_mesh_bm_from_me` (miniature): append `mesh` geometry to `bm`
/// (merging into existing data is supported upstream and here).
/// Does not calculate face normals unless `calc_face_normal` is set.
pub fn bm_mesh_bm_from_me(bm: &mut BMesh, mesh: &Mesh, params: &BMeshFromMeshParams) {
    let vert_offset = bm.verts.len();
    let edge_offset = bm.edges.len();

    for (i, &co) in mesh.positions.iter().enumerate() {
        let mut head = BMHeader {
            index: (vert_offset + i) as i32,
            htype: BM_VERT,
            hflag: 0,
        };
        if mesh.hide_vert.get(i) == Some(&true) {
            head.flag_enable(BM_ELEM_HIDDEN);
        }
        if mesh.select_vert.get(i) == Some(&true) && !head.flag_test(BM_ELEM_HIDDEN) {
            head.flag_enable(BM_ELEM_SELECT);
            bm.totvertsel += 1;
        }
        bm.verts.push(BMVert {
            head,
            co,
            no: [0.0; 3],
        });
    }
    for (i, &[v1, v2]) in mesh.edges.iter().enumerate() {
        let mut head = BMHeader {
            index: (edge_offset + i) as i32,
            htype: BM_EDGE,
            hflag: 0,
        };
        if mesh.uv_seam.get(i) == Some(&true) {
            head.flag_enable(BM_ELEM_SEAM);
        }
        if mesh.hide_edge.get(i) == Some(&true) {
            head.flag_enable(BM_ELEM_HIDDEN);
        }
        if mesh.sharp_edge.get(i) != Some(&true) {
            head.flag_enable(BM_ELEM_SMOOTH);
        }
        if mesh.select_edge.get(i) == Some(&true) && !head.flag_test(BM_ELEM_HIDDEN) {
            head.flag_enable(BM_ELEM_SELECT);
            bm.totedgesel += 1;
        }
        bm.edges.push(BMEdge {
            head,
            v1: vert_offset + v1 as usize,
            v2: vert_offset + v2 as usize,
        });
    }
    let mut ftable: Vec<Option<usize>> = vec![None; mesh.faces_num() as usize];
    for i in 0..mesh.faces_num() as usize {
        let range = mesh.face_range(i);
        if range.len() < 3 {
            continue; // Bad face: skipped, as upstream warns and continues.
        }
        let face_index = bm.faces.len();
        ftable[i] = Some(face_index);
        let mut loops = Vec::with_capacity(range.len());
        for j in range.clone() {
            loops.push(bm.loops.len());
            bm.loops.push(BMLoop {
                head: BMHeader {
                    index: bm.loops.len() as i32,
                    htype: 4,
                    hflag: 0,
                },
                v: vert_offset + mesh.corner_verts[j] as usize,
                e: edge_offset + mesh.corner_edges[j] as usize,
                f: face_index,
            });
        }
        let mut head = BMHeader {
            index: face_index as i32,
            htype: BM_FACE,
            hflag: 0,
        };
        if mesh.sharp_face.get(i) != Some(&true) {
            head.flag_enable(BM_ELEM_SMOOTH);
        }
        if mesh.hide_poly.get(i) == Some(&true) {
            head.flag_enable(BM_ELEM_HIDDEN);
        }
        if mesh.select_poly.get(i) == Some(&true) && !head.flag_test(BM_ELEM_HIDDEN) {
            head.flag_enable(BM_ELEM_SELECT);
            bm.totfacesel += 1;
        }
        let verts: Vec<usize> = range.map(|j| mesh.corner_verts[j] as usize).collect();
        let no = if params.calc_face_normal {
            face_normal(&mesh.positions, &verts)
        } else {
            [0.0; 3]
        };
        bm.faces.push(BMFace {
            head,
            loops,
            no,
            mat_nr: mesh.material_index.get(i).copied().unwrap_or(0) as i16,
        });
        if i as i32 == mesh.act_face {
            bm.act_face = Some(face_index);
        }
    }
    // Selection history from MSelect, clearing duplicates as upstream.
    if !mesh.mselect.is_empty() {
        let mut seen: Vec<(u8, usize)> = Vec::new();
        for msel in &mesh.mselect {
            let ele = match msel.sel_type {
                ME_VSEL => Some((BM_VERT, vert_offset + msel.index as usize)),
                ME_ESEL => Some((BM_EDGE, edge_offset + msel.index as usize)),
                ME_FSEL => ftable
                    .get(msel.index as usize)
                    .copied()
                    .flatten()
                    .map(|f| (BM_FACE, f)),
                _ => None,
            };
            if let Some((htype, index)) = ele {
                if !seen.contains(&(htype, index)) {
                    seen.push((htype, index));
                    bm.selected.push(BMEditSelection { htype, index });
                }
            }
        }
    } else {
        bm.selected.clear();
    }
}

/// Shared miniature body for the two `bm_to_me` variants.
fn bm_to_me_impl(bm: &BMesh, mesh: &mut Mesh, only_select_and_hide: bool) {
    *mesh = Mesh {
        act_face: -1,
        ..Default::default()
    };
    mesh.positions = bm.verts.iter().map(|v| v.co).collect();
    mesh.edges = bm
        .edges
        .iter()
        .map(|e| [e.v1 as i32, e.v2 as i32])
        .collect();
    mesh.face_offsets = Vec::with_capacity(bm.faces.len() + 1);
    mesh.face_offsets.push(0);
    for f in &bm.faces {
        for &l in &f.loops {
            mesh.corner_verts.push(bm.loops[l].v as i32);
            mesh.corner_edges.push(bm.loops[l].e as i32);
        }
        mesh.face_offsets.push(mesh.corner_verts.len() as i32);
    }
    let any = |flags: &[bool]| flags.iter().any(|&b| b);
    let select_vert: Vec<bool> = bm
        .verts
        .iter()
        .map(|v| v.head.flag_test(BM_ELEM_SELECT))
        .collect();
    if any(&select_vert) {
        mesh.select_vert = select_vert;
    }
    let hide_vert: Vec<bool> = bm
        .verts
        .iter()
        .map(|v| v.head.flag_test(BM_ELEM_HIDDEN))
        .collect();
    if any(&hide_vert) {
        mesh.hide_vert = hide_vert;
    }
    let select_edge: Vec<bool> = bm
        .edges
        .iter()
        .map(|e| e.head.flag_test(BM_ELEM_SELECT))
        .collect();
    if any(&select_edge) {
        mesh.select_edge = select_edge;
    }
    let hide_edge: Vec<bool> = bm
        .edges
        .iter()
        .map(|e| e.head.flag_test(BM_ELEM_HIDDEN))
        .collect();
    if any(&hide_edge) {
        mesh.hide_edge = hide_edge;
    }
    let select_poly: Vec<bool> = bm
        .faces
        .iter()
        .map(|f| f.head.flag_test(BM_ELEM_SELECT))
        .collect();
    if any(&select_poly) {
        mesh.select_poly = select_poly;
    }
    let hide_poly: Vec<bool> = bm
        .faces
        .iter()
        .map(|f| f.head.flag_test(BM_ELEM_HIDDEN))
        .collect();
    if any(&hide_poly) {
        mesh.hide_poly = hide_poly;
    }
    if !only_select_and_hide {
        let sharp_edge: Vec<bool> = bm
            .edges
            .iter()
            .map(|e| !e.head.flag_test(BM_ELEM_SMOOTH))
            .collect();
        if any(&sharp_edge) {
            mesh.sharp_edge = sharp_edge;
        }
        let uv_seam: Vec<bool> = bm
            .edges
            .iter()
            .map(|e| e.head.flag_test(BM_ELEM_SEAM))
            .collect();
        if any(&uv_seam) {
            mesh.uv_seam = uv_seam;
        }
        let sharp_face: Vec<bool> = bm
            .faces
            .iter()
            .map(|f| !f.head.flag_test(BM_ELEM_SMOOTH))
            .collect();
        if any(&sharp_face) {
            mesh.sharp_face = sharp_face;
        }
        if bm.faces.iter().any(|f| f.mat_nr != 0) {
            mesh.material_index = bm.faces.iter().map(|f| f.mat_nr as i32).collect();
        }
    }
    if let Some(f) = bm.act_face {
        mesh.act_face = f as i32;
    }
    mesh.mselect = bm
        .selected
        .iter()
        .map(|ese| MSelect {
            sel_type: match ese.htype {
                BM_VERT => ME_VSEL,
                BM_EDGE => ME_ESEL,
                _ => ME_FSEL,
            },
            index: ese.index as i32,
        })
        .collect();
    // Loose caches: tag "none" when every vert/edge is used.
    let mut vert_used = vec![false; bm.verts.len()];
    for e in &bm.edges {
        vert_used[e.v1] = true;
        vert_used[e.v2] = true;
    }
    if vert_used.iter().all(|&u| u) {
        mesh.loose_verts = Some(false);
    }
    let mut edge_used = vec![false; bm.edges.len()];
    for l in &bm.loops {
        edge_used[l.e] = true;
    }
    if edge_used.iter().all(|&u| u) {
        mesh.loose_edges = Some(false);
    }
}

/// `BM_mesh_bm_to_me` (miniature). `bmain` may be `None` when
/// `calc_object_remap` is not set.
pub fn bm_mesh_bm_to_me(
    _bmain: Option<&mut Main>,
    bm: &BMesh,
    mesh: &mut Mesh,
    _params: &BMeshToMeshParams,
) {
    bm_to_me_impl(bm, mesh, false);
}

/// `BM_mesh_bm_to_me_for_eval`: for the modifier stack; no shape keys,
/// vertex parents or selection-history maintenance upstream.
pub fn bm_mesh_bm_to_me_for_eval(
    bm: &BMesh,
    mesh: &mut Mesh,
    _cd_mask_extra: Option<&CustomDataMeshMasks>,
) {
    bm_to_me_impl(bm, mesh, false);
}

/// `BM_mesh_bm_to_me_only_select_and_hide`: positions, topology and
/// selection/visibility only.
pub fn bm_mesh_bm_to_me_only_select_and_hide(bm: &BMesh, mesh: &mut Mesh) {
    bm_to_me_impl(bm, mesh, true);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn triangle_mesh() -> Mesh {
        Mesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            edges: vec![[0, 1], [1, 2], [2, 0]],
            face_offsets: vec![0, 3],
            corner_verts: vec![0, 1, 2],
            corner_edges: vec![0, 1, 2],
            select_poly: vec![true],
            material_index: vec![2],
            act_face: 0,
            mselect: vec![MSelect {
                sel_type: ME_FSEL,
                index: 0,
            }],
            ..Default::default()
        }
    }

    #[test]
    fn builtin_attribute_names() {
        assert!(bm_attribute_stored_in_bmesh_builtin("position"));
        assert!(bm_attribute_stored_in_bmesh_builtin(".hide_vert"));
        assert!(!bm_attribute_stored_in_bmesh_builtin("color"));
        assert!(!bm_attribute_stored_in_bmesh_builtin(""));
        assert!(!bm_attribute_stored_in_bmesh_builtin(".custom"));
    }

    #[test]
    fn round_trip_triangle() {
        let mesh = triangle_mesh();
        let mut bm = BMesh::default();
        bm_mesh_bm_from_me(
            &mut bm,
            &mesh,
            &BMeshFromMeshParams {
                calc_face_normal: true,
                ..Default::default()
            },
        );
        assert_eq!(bm.totvert(), 3);
        assert_eq!(bm.totface(), 1);
        assert_eq!(bm.faces[0].no, [0.0, 0.0, 1.0]);
        assert_eq!(bm.faces[0].mat_nr, 2);
        assert_eq!(bm.act_face, Some(0));
        assert_eq!(bm.selected.len(), 1);

        let mut out = Mesh::default();
        bm_mesh_bm_to_me(None, &bm, &mut out, &BMeshToMeshParams::default());
        assert_eq!(out.positions, mesh.positions);
        assert_eq!(out.corner_verts, vec![0, 1, 2]);
        assert_eq!(out.select_poly, vec![true]);
        assert_eq!(out.material_index, vec![2]);
        assert_eq!(out.loose_verts, Some(false));
        assert_eq!(out.loose_edges, Some(false));
    }
}
