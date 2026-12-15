//! Rust counterpart of upstream `usd_reader_mesh.hh`: mesh read-data
//! record and mesh reader declaration.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_mesh.hh";
pub const ORIGINAL_LINES: u32 = 154;
pub const STATUS: &str = "written";

use std::collections::HashMap;

/// `OB_MESH` from `DNA_object_types.h`; material slot cap `MAXMAT`.
pub const OB_MESH: i32 = 1;
pub const MAXMAT: usize = 32767 - 1;
/// Subsurf UV/boundary smoothing values (`DNA_modifier_types.h`).
pub const SUBSURF_UV_SMOOTH_NONE: i32 = 0;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS: i32 = 1;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_AND_JUNCTIONS: i32 = 2;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE: i32 = 3;
pub const SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES: i32 = 4;
pub const SUBSURF_UV_SMOOTH_ALL: i32 = 5;
pub const SUBSURF_BOUNDARY_SMOOTH_ALL: i32 = 0;
pub const SUBSURF_BOUNDARY_SMOOTH_PRESERVE_CORNERS: i32 = 1;

/// Raw arrays read from a `UsdGeomMesh` at one time sample.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UsdMeshReadData {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub face_indices: Vec<i32>,
    pub face_counts: Vec<i32>,
    pub normal_interpolation: String,
    pub orientation: String,
}

impl UsdMeshReadData {
    /// Build from prim arrays; `primvars:normals` wins over the plain
    /// normals attribute when present. Dangling face indices are dropped
    /// when there are no faces.
    pub fn new(
        positions: Vec<[f32; 3]>,
        face_indices: Vec<i32>,
        face_counts: Vec<i32>,
        normals_attr: (Vec<[f32; 3]>, String),
        normals_primvar: Option<(Vec<[f32; 3]>, String)>,
        orientation: String,
    ) -> Self {
        let (normals, normal_interpolation) = match normals_primvar {
            Some(pair) => pair,
            None => normals_attr,
        };
        let face_indices = if face_counts.is_empty() { Vec::new() } else { face_indices };
        Self {
            positions,
            normals,
            face_indices,
            face_counts,
            normal_interpolation,
            orientation,
        }
    }
}

/// A geom subset (face set) with an optional bound material.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GeomSubset {
    pub name: String,
    pub element_type: String,
    pub indices: Vec<i32>,
    /// Bound material path per purpose token.
    pub bound_materials: Vec<(String, String)>,
}

/// A mesh primvar as read for custom-data conversion.
#[derive(Debug, Clone, PartialEq)]
pub struct MeshPrimvar {
    pub name: String,
    pub type_name: String,
    pub interpolation: String,
    pub is_array: bool,
    pub might_be_time_varying: bool,
    pub float2_values: Vec<[f32; 2]>,
    pub generic_values: Vec<f32>,
}

/// Stand-in Blender mesh.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BlenderMesh {
    pub name: String,
    pub positions: Vec<[f32; 3]>,
    /// Corner vertex indices.
    pub corner_verts: Vec<i32>,
    /// Face corner offsets plus trailing total.
    pub face_offsets: Vec<i32>,
    pub edges: Vec<[i32; 2]>,
    pub material_indices: Vec<i32>,
    pub material_slots: Vec<Option<String>>,
    pub active_material_slot: i32,
    pub corner_normals: Option<Vec<[f32; 3]>>,
    pub vert_normals: Option<Vec<[f32; 3]>>,
    pub uv_layers: HashMap<String, Vec<[f32; 2]>>,
    pub active_uv: Option<String>,
    pub default_uv: Option<String>,
    pub active_color: Option<String>,
    pub default_color: Option<String>,
    pub crease_vert: Option<Vec<f32>>,
    pub crease_edge: Option<Vec<f32>>,
    pub velocity: Option<Vec<[f32; 3]>>,
    pub generic_attributes: HashMap<String, Vec<f32>>,
    pub topology_tagged_changed: bool,
    pub positions_tagged_changed: bool,
    pub validated: bool,
}

