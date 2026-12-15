//! Mesh wrapper: a mesh may carry edit-mesh (BMesh) data or subdivision
//! data instead of plain mesh arrays, postponing conversion until the
//! arrays are actually needed. Accessors dispatch on the wrapper type.

use std::sync::Mutex;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_wrapper.cc";
pub const ORIGINAL_LINES: usize = 430;
pub const STATUS: &str = "written-partial: BMesh->Mesh conversion and OpenSubdiv CPU subdivision evaluation replaced by explicit array conversion from the edit-mesh stand-in; subdivision only handles level 0 / resolution < 3 / missing descriptor paths";

pub type Vec3 = [f32; 3];
pub type Mat4 = [[f32; 4]; 4];

pub const ME_WRAPPER_TYPE_MDATA: i32 = 0;
pub const ME_WRAPPER_TYPE_BMESH: i32 = 1;
pub const ME_WRAPPER_TYPE_SUBD: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshWrapperType {
    MData = ME_WRAPPER_TYPE_MDATA as isize,
    BMesh = ME_WRAPPER_TYPE_BMESH as isize,
    Subd = ME_WRAPPER_TYPE_SUBD as isize,
}

/// Plain mesh arrays.
#[derive(Clone, Debug, Default)]
pub struct MeshData {
    pub positions: Vec<Vec3>,
    pub edges: Vec<[i32; 2]>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub face_normals: Vec<Vec3>,
    pub orig_index_verts: Vec<i32>,
    pub orig_index_edges: Vec<i32>,
    pub orig_index_faces: Vec<i32>,
}

impl MeshData {
    pub fn verts_num(&self) -> usize {
        self.positions.len()
    }
    pub fn edges_num(&self) -> usize {
        self.edges.len()
    }
    pub fn faces_num(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }
    pub fn corners_num(&self) -> usize {
        self.corner_verts.len()
    }
}

/// Edit-mesh stand-in: element arrays plus cached derived data.
#[derive(Clone, Debug, Default)]
pub struct EditMeshData {
    pub vert_positions: Vec<Vec3>,
    pub edges: Vec<[i32; 2]>,
    pub faces: Vec<Vec<i32>>,
    /// Deformed positions overriding the edit mesh, when present.
    pub wrapper_vert_positions: Vec<Vec3>,
    pub cached_face_normals: Vec<Vec3>,
    pub cached_vert_normals: Vec<Vec3>,
    pub cached_face_centers: Vec<Vec3>,
    pub bounds: Option<(Vec3, Vec3)>,
    pub max_material_index: Option<i32>,
    pub used_material_indices: Vec<i32>,
}

impl EditMeshData {
    pub fn totvert(&self) -> usize {
        self.vert_positions.len()
    }
    pub fn totedge(&self) -> usize {
        self.edges.len()
    }
    pub fn totface(&self) -> usize {
        self.faces.len()
    }
    pub fn totloop(&self) -> usize {
        self.faces.iter().map(|f| f.len()).sum()
    }
}

#[derive(Clone, Debug, Default)]
pub struct SubsurfRuntimeData {
    pub level: i32,
    pub resolution: i32,
    pub use_optimal_display: bool,
    pub use_loop_normals: bool,
    /// Whether a subdivision descriptor could be built.
    pub descriptor_available: bool,
}

pub struct MeshWrapper {
    pub wrapper_type: MeshWrapperType,
    pub data: MeshData,
    pub edit_mesh: Option<Box<EditMeshData>>,
    pub is_original_bmesh: bool,
    pub deformed_only: bool,
    pub cd_mask_extra: u64,
    pub mesh_eval: Option<Box<MeshData>>,
    pub subsurf_runtime_data: Option<SubsurfRuntimeData>,
    pub bounds: Option<(Vec3, Vec3)>,
    pub max_material_index: Option<i32>,
    pub used_material_indices: Vec<i32>,
    eval_mutex: Mutex<()>,
}

impl Default for MeshWrapper {
    fn default() -> Self {
        MeshWrapper {
            wrapper_type: MeshWrapperType::MData,
            data: MeshData::default(),
            edit_mesh: None,
            is_original_bmesh: false,
            deformed_only: false,
            cd_mask_extra: 0,
            mesh_eval: None,
            subsurf_runtime_data: None,
            bounds: None,
            max_material_index: None,
            used_material_indices: Vec::new(),
            eval_mutex: Mutex::new(()),
        }
    }
}

