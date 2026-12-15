//! Rust counterpart of upstream `usd_reader_mesh.cc`: mesh import —
//! faces, normals, UVs, creases, velocities, primvars, material face
//! sets, subdivision settings and skeleton binding queries.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_mesh.cc";
pub const ORIGINAL_LINES: u32 = 1117;
pub const STATUS: &str = "written";

use std::collections::{BTreeMap, HashMap};

pub const OB_MESH: i32 = 1;
pub const MAXMAT: usize = 32767 - 1;
pub const MOD_MESHSEQ_READ_VERT: i32 = 1 << 0;
pub const MOD_MESHSEQ_READ_POLY: i32 = 1 << 1;
pub const MOD_MESHSEQ_READ_UV: i32 = 1 << 2;
pub const MOD_MESHSEQ_READ_COLOR: i32 = 1 << 3;
pub const MOD_MESHSEQ_READ_ATTRIBUTES: i32 = 1 << 5;
pub const SUBSURF_UV_SMOOTH_NONE: i32 = 0;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS: i32 = 1;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_AND_JUNCTIONS: i32 = 2;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE: i32 = 3;
pub const SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES: i32 = 4;
pub const SUBSURF_UV_SMOOTH_ALL: i32 = 5;
pub const SUBSURF_BOUNDARY_SMOOTH_ALL: i32 = 0;
pub const SUBSURF_BOUNDARY_SMOOTH_PRESERVE_CORNERS: i32 = 1;