impl BlenderMesh {
    pub fn verts_num(&self) -> usize {
        self.positions.len()
    }
    pub fn faces_num(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }
    pub fn corners_num(&self) -> usize {
        self.corner_verts.len()
    }
    pub fn face_range(&self, i: usize) -> std::ops::Range<usize> {
        self.face_offsets[i] as usize..self.face_offsets[i + 1] as usize
    }
    /// Rebuild the edge list from face corners (unique, ordered pairs).
    pub fn calc_edges(&mut self) {
        let mut edges: Vec<[i32; 2]> = Vec::new();
        for face in 0..self.faces_num() {
            let range = self.face_range(face);
            let size = range.end - range.start;
            for j in 0..size {
                let a = self.corner_verts[range.start + j];
                let b = self.corner_verts[range.start + (j + 1) % size];
                let edge = if a < b { [a, b] } else { [b, a] };
                if a != b && !edges.contains(&edge) {
                    edges.push(edge);
                }
            }
        }
        self.edges = edges;
    }
}

/// Import switches consulted by the mesh reader.
#[derive(Debug, Clone, PartialEq)]
pub struct MeshImportParams {
    pub mesh_read_flag: i32,
    pub import_materials: bool,
    pub import_subdivision: bool,
    pub import_blendshapes: bool,
    pub import_skeletons: bool,
    pub validate_meshes: bool,
    /// 0 = all, 1 = preview, 2 = full.
    pub mtl_purpose: i32,
    pub mtl_name_collision_mode: i32,
}

impl Default for MeshImportParams {
    fn default() -> Self {
        Self {
            mesh_read_flag: 0b101111,
            import_materials: true,
            import_subdivision: true,
            import_blendshapes: true,
            import_skeletons: true,
            validate_meshes: true,
            mtl_purpose: 2,
            mtl_name_collision_mode: 0,
        }
    }
}

/// Reader declared by the header; behavior in the `_cc` counterpart.
#[derive(Debug, Clone, PartialEq)]
pub struct UsdMeshReader {
    pub prim_path: String,
    pub name: String,
    pub prim_valid: bool,
    pub is_left_handed: bool,
    pub is_time_varying: bool,
    pub is_initial_load: bool,
    pub primvar_varying_map: HashMap<String, bool>,
    pub params: MeshImportParams,
    pub object_name: Option<String>,
    pub mesh: Option<BlenderMesh>,
    pub has_cache_modifier: bool,
    pub subdiv_modifier: Option<(bool, i32, i32)>, // (is_simple, uv_smooth, boundary_smooth)
    pub warnings: Vec<String>,
    pub reports: Vec<String>,
}

impl UsdMeshReader {
    pub fn new(prim_path: &str, name: &str) -> Self {
        Self {
            prim_path: prim_path.into(),
            name: name.into(),
            prim_valid: true,
            is_left_handed: false,
            is_time_varying: false,
            is_initial_load: false,
            primvar_varying_map: HashMap::new(),
            params: MeshImportParams::default(),
            object_name: None,
            mesh: None,
            has_cache_modifier: false,
            subdiv_modifier: None,
            warnings: Vec::new(),
            reports: Vec::new(),
        }
    }
    pub fn valid(&self) -> bool {
        self.prim_valid
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn read_data_prefers_normals_primvar() {
        let data = UsdMeshReadData::new(
            vec![[0.0; 3]],
            vec![0, 0, 0],
            vec![],
            (vec![[1.0, 0.0, 0.0]], "vertex".into()),
            Some((vec![[0.0, 1.0, 0.0]], "faceVarying".into())),
            "rightHanded".into(),
        );
        assert_eq!(data.normal_interpolation, "faceVarying");
        assert!(data.face_indices.is_empty());
    }
    #[test]
    fn calc_edges_dedupes() {
        let mut mesh = BlenderMesh {
            positions: vec![[0.0; 3]; 4],
            corner_verts: vec![0, 1, 2, 0, 2, 3],
            face_offsets: vec![0, 3, 6],
            ..Default::default()
        };
        mesh.calc_edges();
        assert_eq!(mesh.edges.len(), 5);
    }
}