fn compute_face_normals(data: &MeshData) -> Vec<Vec3> {
    let mut normals = Vec::new();
    for face in 0..data.faces_num() {
        let range = data.face_offsets[face] as usize..data.face_offsets[face + 1] as usize;
        let mut n = [0.0f32; 3];
        let corners: Vec<usize> = range.collect();
        for (i, &corner) in corners.iter().enumerate() {
            let prev = data.positions[data.corner_verts[corners[(i + corners.len() - 1) % corners.len()]] as usize];
            let curr = data.positions[data.corner_verts[corner] as usize];
            n[0] += (prev[1] - curr[1]) * (prev[2] + curr[2]);
            n[1] += (prev[2] - curr[2]) * (prev[0] + curr[0]);
            n[2] += (prev[0] - curr[0]) * (prev[1] + curr[1]);
        }
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        normals.push(if len == 0.0 {
            [0.0, 0.0, 1.0]
        } else {
            [n[0] / len, n[1] / len, n[2] / len]
        });
    }
    normals
}

/// Create a wrapper around edit-mesh data without converting it.
/// `settings` supplies parameters copied from the source mesh.
pub fn mesh_wrapper_from_editmesh(
    edit_mesh: EditMeshData,
    cd_mask_extra: Option<u64>,
    _settings: Option<&MeshData>,
) -> MeshWrapper {
    MeshWrapper {
        wrapper_type: MeshWrapperType::BMesh,
        data: MeshData::default(),
        edit_mesh: Some(Box::new(edit_mesh)),
        is_original_bmesh: true,
        deformed_only: true,
        cd_mask_extra: cd_mask_extra.unwrap_or(0),
        ..Default::default()
    }
}

/// Convert edit-mesh data to plain mesh arrays, once. Thread-safe via a
/// double-checked lock, as upstream.
pub fn mesh_wrapper_ensure_mdata(mesh: &mut MeshWrapper) {
    if mesh.wrapper_type == MeshWrapperType::MData {
        return;
    }
    let _guard = mesh.eval_mutex.lock().unwrap();
    if mesh.wrapper_type == MeshWrapperType::MData {
        return;
    }
    match mesh.wrapper_type {
        MeshWrapperType::BMesh => {
            let edit = mesh
                .edit_mesh
                .take()
                .expect("BMesh wrapper must hold edit mesh data");
            let mut data = MeshData {
                positions: edit.vert_positions.clone(),
                edges: edit.edges.clone(),
                face_offsets: vec![0],
                ..Default::default()
            };
            // Corner verts/edges from faces; build edge lookup.
            let mut edge_map: std::collections::HashMap<(i32, i32), i32> =
                std::collections::HashMap::new();
            for (i, edge) in edit.edges.iter().enumerate() {
                let key = if edge[0] < edge[1] {
                    (edge[0], edge[1])
                } else {
                    (edge[1], edge[0])
                };
                edge_map.insert(key, i as i32);
            }
            for face in &edit.faces {
                for (i, &vert) in face.iter().enumerate() {
                    data.corner_verts.push(vert);
                    let next = face[(i + 1) % face.len()];
                    let key = if vert < next {
                        (vert, next)
                    } else {
                        (next, vert)
                    };
                    data.corner_edges
                        .push(edge_map.get(&key).copied().unwrap_or(-1));
                }
                data.face_offsets.push(data.corner_verts.len() as i32);
            }
            // Default original-index layers.
            data.orig_index_verts = (0..data.verts_num() as i32).collect();
            data.orig_index_edges = (0..data.edges_num() as i32).collect();
            data.orig_index_faces = (0..data.faces_num() as i32).collect();
            data.face_normals = compute_face_normals(&data);

            if !edit.wrapper_vert_positions.is_empty() {
                data.positions = edit.wrapper_vert_positions.clone();
                mesh.is_original_bmesh = false;
            }
            if mesh.bounds.is_none() {
                mesh.bounds = edit.bounds;
            }
            if mesh.max_material_index.is_none() {
                mesh.max_material_index = edit.max_material_index;
            }
            if mesh.used_material_indices.is_empty() {
                mesh.used_material_indices = edit.used_material_indices.clone();
            }
            mesh.data = data;
        }
        MeshWrapperType::Subd => {
            // Upstream asserts this conversion never happens.
            debug_assert!(false, "subd wrapper must not convert to mdata");
        }
        MeshWrapperType::MData => unreachable!(),
    }
    mesh.wrapper_type = MeshWrapperType::MData;
}

