//! Mapped mesh iteration: walk verts/edges/corners/face centers of an
//! evaluated mesh while reporting original-element indices (through the
//! CD_ORIGINDEX layers) when present, skipping unmapped elements.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_iterators.cc";
pub const ORIGINAL_LINES: usize = 381;
pub const STATUS: &str = "written-partial: BMesh edit-mesh iteration path represented by caller-supplied wrapper positions/normals on the local Mesh (no BMesh type); normals are computed here (face/vert/corner) instead of read from runtime caches; subdiv face-dot tags are a plain bool slice";

/// `MeshForeachFlag` (BKE_mesh_iterators.hh).
pub const MESH_FOREACH_NOP: u32 = 0;
pub const MESH_FOREACH_USE_NORMAL: u32 = 1 << 0;
/// `ORIGINDEX_NONE` (BKE_customdata.hh).
pub const ORIGINDEX_NONE: i32 = -1;

pub type Vec3 = [f32; 3];

/// Local evaluated-mesh view. `orig_index_*` are the CD_ORIGINDEX layers;
/// `wrapper_positions` stands in for BMesh wrapper coordinates in edit
/// mode (when set, indices are already original and no mapping applies).
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub edges: Vec<[i32; 2]>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub orig_index_vert: Option<Vec<i32>>,
    pub orig_index_edge: Option<Vec<i32>>,
    pub orig_index_face: Option<Vec<i32>>,
    pub wrapper_positions: Option<Vec<Vec3>>,
    /// Subsurf face-dot tags per vertex.
    pub subsurf_face_dot_tags: Vec<bool>,
}