/// Sharpness to crease weight (`BKE_subdiv` inline).
pub fn sharpness_to_crease(sharpness: f32) -> f32 {
    (sharpness * 0.1).sqrt()
}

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
    pub fn new(
        positions: Vec<[f32; 3]>,
        face_indices: Vec<i32>,
        face_counts: Vec<i32>,
        normals_attr: (Vec<[f32; 3]>, String),
        normals_primvar: Option<(Vec<[f32; 3]>, String)>,
        orientation: String,
    ) -> Self {
        let (normals, normal_interpolation) = normals_primvar.unwrap_or(normals_attr);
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

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GeomSubset {
    pub name: String,
    pub element_type: String,
    pub indices: Vec<i32>,
    pub bound_materials: Vec<(String, String)>, // (purpose, material path)
}

/// Bound material for a purpose, with the full->preview fallback.
pub fn compute_bound_material(
    bound: &[(String, String)],
    mtl_purpose: i32,
) -> Option<String> {
    let find = |purpose: &str| {
        bound.iter().find(|(p, _)| p == purpose).map(|(_, path)| path.clone())
    };
    match mtl_purpose {
        2 => find("full").or_else(|| find("preview")),
        1 => find("preview"),
        _ => find("allPurpose"),
    }
}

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

#[derive(Debug, Clone, Default, PartialEq)]
pub struct BlenderMesh {
    pub name: String,
    pub positions: Vec<[f32; 3]>,
    pub corner_verts: Vec<i32>,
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
    pub fn calc_edges(&mut self) {
        let mut edges: Vec<[i32; 2]> = Vec::new();
        for face in 0..self.faces_num() {
            let range = self.face_range(face);
            let size = range.end - range.start;
            if size == 0 {
                continue;
            }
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
    fn has_duplicate_face_verts(&self) -> bool {
        for face in 0..self.faces_num() {
            let range = self.face_range(face);
            let verts = &self.corner_verts[range];
            for i in 0..verts.len() {
                if verts[i + 1..].contains(&verts[i]) {
                    return true;
                }
            }
        }
        false
    }
}

/// Stand-in mesh prim: everything the reader queries at a time sample.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MeshPrim {
    pub path: String,
    pub name: String,
    pub valid: bool,
    pub is_instance_proxy: bool,
    pub data: UsdMeshReadData,
    pub velocities: Vec<[f32; 3]>,
    pub corner_indices: Option<Vec<i32>>,
    pub corner_sharpnesses: Option<Vec<f32>>,
    pub crease_lengths: Vec<i32>,
    pub crease_indices: Vec<i32>,
    pub crease_sharpnesses: Vec<f32>,
    pub subdiv_scheme: String,
    pub face_varying_linear_interpolation: String,
    pub interpolate_boundary: String,
    pub primvars: Vec<MeshPrimvar>,
    pub subsets: Vec<GeomSubset>,
    pub bound_materials: Vec<(String, String)>,
    pub skeleton_path: Option<String>,
    pub geom_bind_transform: Option<[[f32; 4]; 4]>,
    pub geom_bind_transform_authored: bool,
    pub local_transform: [[f32; 4]; 4],
    pub is_root_xform: bool,
    pub points_time_varying: bool,
    pub normals_time_varying: bool,
    pub velocities_time_varying: bool,
    pub creases_time_varying: bool,
    pub corners_time_varying: bool,
    pub normals_primvar_time_varying: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MeshImportParams {
    pub mesh_read_flag: i32,
    pub import_materials: bool,
    pub import_subdivision: bool,
    pub import_blendshapes: bool,
    pub import_skeletons: bool,
    pub validate_meshes: bool,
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

#[derive(Debug, Clone, PartialEq)]
pub struct UsdMeshReader {
    pub prim: MeshPrim,
    pub params: MeshImportParams,
    pub is_left_handed: bool,
    pub is_time_varying: bool,
    pub is_initial_load: bool,
    pub primvar_varying_map: HashMap<String, bool>,
    pub object_type: Option<i32>,
    pub mesh: Option<BlenderMesh>,
    pub has_cache_modifier: bool,
    /// (is_simple, uv_smooth, boundary_smooth)
    pub subdiv_modifier: Option<(bool, i32, i32)>,
    pub blendshapes_imported: bool,
    pub skel_bindings_imported: bool,
    pub blender_stage_version_prior_44: bool,
    pub warnings: Vec<String>,
    pub reports: Vec<String>,
    /// Material name -> slot material name, and path -> name maps.
    pub mat_name_to_mat: BTreeMap<String, String>,
    pub usd_path_to_mat: BTreeMap<String, String>,
    pub mat_import_hook_sources: Vec<String>,
    pub usd_path_to_mat_for_hook: BTreeMap<String, String>,
    /// USD material path -> material name available on the stage.
    pub stage_materials: BTreeMap<String, String>,
}

impl UsdMeshReader {
    pub fn new(prim: MeshPrim) -> Self {
        Self {
            prim,
            params: MeshImportParams::default(),
            is_left_handed: false,
            is_time_varying: false,
            is_initial_load: false,
            primvar_varying_map: HashMap::new(),
            object_type: None,
            mesh: None,
            has_cache_modifier: false,
            subdiv_modifier: None,
            blendshapes_imported: false,
            skel_bindings_imported: false,
            blender_stage_version_prior_44: false,
            warnings: Vec::new(),
            reports: Vec::new(),
            mat_name_to_mat: BTreeMap::new(),
            usd_path_to_mat: BTreeMap::new(),
            mat_import_hook_sources: Vec::new(),
            usd_path_to_mat_for_hook: BTreeMap::new(),
            stage_materials: BTreeMap::new(),
        }
    }

    pub fn valid(&self) -> bool {
        self.prim.valid
    }

    pub fn create_object(&mut self) {
        let mut mesh = BlenderMesh::default();
        mesh.name = self.prim.name.clone();
        mesh.face_offsets = vec![0];
        self.mesh = Some(mesh);
        self.object_type = Some(OB_MESH);
    }

    pub fn topology_changed(&self, existing: &BlenderMesh, data: &UsdMeshReadData) -> bool {
        data.positions.len() != existing.verts_num()
            || data.face_counts.len() != existing.faces_num()
            || data.face_indices.len() != existing.corners_num()
    }

    fn read_faces(&mut self, mesh: &mut BlenderMesh, data: &UsdMeshReadData) -> bool {
        mesh.face_offsets = vec![0; data.face_counts.len() + 1];
        mesh.corner_verts = vec![0; data.face_indices.len()];
        let mut loop_index = 0usize;
        let mut all_faces_ok = true;
        for (i, count) in data.face_counts.iter().enumerate() {
            let mut face_size = *count;
            mesh.face_offsets[i] = loop_index as i32;
            if face_size < 3 || face_size as usize > data.face_indices.len() - loop_index {
                face_size = 0;
                all_faces_ok = false;
            }
            let face_size = face_size.max(0) as usize;
            for f in 0..face_size {
                let source = if self.is_left_handed {
                    loop_index + (face_size - 1 - f)
                } else {
                    loop_index + f
                };
                let mut vidx = data.face_indices[source];
                if vidx < 0 || vidx as usize >= mesh.verts_num() {
                    vidx = 0;
                    all_faces_ok = false;
                }
                mesh.corner_verts[loop_index + f] = vidx;
            }
            loop_index += face_size;
        }
        if let Some(last) = mesh.face_offsets.last_mut() {
            *last = loop_index as i32;
        }
        mesh.corner_verts.truncate(loop_index);
        if mesh.has_duplicate_face_verts() {
            all_faces_ok = false;
        }
        if !all_faces_ok {
            if self.is_initial_load {
                let message = format!(
                    "Invalid face data detected for mesh '{}'. Automatic correction will be \
                     used, but some data will most likely be lost",
                    self.prim.path
                );
                self.reports.push(message.clone());
                self.warnings.push(message);
            }
            mesh.validated = true;
        }
        mesh.calc_edges();
        mesh.topology_tagged_changed = true;
        all_faces_ok
    }

    fn read_uv_data_primvar(&mut self, mesh: &mut BlenderMesh, primvar: &MeshPrimvar) {
        if primvar.float2_values.is_empty() {
            return;
        }
        let count_ok = match primvar.interpolation.as_str() {
            "faceVarying" => primvar.float2_values.len() == mesh.corners_num(),
            "vertex" | "varying" => primvar.float2_values.len() == mesh.verts_num(),
            _ => false,
        };
        if !count_ok {
            self.reports.push(format!(
                "USD Import: UV attribute value '{}' count inconsistent with interpolation type",
                primvar.name
            ));
            return;
        }
        let mut uvs = vec![[0.0f32; 2]; mesh.corners_num()];
        if primvar.interpolation == "faceVarying" {
            for face in 0..mesh.faces_num() {
                let range = mesh.face_range(face);
                for j in 0..range.len() {
                    let source = if self.is_left_handed {
                        range.end - 1 - j
                    } else {
                        range.start + j
                    };
                    uvs[range.start + j] =
                        primvar.float2_values.get(source).copied().unwrap_or([0.0; 2]);
                }
            }
        } else {
            for (corner, vert) in mesh.corner_verts.iter().enumerate() {
                uvs[corner] = if *vert >= 0 {
                    primvar.float2_values.get(*vert as usize).copied().unwrap_or([0.0; 2])
                } else {
                    [0.0; 2]
                };
            }
        }
        mesh.uv_layers.insert(primvar.name.clone(), uvs);
    }

    fn read_subdiv(&mut self) {
        let Some((_, uv_smooth, boundary_smooth)) = self.subdiv_modifier.as_mut() else {
            return;
        };
        *uv_smooth = match self.prim.face_varying_linear_interpolation.as_str() {
            "all" => SUBSURF_UV_SMOOTH_NONE,
            "cornersOnly" => SUBSURF_UV_SMOOTH_PRESERVE_CORNERS,
            "cornersPlus1" => SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_AND_JUNCTIONS,
            "cornersPlus2" => SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE,
            "boundaries" => SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES,
            "none" => SUBSURF_UV_SMOOTH_ALL,
            _ => *uv_smooth,
        };
        *boundary_smooth = match self.prim.interpolate_boundary.as_str() {
            "edgeOnly" => SUBSURF_BOUNDARY_SMOOTH_ALL,
            "edgeAndCorner" => SUBSURF_BOUNDARY_SMOOTH_PRESERVE_CORNERS,
            _ => *boundary_smooth,
        };
    }

    fn crease_value(&self, sharpness: f32) -> f32 {
        let value = if self.blender_stage_version_prior_44 {
            sharpness
        } else {
            sharpness_to_crease(sharpness)
        };
        value.clamp(0.0, 1.0)
    }

    fn read_vertex_creases(&mut self, mesh: &mut BlenderMesh) {
        let (Some(indices), Some(sharpnesses)) =
            (self.prim.corner_indices.clone(), self.prim.corner_sharpnesses.clone())
        else {
            return;
        };
        if indices.is_empty() || sharpnesses.is_empty() {
            return;
        }
        if indices.len() > mesh.verts_num() {
            self.warnings.push(format!("Too many vertex creases for mesh {}", self.prim.path));
            return;
        }
        if indices.len() != sharpnesses.len() {
            self.warnings.push(format!(
                "Vertex crease and sharpness count mismatch for mesh {}",
                self.prim.path
            ));
            return;
        }
        let mut creases = vec![0.0f32; mesh.verts_num()];
        for (i, index) in indices.iter().enumerate() {
            if *index >= 0 && (*index as usize) < mesh.verts_num() {
                creases[*index as usize] = self.crease_value(sharpnesses[i]);
            }
        }
        mesh.crease_vert = Some(creases);
    }

    fn read_edge_creases(&mut self, mesh: &mut BlenderMesh) {
        let lengths = self.prim.crease_lengths.clone();
        let indices = self.prim.crease_indices.clone();
        let sharpnesses = self.prim.crease_sharpnesses.clone();
        if lengths.is_empty() || indices.is_empty() || sharpnesses.is_empty() {
            return;
        }
        if lengths.len() != sharpnesses.len() {
            self.warnings.push(format!(
                "Edge crease and sharpness count mismatch for mesh {}",
                self.prim.path
            ));
            return;
        }
        let mut creases = vec![0.0f32; mesh.edges.len()];
        let mut index_start = 0usize;
        for (i, length) in lengths.iter().enumerate() {
            if *length < 2 {
                self.warnings.push(format!(
                    "Edge crease length {length} is invalid for mesh {}",
                    self.prim.path
                ));
                break;
            }
            let length = *length as usize;
            if index_start + length > indices.len() {
                self.warnings.push(format!(
                    "Edge crease lengths are out of bounds for mesh {}",
                    self.prim.path
                ));
                break;
            }
            let crease = self.crease_value(sharpnesses[i]);
            for j in 0..length - 1 {
                let v1 = indices[index_start + j];
                let v2 = indices[index_start + j + 1];
                let edge = if v1 < v2 { [v1, v2] } else { [v2, v1] };
                if let Some(edge_index) = mesh.edges.iter().position(|e| *e == edge) {
                    creases[edge_index] = crease;
                }
            }
            index_start += length;
        }
        mesh.crease_edge = Some(creases);
    }

    fn read_velocities(&self, mesh: &mut BlenderMesh) {
        if !self.prim.velocities.is_empty() {
            mesh.velocity = Some(self.prim.velocities.clone());
        }
    }

    fn process_normals_vertex_varying(&mut self, mesh: &mut BlenderMesh, normals: &[[f32; 3]]) {
        if normals.is_empty() {
            return;
        }
        if normals.len() != mesh.verts_num() {
            self.warnings.push(format!(
                "Vertex varying normals count mismatch for mesh '{}'",
                self.prim.path
            ));
            return;
        }
        mesh.vert_normals = Some(normals.to_vec());
    }

    fn process_normals_face_varying(&mut self, mesh: &mut BlenderMesh, normals: &[[f32; 3]]) {
        if normals.is_empty() {
            return;
        }
        if normals.len() != mesh.corners_num() {
            self.warnings
                .push(format!("Loop normal count mismatch for mesh '{}'", self.prim.path));
            return;
        }
        let mut corner_normals = vec![[0.0f32; 3]; mesh.corners_num()];
        for face in 0..mesh.faces_num() {
            let range = mesh.face_range(face);
            for j in 0..range.len() {
                let source = if self.is_left_handed {
                    range.start + (range.len() - 1 - j)
                } else {
                    range.start + j
                };
                corner_normals[range.start + j] = normals[source];
            }
        }
        mesh.corner_normals = Some(corner_normals);
    }

    fn process_normals_uniform(&mut self, mesh: &mut BlenderMesh, normals: &[[f32; 3]]) {
        if normals.is_empty() {
            return;
        }
        if normals.len() != mesh.faces_num() {
            self.warnings
                .push(format!("Uniform normal count mismatch for mesh '{}'", self.prim.path));
            return;
        }
        let mut corner_normals = vec![[0.0f32; 3]; mesh.corners_num()];
        for face in 0..mesh.faces_num() {
            for corner in mesh.face_range(face) {
                corner_normals[corner] = normals[face];
            }
        }
        mesh.corner_normals = Some(corner_normals);
    }

    fn read_mesh_sample(
        &mut self,
        mesh: &mut BlenderMesh,
        data: &UsdMeshReadData,
        read_flag: i32,
        new_mesh: bool,
    ) {
        if new_mesh || read_flag & MOD_MESHSEQ_READ_VERT != 0 {
            mesh.positions = data.positions.clone();
            mesh.positions_tagged_changed = true;
            self.read_vertex_creases(mesh);
        }
        if new_mesh || read_flag & MOD_MESHSEQ_READ_POLY != 0 {
            if !self.read_faces(mesh, data) {
                return;
            }
            self.read_edge_creases(mesh);
            match data.normal_interpolation.as_str() {
                "faceVarying" => self.process_normals_face_varying(mesh, &data.normals),
                "uniform" => self.process_normals_uniform(mesh, &data.normals),
                _ => {}
            }
        }
        if read_flag & MOD_MESHSEQ_READ_VERT != 0
            && matches!(data.normal_interpolation.as_str(), "vertex" | "varying")
        {
            self.process_normals_vertex_varying(mesh, &data.normals);
        }
        if read_flag & (MOD_MESHSEQ_READ_VERT | MOD_MESHSEQ_READ_COLOR | MOD_MESHSEQ_READ_ATTRIBUTES)
            != 0
        {
            self.read_velocities(mesh);
            self.read_custom_data(mesh, read_flag, new_mesh);
        }
    }

    fn read_custom_data(&mut self, mesh: &mut BlenderMesh, read_flag: i32, new_mesh: bool) {
        if mesh.corners_num() == 0 {
            return;
        }
        let mut active_color: Option<String> = None;
        let mut active_uv: Option<String> = None;
        for primvar in self.prim.primvars.clone() {
            if !primvar.is_array {
                continue;
            }
            if !new_mesh {
                if let Some(varying) = self.primvar_varying_map.get(&primvar.name) {
                    if !varying {
                        continue;
                    }
                }
            }
            if primvar.name == "velocity" || primvar.name == "normals" {
                continue;
            }
            if matches!(
                primvar.type_name.as_str(),
                "string[]" | "quatd[]" | "quath[]"
            ) {
                continue;
            }
            let is_color = matches!(
                primvar.type_name.as_str(),
                "color3f[]" | "color3d[]" | "color3h[]" | "color4f[]" | "color4d[]" | "color4h[]"
            );
            let is_uv = matches!(primvar.interpolation.as_str(), "vertex" | "faceVarying" | "varying")
                && matches!(
                    primvar.type_name.as_str(),
                    "float2[]" | "texCoord2f[]" | "texCoord2d[]" | "texCoord2h[]"
                );
            if is_color {
                if read_flag & MOD_MESHSEQ_READ_COLOR != 0 {
                    if active_color.is_none() || primvar.name == "displayColor" {
                        active_color = Some(primvar.name.clone());
                    }
                    mesh.generic_attributes
                        .insert(primvar.name.clone(), primvar.generic_values.clone());
                }
            } else if is_uv {
                if read_flag & MOD_MESHSEQ_READ_UV != 0 {
                    if active_uv.is_none() || primvar.name == "st" {
                        active_uv = Some(primvar.name.clone());
                    }
                    self.read_uv_data_primvar(mesh, &primvar);
                }
            } else if read_flag & MOD_MESHSEQ_READ_ATTRIBUTES != 0 {
                mesh.generic_attributes
                    .insert(primvar.name.clone(), primvar.generic_values.clone());
            }
            if !self.primvar_varying_map.contains_key(&primvar.name) {
                self.primvar_varying_map
                    .insert(primvar.name.clone(), primvar.might_be_time_varying);
                if primvar.might_be_time_varying {
                    self.is_time_varying = true;
                }
            }
        }
        if let Some(name) = active_color {
            mesh.default_color = Some(name.clone());
            mesh.active_color = Some(name);
        }
        if let Some(name) = active_uv {
            mesh.active_uv = Some(name.clone());
            mesh.default_uv = Some(name);
        }
    }

    /// Fill material indices from geom subsets; returns path -> 1-based
    /// slot index map.
    pub fn assign_facesets_to_material_indices(
        &mut self,
        material_indices: &mut [i32],
    ) -> BTreeMap<String, i32> {
        let mut mat_map: BTreeMap<String, i32> = BTreeMap::new();
        let mut current_mat = 0i32;
        for subset in self.prim.subsets.clone() {
            let Some(mtl_path) =
                compute_bound_material(&subset.bound_materials, self.params.mtl_purpose)
            else {
                continue;
            };
            if mtl_path.is_empty() {
                continue;
            }
            if subset.element_type != "face" {
                self.warnings.push(format!(
                    "UsdGeomSubset '{}' uses unsupported elementType: {}",
                    subset.name, subset.element_type
                ));
                continue;
            }
            let mat_idx = *mat_map.entry(mtl_path).or_insert_with(|| {
                current_mat += 1;
                current_mat
            });
            if material_indices.is_empty() {
                continue;
            }
            let max_index = material_indices.len() as i32 - 1;
            let mut bad = 0;
            for element in &subset.indices {
                let safe = (*element).clamp(0, max_index);
                if safe != *element {
                    bad += 1;
                }
                material_indices[safe as usize] = mat_idx - 1;
            }
            if bad > 0 {
                self.warnings.push(format!(
                    "UsdGeomSubset '{}' contains invalid indices; material assignment may be \
                     incorrect ({bad} were out of range)",
                    subset.name
                ));
            }
        }
        if mat_map.is_empty() {
            if let Some(mtl_path) =
                compute_bound_material(&self.prim.bound_materials, self.params.mtl_purpose)
            {
                if !mtl_path.is_empty() {
                    mat_map.insert(mtl_path, 1);
                }
            }
        }
        mat_map
    }

    fn assign_materials(&mut self, mesh: &mut BlenderMesh, mat_index_map: &BTreeMap<String, i32>) {
        if mat_index_map.len() > MAXMAT {
            return;
        }
        for (path, slot) in mat_index_map {
            let existing = if self.params.mtl_name_collision_mode == 0 {
                self.usd_path_to_mat.get(path).cloned()
            } else {
                let name = path.rsplit('/').next().unwrap_or(path);
                self.mat_name_to_mat.get(name).cloned()
            };
            let assigned = match existing {
                Some(name) => Some(name),
                None => match self.stage_materials.get(path).cloned() {
                    Some(name) => {
                        self.mat_name_to_mat.insert(name.clone(), name.clone());
                        if self.params.mtl_name_collision_mode == 0 {
                            self.usd_path_to_mat.insert(path.clone(), name.clone());
                        }
                        if self.mat_import_hook_sources.contains(path) {
                            self.usd_path_to_mat_for_hook.insert(path.clone(), name.clone());
                        }
                        Some(name)
                    }
                    None => {
                        self.warnings.push(format!(
                            "Couldn't construct USD material from prim {path}"
                        ));
                        None
                    }
                },
            };
            if let Some(name) = assigned {
                let slot_index = (*slot - 1).max(0) as usize;
                if mesh.material_slots.len() <= slot_index {
                    mesh.material_slots.resize(slot_index + 1, None);
                }
                mesh.material_slots[slot_index] = Some(name);
            }
        }
        if !mesh.material_slots.is_empty() {
            mesh.active_material_slot = 1;
        }
    }

    fn read_face_sets_sample(&mut self, mesh: &mut BlenderMesh) {
        if !self.params.import_materials {
            return;
        }
        mesh.material_indices = vec![0; mesh.faces_num()];
        let mut indices = std::mem::take(&mut mesh.material_indices);
        let mat_map = self.assign_facesets_to_material_indices(&mut indices);
        mesh.material_indices = indices;
        self.assign_materials(mesh, &mat_map);
    }

    /// Read (or update) the mesh; returns the mesh to use.
    pub fn read_mesh(
        &mut self,
        existing: BlenderMesh,
        motion_sample_time: f64,
        read_flags: i32,
    ) -> BlenderMesh {
        let _ = motion_sample_time;
        let data = self.prim.data.clone();
        if data.orientation == "leftHanded" {
            self.is_left_handed = true;
        }
        let mut mesh = existing;
        let new_mesh = self.topology_changed(&mesh, &data);
        if new_mesh {
            let mut fresh = BlenderMesh::default();
            fresh.name = mesh.name.clone();
            fresh.positions = vec![[0.0; 3]; data.positions.len()];
            fresh.face_offsets = vec![0; data.face_counts.len() + 1];
            fresh.corner_verts = vec![0; data.face_indices.len()];
            mesh = fresh;
        }
        let read_flag = read_flags;
        self.read_mesh_sample(&mut mesh, &data, read_flag, new_mesh || self.is_initial_load);
        if new_mesh && mesh.faces_num() != 0 && self.params.import_materials {
            mesh.material_indices = vec![0; mesh.faces_num()];
            let mut indices = std::mem::take(&mut mesh.material_indices);
            self.assign_facesets_to_material_indices(&mut indices);
            mesh.material_indices = indices;
        }
        if self.params.validate_meshes && mesh.validated {
            self.reports.push(format!("Fixed mesh for prim: {}", self.prim.path));
        }
        mesh
    }

    pub fn read_object_data(&mut self, time: f64) {
        let Some(existing) = self.mesh.take() else { return };
        self.is_initial_load = true;
        let mesh = self.read_mesh(existing, time, self.params.mesh_read_flag);
        self.is_initial_load = false;
        self.mesh = Some(mesh);
        if let Some(mut mesh) = self.mesh.take() {
            self.read_face_sets_sample(&mut mesh);
            self.mesh = Some(mesh);
        }

        self.is_time_varying = self.prim.points_time_varying
            || self.prim.normals_time_varying
            || self.prim.velocities_time_varying
            || self.prim.creases_time_varying
            || self.prim.corners_time_varying
            || self.prim.normals_primvar_time_varying;
        if self.is_time_varying {
            self.has_cache_modifier = true;
        }
        if self.params.import_subdivision {
            let is_simple = self.prim.subdiv_scheme == "bilinear";
            let is_catmull = self.prim.subdiv_scheme == "catmullClark";
            if is_catmull || is_simple {
                self.subdiv_modifier = Some((
                    is_simple,
                    SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES,
                    SUBSURF_BOUNDARY_SMOOTH_ALL,
                ));
                self.read_subdiv();
            }
        }
        if self.params.import_blendshapes {
            self.blendshapes_imported = true;
        }
        if self.params.import_skeletons {
            self.skel_bindings_imported = true;
        }
    }

    pub fn get_skeleton_path(&self) -> String {
        if !self.prim.valid || self.prim.is_instance_proxy {
            return String::new();
        }
        self.prim.skeleton_path.clone().unwrap_or_default()
    }

    /// Local transform, honoring geom-bind transform for skinned meshes.
    /// Returns (matrix, is_constant).
    pub fn get_local_usd_xform(&mut self) -> ([[f32; 4]; 4], bool) {
        if !self.params.import_skeletons || self.prim.is_instance_proxy {
            return (self.prim.local_transform, false);
        }
        if self.prim.geom_bind_transform_authored {
            if let Some(matrix) = self.prim.geom_bind_transform {
                return (matrix, true);
            }
            self.reports.push(format!(
                "Couldn't compute geom bind transform for {}",
                self.prim.path
            ));
        }
        if !self.get_skeleton_path().is_empty() {
            let identity = [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ];
            return (identity, true);
        }
        (self.prim.local_transform, false)
    }

    pub fn is_root_xform_prim(&self) -> bool {
        if self.params.import_skeletons && !self.get_skeleton_path().is_empty() {
            return false;
        }
        self.prim.is_root_xform
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_prim() -> MeshPrim {
        MeshPrim {
            path: "/Quad".into(),
            name: "Quad".into(),
            valid: true,
            data: UsdMeshReadData {
                positions: vec![
                    [0.0, 0.0, 0.0],
                    [1.0, 0.0, 0.0],
                    [1.0, 1.0, 0.0],
                    [0.0, 1.0, 0.0],
                ],
                normals: vec![[0.0, 0.0, 1.0]],
                face_indices: vec![0, 1, 2, 3],
                face_counts: vec![4],
                normal_interpolation: "uniform".into(),
                orientation: "rightHanded".into(),
            },
            subdiv_scheme: "catmullClark".into(),
            face_varying_linear_interpolation: "cornersPlus1".into(),
            interpolate_boundary: "edgeAndCorner".into(),
            ..Default::default()
        }
    }

    #[test]
    fn quad_import_with_uniform_normal_and_subdiv() {
        let mut reader = UsdMeshReader::new(quad_prim());
        reader.create_object();
        reader.read_object_data(0.0);
        let mesh = reader.mesh.as_ref().unwrap();
        assert_eq!(mesh.faces_num(), 1);
        assert_eq!(mesh.corner_verts, vec![0, 1, 2, 3]);
        assert_eq!(mesh.edges.len(), 4);
        assert_eq!(mesh.corner_normals.as_ref().unwrap().len(), 4);
        assert_eq!(
            reader.subdiv_modifier,
            Some((
                false,
                SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_AND_JUNCTIONS,
                SUBSURF_BOUNDARY_SMOOTH_PRESERVE_CORNERS
            ))
        );
    }

    #[test]
    fn left_handed_reverses_faces_and_uvs() {
        let mut prim = quad_prim();
        prim.data.orientation = "leftHanded".into();
        prim.data.normal_interpolation = "faceVarying".into();
        prim.data.normals = vec![
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [-1.0, 0.0, 0.0],
        ];
        prim.primvars = vec![MeshPrimvar {
            name: "st".into(),
            type_name: "texCoord2f[]".into(),
            interpolation: "faceVarying".into(),
            is_array: true,
            might_be_time_varying: false,
            float2_values: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            generic_values: vec![],
        }];
        let mut reader = UsdMeshReader::new(prim);
        reader.create_object();
        reader.read_object_data(0.0);
        let mesh = reader.mesh.as_ref().unwrap();
        assert_eq!(mesh.corner_verts, vec![3, 2, 1, 0]);
        assert_eq!(mesh.uv_layers["st"][0], [0.0, 1.0]);
        assert_eq!(mesh.corner_normals.as_ref().unwrap()[0], [-1.0, 0.0, 0.0]);
        assert_eq!(mesh.active_uv.as_deref(), Some("st"));
    }

    #[test]
    fn face_sets_assign_materials() {
        let mut prim = quad_prim();
        prim.data.face_counts = vec![4, 4];
        prim.data.face_indices = vec![0, 1, 2, 3, 0, 1, 2, 3];
        prim.data.normals = vec![[0.0, 0.0, 1.0], [0.0, 0.0, 1.0]];
        prim.subsets = vec![GeomSubset {
            name: "subset".into(),
            element_type: "face".into(),
            indices: vec![1, 7],
            bound_materials: vec![("full".into(), "/Materials/Red".into())],
        }];
        let mut reader = UsdMeshReader::new(prim);
        reader.stage_materials.insert("/Materials/Red".into(), "Red".into());
        reader.create_object();
        reader.read_object_data(0.0);
        let mesh = reader.mesh.as_ref().unwrap();
        assert_eq!(mesh.material_indices, vec![0, 0]);
        assert_eq!(mesh.material_slots, vec![Some("Red".to_string())]);
        assert_eq!(mesh.active_material_slot, 1);
        assert!(reader.warnings.iter().any(|w| w.contains("invalid indices")));
    }

    #[test]
    fn creases_convert_sharpness() {
        let mut prim = quad_prim();
        prim.corner_indices = Some(vec![0]);
        prim.corner_sharpnesses = Some(vec![2.5]);
        prim.crease_lengths = vec![2];
        prim.crease_indices = vec![0, 1];
        prim.crease_sharpnesses = vec![10.0];
        let mut reader = UsdMeshReader::new(prim);
        reader.create_object();
        reader.read_object_data(0.0);
        let mesh = reader.mesh.as_ref().unwrap();
        assert!((mesh.crease_vert.as_ref().unwrap()[0] - 0.5).abs() < 1e-6);
        assert_eq!(mesh.crease_edge.as_ref().unwrap()[0], 1.0);
    }

    #[test]
    fn skinned_mesh_transform_rules() {
        let mut prim = quad_prim();
        prim.skeleton_path = Some("/Armature".into());
        prim.is_root_xform = true;
        let mut reader = UsdMeshReader::new(prim);
        assert_eq!(reader.get_skeleton_path(), "/Armature");
        assert!(!reader.is_root_xform_prim());
        let (matrix, constant) = reader.get_local_usd_xform();
        assert!(constant);
        assert_eq!(matrix[0][0], 1.0);
        assert_eq!(matrix[3][3], 1.0);
    }
}