pub fn mesh_wrapper_vert_coords(mesh: &MeshWrapper) -> Vec<Vec3> {
    match mesh.wrapper_type {
        MeshWrapperType::BMesh => mesh
            .edit_mesh
            .as_ref()
            .map(|edit| {
                if edit.wrapper_vert_positions.is_empty() {
                    edit.vert_positions.clone()
                } else {
                    edit.wrapper_vert_positions.clone()
                }
            })
            .unwrap_or_default(),
        MeshWrapperType::MData | MeshWrapperType::Subd => mesh.data.positions.clone(),
    }
}

pub fn mesh_wrapper_face_normals(mesh: &mut MeshWrapper) -> Vec<Vec3> {
    match mesh.wrapper_type {
        MeshWrapperType::BMesh => {
            let edit = mesh.edit_mesh.as_mut().expect("edit mesh present");
            if edit.cached_face_normals.is_empty() {
                // Build a temporary MeshData view to compute normals.
                let mut data = MeshData {
                    positions: edit.vert_positions.clone(),
                    face_offsets: vec![0],
                    ..Default::default()
                };
                for face in &edit.faces {
                    data.corner_verts.extend_from_slice(face);
                    data.face_offsets.push(data.corner_verts.len() as i32);
                }
                edit.cached_face_normals = compute_face_normals(&data);
            }
            edit.cached_face_normals.clone()
        }
        MeshWrapperType::MData | MeshWrapperType::Subd => {
            if mesh.data.face_normals.is_empty() && mesh.data.faces_num() > 0 {
                mesh.data.face_normals = compute_face_normals(&mesh.data);
            }
            mesh.data.face_normals.clone()
        }
    }
}

pub fn mesh_wrapper_tag_positions_changed(mesh: &mut MeshWrapper) {
    match mesh.wrapper_type {
        MeshWrapperType::BMesh => {
            if let Some(edit) = mesh.edit_mesh.as_mut() {
                edit.cached_vert_normals.clear();
                edit.cached_face_centers.clear();
                edit.cached_face_normals.clear();
                edit.bounds = None;
            }
        }
        MeshWrapperType::MData | MeshWrapperType::Subd => {
            mesh.data.face_normals.clear();
            mesh.bounds = None;
        }
    }
}

pub fn mesh_wrapper_vert_coords_copy(mesh: &MeshWrapper, positions: &mut [Vec3]) {
    let coords = mesh_wrapper_vert_coords(mesh);
    positions.copy_from_slice(&coords[..positions.len()]);
}

pub fn mesh_wrapper_vert_coords_copy_with_mat4(
    mesh: &MeshWrapper,
    vert_coords: &mut [Vec3],
    mat: &Mat4,
) {
    let coords = mesh_wrapper_vert_coords(mesh);
    debug_assert_eq!(vert_coords.len(), coords.len());
    for (dst, src) in vert_coords.iter_mut().zip(coords.iter()) {
        *dst = [
            mat[0][0] * src[0] + mat[0][1] * src[1] + mat[0][2] * src[2] + mat[0][3],
            mat[1][0] * src[0] + mat[1][1] * src[1] + mat[1][2] * src[2] + mat[1][3],
            mat[2][0] * src[0] + mat[2][1] * src[1] + mat[2][2] * src[2] + mat[2][3],
        ];
    }
}

pub fn mesh_wrapper_vert_len(mesh: &MeshWrapper) -> usize {
    match mesh.wrapper_type {
        MeshWrapperType::BMesh => mesh.edit_mesh.as_ref().map(|e| e.totvert()).unwrap_or(0),
        _ => mesh.data.verts_num(),
    }
}
pub fn mesh_wrapper_edge_len(mesh: &MeshWrapper) -> usize {
    match mesh.wrapper_type {
        MeshWrapperType::BMesh => mesh.edit_mesh.as_ref().map(|e| e.totedge()).unwrap_or(0),
        _ => mesh.data.edges_num(),
    }
}
pub fn mesh_wrapper_loop_len(mesh: &MeshWrapper) -> usize {
    match mesh.wrapper_type {
        MeshWrapperType::BMesh => mesh.edit_mesh.as_ref().map(|e| e.totloop()).unwrap_or(0),
        _ => mesh.data.corners_num(),
    }
}
pub fn mesh_wrapper_face_len(mesh: &MeshWrapper) -> usize {
    match mesh.wrapper_type {
        MeshWrapperType::BMesh => mesh.edit_mesh.as_ref().map(|e| e.totface()).unwrap_or(0),
        _ => mesh.data.faces_num(),
    }
}