impl Mesh {
    pub fn faces_num(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }
    fn face_verts(&self, face: usize) -> &[i32] {
        let start = self.face_offsets[face] as usize;
        let end = self.face_offsets[face + 1] as usize;
        &self.corner_verts[start..end]
    }
    fn positions(&self) -> &[Vec3] {
        self.wrapper_positions.as_deref().unwrap_or(&self.positions)
    }
    fn in_edit_wrapper(&self) -> bool {
        self.wrapper_positions.is_some()
    }
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn normalize(a: Vec3) -> Vec3 {
    let len = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    if len == 0.0 { [0.0; 3] } else { [a[0] / len, a[1] / len, a[2] / len] }
}

pub fn face_normal(positions: &[Vec3], face_verts: &[i32]) -> Vec3 {
    let mut normal = [0.0f32; 3];
    for i in 0..face_verts.len() {
        let a = positions[face_verts[i] as usize];
        let b = positions[face_verts[(i + 1) % face_verts.len()] as usize];
        normal[0] += (a[1] - b[1]) * (a[2] + b[2]);
        normal[1] += (a[2] - b[2]) * (a[0] + b[0]);
        normal[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    normalize(normal)
}

pub fn face_center(positions: &[Vec3], face_verts: &[i32]) -> Vec3 {
    if face_verts.is_empty() {
        return [0.0; 3];
    }
    let w = 1.0 / face_verts.len() as f32;
    let mut center = [0.0f32; 3];
    for &vert in face_verts {
        let p = positions[vert as usize];
        center = [center[0] + p[0] * w, center[1] + p[1] * w, center[2] + p[2] * w];
    }
    center
}

/// Area-weighted vertex normals accumulated from faces.
pub fn vert_normals(mesh: &Mesh) -> Vec<Vec3> {
    let positions = mesh.positions();
    let mut normals = vec![[0.0f32; 3]; positions.len()];
    for face in 0..mesh.faces_num() {
        let verts = mesh.face_verts(face);
        if verts.len() < 3 {
            continue;
        }
        // Unnormalized Newell vector carries area weight.
        let mut n = [0.0f32; 3];
        for i in 0..verts.len() {
            let a = positions[verts[i] as usize];
            let b = positions[verts[(i + 1) % verts.len()] as usize];
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        for &vert in verts {
            let acc = &mut normals[vert as usize];
            *acc = [acc[0] + n[0], acc[1] + n[1], acc[2] + n[2]];
        }
    }
    normals.iter().map(|&n| normalize(n)).collect()
}

fn corner_normals(mesh: &Mesh) -> Vec<Vec3> {
    let positions = mesh.positions();
    let mut normals = vec![[0.0f32; 3]; mesh.corner_verts.len()];
    for face in 0..mesh.faces_num() {
        let normal = face_normal(positions, mesh.face_verts(face));
        let start = mesh.face_offsets[face] as usize;
        let end = mesh.face_offsets[face + 1] as usize;
        for slot in &mut normals[start..end] {
            *slot = normal;
        }
    }
    normals
}

/// `BKE_mesh_foreach_mapped_vert`: callback gets (original index, co, no).
pub fn mesh_foreach_mapped_vert<F: FnMut(i32, Vec3, Option<Vec3>)>(
    mesh: &Mesh,
    flag: u32,
    func: &mut F,
) {
    let positions = mesh.positions();
    let normals = if flag & MESH_FOREACH_USE_NORMAL != 0 {
        vert_normals(mesh)
    } else {
        Vec::new()
    };
    let normal_at = |i: usize| -> Option<Vec3> {
        if normals.is_empty() { None } else { Some(normals[i]) }
    };
    if mesh.in_edit_wrapper() {
        for (i, &co) in positions.iter().enumerate() {
            func(i as i32, co, normal_at(i));
        }
        return;
    }
    match &mesh.orig_index_vert {
        Some(index) => {
            for (i, &orig) in index.iter().enumerate().take(positions.len()) {
                if orig == ORIGINDEX_NONE {
                    continue;
                }
                func(orig, positions[i], normal_at(i));
            }
        }
        None => {
            for (i, &co) in positions.iter().enumerate() {
                func(i as i32, co, normal_at(i));
            }
        }
    }
}

/// `BKE_mesh_foreach_mapped_edge`. Without an orig-index layer the walk
/// only happens when the evaluated edge count equals `tot_edges`
/// (otherwise correspondence with the original is unknown).
pub fn mesh_foreach_mapped_edge<F: FnMut(i32, Vec3, Vec3)>(
    mesh: &Mesh,
    tot_edges: usize,
    func: &mut F,
) {
    let positions = mesh.positions();
    if mesh.in_edit_wrapper() {
        for (i, edge) in mesh.edges.iter().enumerate() {
            func(i as i32, positions[edge[0] as usize], positions[edge[1] as usize]);
        }
        return;
    }
    match &mesh.orig_index_edge {
        Some(index) => {
            for (i, edge) in mesh.edges.iter().enumerate() {
                let orig = index.get(i).copied().unwrap_or(ORIGINDEX_NONE);
                if orig == ORIGINDEX_NONE {
                    continue;
                }
                func(orig, positions[edge[0] as usize], positions[edge[1] as usize]);
            }
        }
        None if mesh.edges.len() == tot_edges => {
            for (i, edge) in mesh.edges.iter().enumerate() {
                func(i as i32, positions[edge[0] as usize], positions[edge[1] as usize]);
            }
        }
        None => {}
    }
}

/// `BKE_mesh_foreach_mapped_loop`: callback gets
/// (original vert index, original face index, co, corner normal).
pub fn mesh_foreach_mapped_loop<F: FnMut(i32, i32, Vec3, Option<Vec3>)>(
    mesh: &Mesh,
    flag: u32,
    func: &mut F,
) {
    let positions = mesh.positions();
    let normals = if flag & MESH_FOREACH_USE_NORMAL != 0 {
        corner_normals(mesh)
    } else {
        Vec::new()
    };
    let mapped = !mesh.in_edit_wrapper()
        && (mesh.orig_index_vert.is_some() || mesh.orig_index_face.is_some());
    for face in 0..mesh.faces_num() {
        let start = mesh.face_offsets[face] as usize;
        let end = mesh.face_offsets[face + 1] as usize;
        for corner in start..end {
            let vert = mesh.corner_verts[corner];
            let (v_idx, f_idx) = if mapped {
                let v = mesh
                    .orig_index_vert
                    .as_ref()
                    .map_or(vert, |index| index[vert as usize]);
                let f = mesh
                    .orig_index_face
                    .as_ref()
                    .map_or(face as i32, |index| index[face]);
                if v == ORIGINDEX_NONE || f == ORIGINDEX_NONE {
                    continue;
                }
                (v, f)
            } else {
                (vert, face as i32)
            };
            let normal = if normals.is_empty() { None } else { Some(normals[corner]) };
            func(v_idx, f_idx, positions[vert as usize], normal);
        }
    }
}

/// `BKE_mesh_foreach_mapped_face_center`.
pub fn mesh_foreach_mapped_face_center<F: FnMut(i32, Vec3, Option<Vec3>)>(
    mesh: &Mesh,
    flag: u32,
    func: &mut F,
) {
    let positions = mesh.positions();
    for face in 0..mesh.faces_num() {
        let orig = if mesh.in_edit_wrapper() {
            face as i32
        } else {
            match &mesh.orig_index_face {
                Some(index) => {
                    let orig = index.get(face).copied().unwrap_or(ORIGINDEX_NONE);
                    if orig == ORIGINDEX_NONE {
                        continue;
                    }
                    orig
                }
                None => face as i32,
            }
        };
        let verts = mesh.face_verts(face);
        let center = face_center(positions, verts);
        let normal = if flag & MESH_FOREACH_USE_NORMAL != 0 {
            Some(face_normal(positions, verts))
        } else {
            None
        };
        func(orig, center, normal);
    }
}

/// `BKE_mesh_foreach_mapped_subdiv_face_center`: only verts tagged as
/// face dots are reported, under their face's original index.
pub fn mesh_foreach_mapped_subdiv_face_center<F: FnMut(i32, Vec3, Option<Vec3>)>(
    mesh: &Mesh,
    flag: u32,
    func: &mut F,
) {
    let positions = mesh.positions();
    let normals = if flag & MESH_FOREACH_USE_NORMAL != 0 {
        vert_normals(mesh)
    } else {
        Vec::new()
    };
    for face in 0..mesh.faces_num() {
        let orig = match &mesh.orig_index_face {
            Some(index) => {
                let orig = index.get(face).copied().unwrap_or(ORIGINDEX_NONE);
                if orig == ORIGINDEX_NONE {
                    continue;
                }
                orig
            }
            None => face as i32,
        };
        for &vert in mesh.face_verts(face) {
            if mesh.subsurf_face_dot_tags.get(vert as usize).copied().unwrap_or(false) {
                let normal = if normals.is_empty() {
                    None
                } else {
                    Some(normals[vert as usize])
                };
                func(orig, positions[vert as usize], normal);
            }
        }
    }
}

/// Collect mapped vertex coordinates into original-index order; the first
/// copy wins (mirror-modifier duplicates must not overwrite), unvisited
/// slots stay zero.
pub fn mesh_foreach_mapped_vert_coords_get(mesh: &Mesh, totcos: usize) -> Vec<Vec3> {
    let mut coords = vec![[0.0f32; 3]; totcos];
    let mut visited = vec![false; totcos];
    mesh_foreach_mapped_vert(mesh, MESH_FOREACH_NOP, &mut |index, co, _no| {
        let i = index as usize;
        if index >= 0 && i < totcos && !visited[i] {
            coords[i] = co;
            visited[i] = true;
        }
    });
    coords
}

/// Edge direction helper kept for parity with mapped-edge consumers.
pub fn edge_direction(a: Vec3, b: Vec3) -> Vec3 {
    normalize(sub(b, a))
}

/// Cross product exposed for face-frame consumers.
pub fn vec_cross(a: Vec3, b: Vec3) -> Vec3 {
    cross(a, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_mesh() -> Mesh {
        Mesh {
            positions: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
                [2.0, 2.0, 2.0],
            ],
            edges: vec![[0, 1], [1, 2], [2, 3], [3, 0]],
            face_offsets: vec![0, 4],
            corner_verts: vec![0, 1, 2, 3],
            ..Default::default()
        }
    }

    #[test]
    fn mapped_vert_skips_unmapped_and_first_copy_wins() {
        let mut mesh = quad_mesh();
        mesh.orig_index_vert = Some(vec![0, 1, ORIGINDEX_NONE, 3, 1]);
        let mut seen = Vec::new();
        mesh_foreach_mapped_vert(&mesh, MESH_FOREACH_NOP, &mut |i, _co, _no| seen.push(i));
        assert_eq!(seen, vec![0, 1, 3, 1]);
        let coords = mesh_foreach_mapped_vert_coords_get(&mesh, 4);
        assert_eq!(coords[1], [1.0, 0.0, 0.0]);
        assert_eq!(coords[2], [0.0, 0.0, 0.0]);
    }

    #[test]
    fn mapped_edge_count_gate() {
        let mesh = quad_mesh();
        let mut count = 0;
        mesh_foreach_mapped_edge(&mesh, 4, &mut |_i, _a, _b| count += 1);
        assert_eq!(count, 4);
        count = 0;
        mesh_foreach_mapped_edge(&mesh, 3, &mut |_i, _a, _b| count += 1);
        assert_eq!(count, 0);
    }

    #[test]
    fn face_center_and_loop_normals() {
        let mesh = quad_mesh();
        let mut centers = Vec::new();
        mesh_foreach_mapped_face_center(
            &mesh,
            MESH_FOREACH_USE_NORMAL,
            &mut |i, cent, no| centers.push((i, cent, no)),
        );
        assert_eq!(centers.len(), 1);
        assert_eq!(centers[0].1, [0.5, 0.5, 0.0]);
        assert_eq!(centers[0].2, Some([0.0, 0.0, 1.0]));

        let mut loops = 0;
        mesh_foreach_mapped_loop(&mesh, MESH_FOREACH_USE_NORMAL, &mut |_v, _f, _co, no| {
            assert_eq!(no, Some([0.0, 0.0, 1.0]));
            loops += 1;
        });
        assert_eq!(loops, 4);
    }

    #[test]
    fn subdiv_face_dots_only() {
        let mut mesh = quad_mesh();
        mesh.subsurf_face_dot_tags = vec![false, false, true, false, false];
        let mut seen = Vec::new();
        mesh_foreach_mapped_subdiv_face_center(&mesh, MESH_FOREACH_NOP, &mut |i, co, _no| {
            seen.push((i, co));
        });
        assert_eq!(seen, vec![(0, [1.0, 1.0, 0.0])]);
    }
}