/// Ensure subdivision evaluation. Returns true when the (possibly
/// subdivided) mesh is available in `mesh_eval` or the mesh itself.
/// Level 0, tiny resolution, or a missing descriptor all keep the
/// original mesh; actual subdivision needs OpenSubdiv (omitted).
pub fn mesh_wrapper_ensure_subdivision(mesh: &mut MeshWrapper) -> bool {
    let Some(runtime) = &mesh.subsurf_runtime_data else {
        return true; // No subdivision data: mesh itself is the result.
    };
    if mesh.wrapper_type == MeshWrapperType::Subd {
        return true;
    }
    let _guard = mesh.eval_mutex.lock().unwrap();
    if mesh.wrapper_type == MeshWrapperType::Subd {
        return true;
    }
    if runtime.level == 0 || runtime.resolution < 3 || !runtime.descriptor_available {
        mesh.wrapper_type = MeshWrapperType::Subd;
        return true;
    }
    // Real subdivision evaluation is not available in this file.
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edit_quad() -> EditMeshData {
        EditMeshData {
            vert_positions: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
            ],
            edges: vec![[0, 1], [1, 2], [2, 3], [3, 0]],
            faces: vec![vec![0, 1, 2, 3]],
            ..Default::default()
        }
    }

    #[test]
    fn wrapper_accessors_before_conversion() {
        let mut mesh = mesh_wrapper_from_editmesh(edit_quad(), None, None);
        assert_eq!(mesh.wrapper_type, MeshWrapperType::BMesh);
        assert_eq!(mesh_wrapper_vert_len(&mesh), 4);
        assert_eq!(mesh_wrapper_edge_len(&mesh), 4);
        assert_eq!(mesh_wrapper_loop_len(&mesh), 4);
        assert_eq!(mesh_wrapper_face_len(&mesh), 1);
        assert_eq!(mesh_wrapper_vert_coords(&mesh).len(), 4);
        let normals = mesh_wrapper_face_normals(&mut mesh);
        assert!((normals[0][2] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn ensure_mdata_converts_once() {
        let mut mesh = mesh_wrapper_from_editmesh(edit_quad(), Some(7), None);
        mesh_wrapper_ensure_mdata(&mut mesh);
        assert_eq!(mesh.wrapper_type, MeshWrapperType::MData);
        assert_eq!(mesh.data.corner_verts, vec![0, 1, 2, 3]);
        assert_eq!(mesh.data.corner_edges, vec![0, 1, 2, 3]);
        assert_eq!(mesh.data.orig_index_verts, vec![0, 1, 2, 3]);
        assert!(mesh.edit_mesh.is_none());
        // Second call is a no-op.
        mesh_wrapper_ensure_mdata(&mut mesh);
        assert_eq!(mesh_wrapper_vert_len(&mesh), 4);
    }

    #[test]
    fn coords_copy_with_matrix() {
        let mesh = mesh_wrapper_from_editmesh(edit_quad(), None, None);
        let mut out = vec![[0.0; 3]; 4];
        let mut mat = [[0.0; 4]; 4];
        for i in 0..4 {
            mat[i][i] = 1.0;
        }
        mat[0][3] = 10.0;
        mesh_wrapper_vert_coords_copy_with_mat4(&mesh, &mut out, &mat);
        assert_eq!(out[1], [11.0, 0.0, 0.0]);
    }

    #[test]
    fn subdivision_level_zero_keeps_mesh() {
        let mut mesh = MeshWrapper {
            subsurf_runtime_data: Some(SubsurfRuntimeData {
                level: 0,
                resolution: 4,
                descriptor_available: true,
                ..Default::default()
            }),
            ..Default::default()
        };
        assert!(mesh_wrapper_ensure_subdivision(&mut mesh));
        assert_eq!(mesh.wrapper_type, MeshWrapperType::Subd);
        assert!(mesh.mesh_eval.is_none());
    }
}
