//! Rust equivalent of upstream Blender file `source/blender/io/fbx/importer/fbx_import_mesh.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/fbx/importer/fbx_import_mesh.cc";
pub const ORIGINAL_LINES: u32 = 852;
pub const STATUS: &str = "written-partial: ufbx mesh/skin/blend records and Blender mesh/object storage replaced by stand-in records behind MeshProvider trait; bind-pose correction, attribute import and modifier setup logic preserved";

use std::collections::{HashMap, HashSet};

pub const TEMP_CUSTOM_NORMALS_NAME: &str = "fbx_temp_custom_normals";
pub type Mat4 = [[f64; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];
pub const MAT4_ZERO: Mat4 = [[0.0; 4]; 4];
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}
pub fn mat4_invert(m: &Mat4) -> Mat4 {
    let mut a = [[0.0f64; 8]; 4];
    for row in 0..4 {
        for col in 0..4 { a[row][col] = m[col][row]; }
        a[row][4 + row] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&x, &y| a[x][col].abs().total_cmp(&a[y][col].abs())).unwrap();
        if a[pivot][col].abs() < 1e-15 { return MAT4_IDENTITY; }
        a.swap(col, pivot);
        let div = a[col][col];
        for v in &mut a[col] { *v /= div; }
        for row in 0..4 {
            if row != col {
                let factor = a[row][col];
                for k in 0..8 { let sub = factor * a[col][k]; a[row][k] -= sub; }
            }
        }
    }
    let mut out = MAT4_IDENTITY;
    for row in 0..4 {
        for col in 0..4 { out[col][row] = a[row][4 + col]; }
    }
    out
}
pub fn mat4_determinant(m: &Mat4) -> f64 {
    let a = |row: usize, col: usize| m[col][row];
    let det3 = |x: [[f64; 3]; 3]| {
        x[0][0] * (x[1][1] * x[2][2] - x[1][2] * x[2][1])
            - x[0][1] * (x[1][0] * x[2][2] - x[1][2] * x[2][0])
            + x[0][2] * (x[1][0] * x[2][1] - x[1][1] * x[2][0])
    };
    let minor = |skip_col: usize| {
        let mut x = [[0.0; 3]; 3];
        for row in 1..4 {
            let mut c = 0;
            for col in 0..4 {
                if col != skip_col {
                    x[row - 1][c] = a(row, col);
                    c += 1;
                }
            }
        }
        det3(x)
    };
    a(0, 0) * minor(0) - a(0, 1) * minor(1) + a(0, 2) * minor(2) - a(0, 3) * minor(3)
}
pub fn transform_point(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for row in 0..3 {
        out[row] = (m[0][row] * p[0] as f64 + m[1][row] * p[1] as f64
            + m[2][row] * p[2] as f64 + m[3][row]) as f32;
    }
    out
}
pub fn transform_direction(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for row in 0..3 {
        out[row] = (m[0][row] * p[0] as f64 + m[1][row] * p[1] as f64
            + m[2][row] * p[2] as f64) as f32;
    }
    out
}
fn size_fits_in_int(size: usize) -> bool { size <= i32::MAX as usize }
fn index_in_range(index: i64, size: usize) -> bool {
    index >= 0 && (index as usize) < size
}

#[derive(Clone, Debug, Default)]
pub struct SkinCluster {
    pub id: u64,
    pub bone_node: u64,
    pub num_weights: usize,
    pub vertices: Vec<i32>,
    pub weights: Vec<f32>,
    pub bind_to_world: Mat4,
    pub geometry_to_bone: Mat4,
}
#[derive(Clone, Debug, Default)]
pub struct SkinVertex {
    pub weight_begin: usize,
    pub num_weights: usize,
}
#[derive(Clone, Debug, Default)]
pub struct SkinWeight {
    pub cluster_index: usize,
    pub weight: f64,
}
#[derive(Clone, Debug, Default)]
pub struct SkinDeformer {
    pub clusters: Vec<SkinCluster>,
    pub vertices: Vec<SkinVertex>,
    pub weights: Vec<SkinWeight>,
}
#[derive(Clone, Debug, Default)]
pub struct BlendChannel {
    pub element: u64,
    pub target_shape_name: Option<String>,
    pub weight: f64,
    pub offset_vertices: Vec<i32>,
    pub position_offsets: Vec<[f64; 3]>,
    pub offset_weights: Vec<f64>,
}
#[derive(Clone, Debug, Default)]
pub struct UvSet {
    pub name: String,
    pub indices: Vec<u32>,
    pub values: Vec<[f64; 2]>,
}
#[derive(Clone, Debug, Default)]
pub struct ColorSet {
    pub name: String,
    pub indices: Vec<u32>,
    pub values: Vec<[f64; 4]>,
}
#[derive(Clone, Debug, Default)]
pub struct NodeInstance {
    pub node: u64,
    pub name: String,
    pub parent_name: String,
    pub is_geometry_transform_helper: bool,
    pub visible: bool,
    pub materials: Vec<Option<u64>>,
    pub geometry_to_world: Mat4,
}
#[derive(Clone, Debug, Default)]
pub struct FbxMesh {
    pub id: u64,
    pub name: String,
    pub positions: Vec<[f64; 3]>,
    pub faces: Vec<(usize, usize)>, // index_begin, num_indices
    pub vertex_indices: Vec<u32>,
    pub face_material: Vec<i32>,
    pub face_smoothing_mask: Vec<u32>,
    pub vertex_crease: Option<Vec<f64>>,
    pub edges: Vec<(usize, usize)>,
    pub edge_crease: Vec<f64>,
    pub edge_smoothing: Vec<bool>,
    pub uv_sets: Vec<UvSet>,
    pub color_sets: Vec<ColorSet>,
    pub normal_indices: Option<Vec<u32>>,
    pub normal_values: Vec<[f64; 3]>,
    pub skin_deformers: Vec<SkinDeformer>,
    pub blend_channels: Vec<BlendChannel>,
    pub materials: Vec<Option<u64>>,
    pub instances: Vec<NodeInstance>,
    pub subdivision_disabled: bool,
    pub subdivision_preview_levels: i32,
    pub subdivision_render_levels: i32,
    pub subdivision_sharp_corners: bool,
}
impl FbxMesh {
    pub fn num_vertices(&self) -> usize { self.positions.len() }
    pub fn num_faces(&self) -> usize { self.faces.len() }
    pub fn num_edges(&self) -> usize { self.edges.len() }
    pub fn num_indices(&self) -> usize { self.vertex_indices.len() }
}
#[derive(Clone, Debug, Default)]
pub struct Mapping {
    pub bone_to_armature: HashMap<u64, u64>,
    pub bone_to_bind_matrix: HashMap<u64, Mat4>,
    pub node_to_name: HashMap<u64, String>,
    pub mat_to_material: HashMap<u64, u64>,
    pub el_to_shape_key: HashMap<u64, (u64, usize)>,
    pub el_to_object: HashMap<u64, u64>,
    pub imported_objects: Vec<u64>,
    pub skinned_meshes: Vec<SkinnedMesh>,
    pub meshes_reparented_to_armature: HashSet<u64>,
    pub armature_world_to_arm_node_matrix: HashMap<u64, Mat4>,
    pub armature_world_to_arm_pose_matrix: HashMap<u64, Mat4>,
}
#[derive(Clone, Debug)]
pub struct SkinnedMesh {
    pub node: NodeInstance,
    pub object: u64,
    pub armature: u64,
    pub bind_cluster: SkinCluster,
}
#[derive(Clone, Debug, PartialEq)]
pub enum AttrData {
    Ints(Vec<i32>),
    Bools(Vec<bool>),
    Floats(Vec<f32>),
    Float2s(Vec<[f32; 2]>),
    Float3s(Vec<[f32; 3]>),
    ColorsByte(Vec<[u8; 4]>),
    ColorsFloat(Vec<[f32; 4]>),
}
#[derive(Clone, Debug, Default)]
pub struct ShapeKeyBlock {
    pub name: String,
    pub slidermin: f32,
    pub slidermax: f32,
    pub curval: f32,
    pub data: Vec<[f32; 3]>,
    pub vgroup: String,
}
#[derive(Clone, Debug, Default)]
pub struct MeshRecord {
    pub id: u64,
    pub name: String,
    pub positions: Vec<[f32; 3]>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub edges: Vec<[i32; 2]>,
    pub attributes: HashMap<String, AttrData>,
    pub active_uv: String,
    pub default_uv: String,
    pub active_color: String,
    pub default_color: String,
    pub vertex_group_names: Vec<String>,
    pub deform_weights: Vec<Vec<(usize, f32)>>,
    pub shape_keys: Vec<ShapeKeyBlock>,
    pub custom_normals: Option<Vec<[f32; 3]>>,
    pub positions_changed: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VertexColorMode { None, Srgb, Linear }
#[derive(Clone, Debug)]
pub struct FbxImportParams {
    pub vertex_colors: VertexColorMode,
    pub use_custom_normals: bool,
    pub validate_meshes: bool,
    pub use_custom_props: bool,
    pub props_enum_as_string: bool,
    pub import_subdivision: bool,
}
impl Default for FbxImportParams {
    fn default() -> Self {
        Self {
            vertex_colors: VertexColorMode::Srgb, use_custom_normals: true,
            validate_meshes: true, use_custom_props: true,
            props_enum_as_string: true, import_subdivision: false,
        }
    }
}
pub trait MeshProvider {
    fn create_mesh(&mut self, name: &str) -> u64;
    fn create_object(&mut self, name: &str, mesh: u64, hidden: bool, shape_nr: i32) -> u64;
    fn validate_mesh(&mut self, mesh: &mut MeshRecord, verbose: bool);
    fn calc_edges(&mut self, mesh: &mut MeshRecord);
    fn read_custom_properties(&mut self, element: u64, target: u64, enums_as_strings: bool);
    fn add_armature_modifier(&mut self, object: u64, armature: u64);
    fn add_subdivision_modifier(
        &mut self, object: u64, preview_levels: i32, render_levels: i32, sharp_corners: bool);
    fn assign_material(&mut self, object: u64, material: u64, slot: i32, object_link: bool);
    fn node_matrix_to_obj(&mut self, node: u64, object: u64);
    fn warn(&mut self, message: &str);
    fn object_parent_loop(&self, armature: u64, object: u64) -> bool;
    fn set_object_parent(&mut self, object: u64, armature: u64, parent_inverse: &Mat4, local: &Mat4);
}

pub fn is_skin_deformer_usable(mesh: &FbxMesh, skin: &SkinDeformer) -> bool {
    !skin.clusters.is_empty()
        && mesh.num_vertices() > 0
        && skin.vertices.len() == mesh.num_vertices()
}
pub fn find_bind_cluster<'a>(
    skin: &'a SkinDeformer, mapping: &Mapping,
) -> Option<&'a SkinCluster> {
    skin.clusters.iter().find(|cluster| {
        cluster.num_weights > 0 && mapping.bone_to_armature.contains_key(&cluster.bone_node)
    })
}
pub fn mesh_bind_matrix(cluster: &SkinCluster) -> Mat4 {
    mat4_mul(&cluster.bind_to_world, &cluster.geometry_to_bone)
}

/// Bake per-vertex corrections from a mesh's own bind pose into the
/// armature's shared rest pose, weighted by skin weights. Empty when
/// no correction is needed or it cannot be applied (multiple
/// armatures, foreign bones, non-invertible bind matrix).
pub fn calc_mesh_bind_corrections(mesh: &FbxMesh, mapping: &Mapping) -> Vec<Mat4> {
    let mut skin: Option<&SkinDeformer> = None;
    let mut bind_cluster: Option<&SkinCluster> = None;
    for deformer in &mesh.skin_deformers {
        if !is_skin_deformer_usable(mesh, deformer) { continue; }
        if let Some(cluster) = find_bind_cluster(deformer, mapping) {
            if skin.is_some() { return Vec::new(); }
            skin = Some(deformer);
            bind_cluster = Some(cluster);
        }
    }
    let (Some(skin), Some(bind_cluster)) = (skin, bind_cluster) else {
        return Vec::new();
    };
    let armature = mapping.bone_to_armature[&bind_cluster.bone_node];
    let mesh_bind = mesh_bind_matrix(bind_cluster);
    let determinant = mat4_determinant(&mesh_bind);
    if !determinant.is_finite() || determinant.abs() < 1e-150 {
        return Vec::new();
    }
    let world_to_mesh = mat4_invert(&mesh_bind);
    let mut cluster_corrections = vec![MAT4_IDENTITY; skin.clusters.len()];
    let mut has_conflict = false;
    for (index, cluster) in skin.clusters.iter().enumerate() {
        if cluster.num_weights == 0 { continue; }
        if mapping.bone_to_armature.get(&cluster.bone_node) != Some(&armature) {
            return Vec::new();
        }
        let Some(shared_bind) = mapping.bone_to_bind_matrix.get(&cluster.bone_node) else {
            return Vec::new();
        };
        let differs = (0..4).any(|col| {
            (0..4).any(|row| {
                (shared_bind[col][row] - cluster.bind_to_world[col][row]).abs() > 1e-5
            })
        });
        has_conflict |= differs;
        let geometry_to_shared = mat4_mul(shared_bind, &cluster.geometry_to_bone);
        cluster_corrections[index] = mat4_mul(&world_to_mesh, &geometry_to_shared);
    }
    if !has_conflict { return Vec::new(); }
    let mut vertex_corrections = Vec::with_capacity(mesh.num_vertices());
    for vertex in &skin.vertices {
        let mut correction = MAT4_ZERO;
        let mut total_weight = 0.0f32;
        for weight in &skin.weights[vertex.weight_begin..vertex.weight_begin + vertex.num_weights] {
            let w = weight.weight as f32;
            for col in 0..4 {
                for row in 0..4 {
                    correction[col][row] +=
                        cluster_corrections[weight.cluster_index][col][row] * w as f64;
                }
            }
            total_weight += w;
        }
        if total_weight > 0.0 && total_weight.is_finite() {
            for col in 0..4 {
                for row in 0..4 { correction[col][row] /= total_weight as f64; }
            }
            vertex_corrections.push(correction);
        } else {
            vertex_corrections.push(MAT4_IDENTITY);
        }
    }
    vertex_corrections
}

fn import_vertex_positions(fmesh: &FbxMesh, mesh: &mut MeshRecord) {
    mesh.positions = fmesh.positions.iter()
        .map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]).collect();
}
fn apply_bind_corrections(mesh: &mut MeshRecord, corrections: &[Mat4]) {
    if corrections.is_empty() { return; }
    for (position, correction) in mesh.positions.iter_mut().zip(corrections) {
        *position = transform_point(correction, *position);
    }
    mesh.positions_changed = true;
}
fn import_faces(fmesh: &FbxMesh, mesh: &mut MeshRecord) {
    mesh.face_offsets = fmesh.faces.iter().map(|(begin, _)| *begin as i32).collect();
    mesh.corner_verts = fmesh.vertex_indices.iter().map(|i| *i as i32).collect();
}
fn import_face_material_indices(fmesh: &FbxMesh, mesh: &mut MeshRecord) {
    if fmesh.face_material.len() == fmesh.num_faces() {
        mesh.attributes.insert(
            "material_index".into(), AttrData::Ints(fmesh.face_material.clone()));
    }
}
fn import_face_smoothing(fmesh: &FbxMesh, mesh: &mut MeshRecord) {
    if !fmesh.face_smoothing_mask.is_empty()
        && fmesh.face_smoothing_mask.len() == fmesh.num_faces()
    {
        mesh.attributes.insert(
            "sharp_face".into(),
            AttrData::Bools(fmesh.face_smoothing_mask.iter().map(|m| *m == 0).collect()));
    }
}
/// FBX creases are OpenSubdiv sharpness / 10; Blender's mapping is
/// nonlinear (stand-in inverse).
pub fn crease_from_fbx(value: f64) -> f32 {
    let sharpness = (value * 10.0) as f32;
    if sharpness <= 0.0 { 0.0 } else { sharpness / (sharpness + 1.0) }
}
fn import_vertex_creases(fmesh: &FbxMesh, mesh: &mut MeshRecord) {
    let Some(creases) = &fmesh.vertex_crease else { return };
    let mut values = vec![0.0f32; mesh.positions.len()];
    for (i, &vertex) in fmesh.vertex_indices.iter().enumerate() {
        if let Some(slot) = values.get_mut(vertex as usize) {
            *slot = crease_from_fbx(creases[i]);
        }
    }
    mesh.attributes.insert("crease_vert".into(), AttrData::Floats(values));
}
fn import_edges(fmesh: &FbxMesh, mesh: &mut MeshRecord) {
    mesh.edges = fmesh.edges.iter().map(|(a, b)| {
        [fmesh.vertex_indices[*a] as i32, fmesh.vertex_indices[*b] as i32]
    }).collect();
    if !fmesh.edge_crease.is_empty() && fmesh.edge_crease.len() == fmesh.num_edges() {
        mesh.attributes.insert(
            "crease_edge".into(),
            AttrData::Floats(fmesh.edge_crease.iter().map(|v| crease_from_fbx(*v)).collect()));
    }
    if !fmesh.edge_smoothing.is_empty() && fmesh.edge_smoothing.len() == fmesh.num_edges() {
        mesh.attributes.insert(
            "sharp_edge".into(),
            AttrData::Bools(fmesh.edge_smoothing.iter().map(|s| !s).collect()));
    }
}
fn unique_attr_name(mesh: &MeshRecord, name: &str) -> String {
    if !mesh.attributes.contains_key(name) { return name.to_string(); }
    let mut counter = 1;
    loop {
        let candidate = format!("{name}.{counter:03}");
        if !mesh.attributes.contains_key(&candidate) { return candidate; }
        counter += 1;
    }
}
fn import_uvs(fmesh: &FbxMesh, mesh: &mut MeshRecord) {
    let mut set_active = true;
    for uv_set in &fmesh.uv_sets {
        let attr_name = unique_attr_name(mesh, &uv_set.name);
        if set_active {
            mesh.active_uv = attr_name.clone();
            mesh.default_uv = attr_name.clone();
            set_active = false;
        }
        if uv_set.values.is_empty() { continue; }
        let values: Vec<[f32; 2]> = uv_set.indices.iter().map(|&index| {
            // ufbx clamping is off; clamp here.
            let clamped = (index as usize).min(uv_set.values.len() - 1);
            [uv_set.values[clamped][0] as f32, uv_set.values[clamped][1] as f32]
        }).collect();
        mesh.attributes.insert(attr_name, AttrData::Float2s(values));
    }
}
fn rgba_float_to_uchar(color: [f64; 4]) -> [u8; 4] {
    color.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
}
fn import_colors(fmesh: &FbxMesh, mesh: &mut MeshRecord, mode: VertexColorMode) {
    let mut first_name = String::new();
    for color_set in &fmesh.color_sets {
        let attr_name = unique_attr_name(mesh, &color_set.name);
        if first_name.is_empty() { first_name = attr_name.clone(); }
        if color_set.values.is_empty() { continue; }
        let clamped = |index: u32| {
            color_set.values[(index as usize).min(color_set.values.len() - 1)]
        };
        match mode {
            VertexColorMode::Srgb => {
                let values: Vec<[u8; 4]> = color_set.indices.iter()
                    .map(|&i| rgba_float_to_uchar(clamped(i))).collect();
                mesh.attributes.insert(attr_name, AttrData::ColorsByte(values));
            }
            VertexColorMode::Linear => {
                let values: Vec<[f32; 4]> = color_set.indices.iter()
                    .map(|&i| clamped(i).map(|v| v as f32)).collect();
                mesh.attributes.insert(attr_name, AttrData::ColorsFloat(values));
            }
            VertexColorMode::None => unreachable!(),
        }
    }
    if !first_name.is_empty() {
        mesh.active_color = first_name.clone();
        mesh.default_color = first_name;
    }
}
/// Custom normals go into a temporary corner attribute first, so
/// mesh validation cannot lose them; invalid indices discard it.
fn import_normals_into_temp_attribute(fmesh: &FbxMesh, mesh: &mut MeshRecord) -> bool {
    let Some(indices) = &fmesh.normal_indices else { return false };
    let mut normals = Vec::with_capacity(indices.len());
    for &index in indices {
        if index == u32::MAX { return false; } // UFBX_NO_INDEX
        let n = fmesh.normal_values[index as usize];
        normals.push([n[0] as f32, n[1] as f32, n[2] as f32]);
    }
    mesh.attributes.insert(TEMP_CUSTOM_NORMALS_NAME.into(), AttrData::Float3s(normals));
    true
}
pub fn get_skin_bone_name_set(mapping: &Mapping, fmesh: &FbxMesh) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for skin in &fmesh.skin_deformers {
        if !is_skin_deformer_usable(fmesh, skin) { continue; }
        for cluster in &skin.clusters {
            if cluster.num_weights == 0 { continue; }
            let name = mapping.node_to_name.get(&cluster.bone_node).cloned().unwrap_or_default();
            if !names.contains(&name) { names.push(name); }
        }
    }
    names
}
fn ensure_weight(weights: &mut Vec<(usize, f32)>, group: usize, weight: f32) {
    if let Some(entry) = weights.iter_mut().find(|(g, _)| *g == group) {
        entry.1 = weight;
    } else {
        weights.push((group, weight));
    }
}
fn import_skin_vertex_groups(mapping: &Mapping, fmesh: &FbxMesh, mesh: &mut MeshRecord) {
    if fmesh.skin_deformers.is_empty() { return; }
    let bone_set = get_skin_bone_name_set(mapping, fmesh);
    if bone_set.is_empty() { return; }
    if mesh.deform_weights.len() != mesh.positions.len() {
        mesh.deform_weights = vec![Vec::new(); mesh.positions.len()];
    }
    for skin in &fmesh.skin_deformers {
        if !is_skin_deformer_usable(fmesh, skin) { continue; }
        for cluster in &skin.clusters {
            if cluster.num_weights == 0 { continue; }
            let bone_name =
                mapping.node_to_name.get(&cluster.bone_node).cloned().unwrap_or_default();
            let Some(group_index) = bone_set.iter().position(|n| n == &bone_name) else {
                continue;
            };
            for i in 0..cluster.num_weights {
                let vertex = cluster.vertices[i] as i64;
                if index_in_range(vertex, mesh.deform_weights.len()) {
                    ensure_weight(
                        &mut mesh.deform_weights[vertex as usize],
                        group_index, cluster.weights[i]);
                }
            }
        }
    }
}
fn expand_shape_key_range(block: &mut ShapeKeyBlock, min: f32, max: f32) {
    if min < block.slidermin {
        block.slidermin = (-10.0f32).max((2.0 * min).floor());
    }
    if max > block.slidermax {
        block.slidermax = 10.0f32.min((2.0 * max).ceil());
    }
}
fn import_blend_shapes(
    mapping: &mut Mapping, fmesh: &FbxMesh, mesh: &mut MeshRecord, corrections: &[Mat4],
) -> bool {
    let mut any = false;
    for channel in &fmesh.blend_channels {
        // Only the final target keyframe of a channel is taken.
        let Some(shape_name) = &channel.target_shape_name else { continue };
        if !any {
            mesh.shape_keys.push(ShapeKeyBlock {
                name: "Basis".into(), slidermin: 0.0, slidermax: 1.0,
                data: mesh.positions.clone(), ..ShapeKeyBlock::default()
            });
            any = true;
        }
        let weight = channel.weight as f32;
        let mut block = ShapeKeyBlock {
            name: shape_name.clone(), slidermin: 0.0, slidermax: 1.0,
            data: mesh.positions.clone(), ..ShapeKeyBlock::default()
        };
        expand_shape_key_range(&mut block, weight, weight);
        block.curval = weight.clamp(block.slidermin, block.slidermax);
        for (i, &vertex) in channel.offset_vertices.iter().enumerate() {
            if !index_in_range(vertex as i64, mesh.positions.len()) { continue; }
            let delta = channel.position_offsets[i];
            let mut offset = [delta[0] as f32, delta[1] as f32, delta[2] as f32];
            if !corrections.is_empty() {
                offset = transform_direction(&corrections[vertex as usize], offset);
            }
            let data = &mut block.data[vertex as usize];
            data[0] += offset[0];
            data[1] += offset[1];
            data[2] += offset[2];
        }
        let block_index = mesh.shape_keys.len();
        mesh.shape_keys.push(block);
        mapping.el_to_shape_key.insert(channel.element, (mesh.id, block_index));
    }
    any
}
/// Blender "FullWeights": per-shape weighted vertex group.
fn import_blend_shape_full_weights(
    mapping: &Mapping, fmesh: &FbxMesh, mesh: &mut MeshRecord,
) {
    for channel in &fmesh.blend_channels {
        let Some(&(_, block_index)) = mapping.el_to_shape_key.get(&channel.element) else {
            continue;
        };
        if channel.offset_weights.len() != channel.offset_vertices.len() { continue; }
        let all_one = channel.offset_weights.iter().all(|w| *w == 1.0);
        let all_unorm = channel.offset_weights.iter().all(|w| (0.0..=1.0).contains(w));
        if all_one || !all_unorm { continue; }
        let block_name = mesh.shape_keys[block_index].name.clone();
        let group_index = match mesh.vertex_group_names.iter().position(|n| n == &block_name) {
            Some(index) => index,
            None => {
                mesh.vertex_group_names.push(block_name.clone());
                mesh.vertex_group_names.len() - 1
            }
        };
        if mesh.deform_weights.len() != mesh.positions.len() {
            mesh.deform_weights = vec![Vec::new(); mesh.positions.len()];
        }
        for (i, &vertex) in channel.offset_vertices.iter().enumerate() {
            if index_in_range(vertex as i64, mesh.deform_weights.len()) {
                ensure_weight(
                    &mut mesh.deform_weights[vertex as usize],
                    group_index, channel.offset_weights[i] as f32);
            }
        }
        mesh.shape_keys[block_index].vgroup = block_name;
    }
}

pub fn import_meshes<P: MeshProvider>(
    provider: &mut P,
    meshes: &[FbxMesh],
    mapping: &mut Mapping,
    params: &FbxImportParams,
    out_meshes: &mut Vec<MeshRecord>,
) {
    // Mesh data is built outside Main (in parallel upstream).
    let mut built: Vec<Option<(MeshRecord, Vec<Mat4>)>> = Vec::new();
    for fmesh in meshes {
        if fmesh.instances.is_empty() {
            built.push(None);
            continue;
        }
        if !size_fits_in_int(fmesh.num_vertices())
            || !size_fits_in_int(fmesh.num_edges())
            || !size_fits_in_int(fmesh.num_faces())
            || !size_fits_in_int(fmesh.num_indices())
        {
            provider.warn(&format!(
                "Mesh '{}' too large to import, exceeds max int size", fmesh.name));
            built.push(None);
            continue;
        }
        let mut mesh = MeshRecord {
            name: if fmesh.name.is_empty() { "Mesh".into() } else { fmesh.name.clone() },
            ..MeshRecord::default()
        };
        let corrections = calc_mesh_bind_corrections(fmesh, mapping);
        import_vertex_positions(fmesh, &mut mesh);
        import_faces(fmesh, &mut mesh);
        import_face_material_indices(fmesh, &mut mesh);
        import_face_smoothing(fmesh, &mut mesh);
        import_edges(fmesh, &mut mesh);
        import_vertex_creases(fmesh, &mut mesh);
        import_uvs(fmesh, &mut mesh);
        if params.vertex_colors != VertexColorMode::None {
            import_colors(fmesh, &mut mesh, params.vertex_colors);
        }
        let has_custom_normals = params.use_custom_normals
            && import_normals_into_temp_attribute(fmesh, &mut mesh);
        import_skin_vertex_groups(mapping, fmesh, &mut mesh);
        mesh.vertex_group_names = get_skin_bone_name_set(mapping, fmesh);
        if params.validate_meshes {
            provider.validate_mesh(&mut mesh, cfg!(debug_assertions));
        } else {
            provider.calc_edges(&mut mesh);
        }
        if has_custom_normals {
            if let Some(AttrData::Float3s(normals)) =
                mesh.attributes.remove(TEMP_CUSTOM_NORMALS_NAME)
            {
                mesh.custom_normals = Some(normals);
            }
        }
        // Normals are surface-relative; bake corrections after them.
        apply_bind_corrections(&mut mesh, &corrections);
        let shape_corrections =
            if fmesh.blend_channels.is_empty() { Vec::new() } else { corrections };
        built.push(Some((mesh, shape_corrections)));
    }
    // Final objects in Main, serially.
    for (fmesh, entry) in meshes.iter().zip(built) {
        let Some((mut mesh, shape_corrections)) = entry else { continue };
        mesh.id = provider.create_mesh(&mesh.name.clone());
        if params.use_custom_props {
            provider.read_custom_properties(fmesh.id, mesh.id, params.props_enum_as_string);
        }
        let any_shapes = import_blend_shapes(mapping, fmesh, &mut mesh, &shape_corrections);
        let mesh_id = mesh.id;
        out_meshes.push(mesh);
        let mesh_index = out_meshes.len() - 1;
        for node in &fmesh.instances {
            let name = if node.is_geometry_transform_helper {
                format!("{}_GeomAdjust", node.parent_name)
            } else if node.name.is_empty() {
                "Untitled".to_string()
            } else {
                node.name.clone()
            };
            let object = provider.create_object(
                &name, mesh_id, !node.visible, if any_shapes { 1 } else { 0 });
            let mut first_armature = None;
            let mut first_bind_cluster = None;
            for skin in &fmesh.skin_deformers {
                if !is_skin_deformer_usable(fmesh, skin) { continue; }
                if let Some(bind_cluster) = find_bind_cluster(skin, mapping) {
                    let armature = mapping.bone_to_armature[&bind_cluster.bone_node];
                    provider.add_armature_modifier(object, armature);
                    if first_armature.is_none() {
                        first_armature = Some(armature);
                        first_bind_cluster = Some(bind_cluster.clone());
                    }
                }
            }
            if any_shapes {
                import_blend_shape_full_weights(mapping, fmesh, &mut out_meshes[mesh_index]);
            }
            if !fmesh.materials.is_empty() && node.materials.len() == fmesh.materials.len() {
                let mut mat_index = 0;
                for (mesh_mat, node_mat) in fmesh.materials.iter().zip(node.materials.iter()) {
                    let mesh_material = mesh_mat.and_then(|id| mapping.mat_to_material.get(&id));
                    let node_material = node_mat.and_then(|id| mapping.mat_to_material.get(&id));
                    if let Some(&material) = mesh_material {
                        mat_index += 1;
                        provider.assign_material(object, material, mat_index, false);
                        if let Some(&node_material) = node_material {
                            if node_material != material {
                                provider.assign_material(object, node_material, mat_index, true);
                            }
                        }
                    }
                }
            }
            if params.import_subdivision
                && !fmesh.subdivision_disabled
                && (fmesh.subdivision_preview_levels > 0
                    || fmesh.subdivision_render_levels > 0)
            {
                provider.add_subdivision_modifier(
                    object,
                    fmesh.subdivision_preview_levels,
                    fmesh.subdivision_render_levels,
                    fmesh.subdivision_sharp_corners);
            }
            if params.use_custom_props {
                provider.read_custom_properties(node.node, object, params.props_enum_as_string);
            }
            if let (Some(armature), Some(bind_cluster)) = (first_armature, first_bind_cluster) {
                mapping.skinned_meshes.push(SkinnedMesh {
                    node: node.clone(), object, armature, bind_cluster,
                });
            }
            provider.node_matrix_to_obj(node.node, object);
            mapping.el_to_object.insert(node.node, object);
            mapping.imported_objects.push(object);
        }
    }
}

pub fn setup_skinned_mesh_parenting<P: MeshProvider>(provider: &mut P, mapping: &mut Mapping) {
    for mesh in mapping.skinned_meshes.clone() {
        // Avoid parenting cycles when the armature is below the mesh.
        if provider.object_parent_loop(mesh.armature, mesh.object) {
            continue;
        }
        let world_to_arm = mapping.armature_world_to_arm_node_matrix
            .get(&mesh.armature).copied().unwrap_or(MAT4_IDENTITY);
        let local = mat4_mul(&world_to_arm, &mesh.node.geometry_to_world);
        let world_to_arm_pose = mapping.armature_world_to_arm_pose_matrix
            .get(&mesh.armature).copied().unwrap_or(MAT4_IDENTITY);
        let local_inv = mat4_invert(&local);
        let mesh_bind = mesh_bind_matrix(&mesh.bind_cluster);
        let bind_to_local = mat4_mul(&mesh_bind, &local_inv);
        let parent_inverse = mat4_mul(&world_to_arm_pose, &bind_to_local);
        provider.set_object_parent(mesh.object, mesh.armature, &parent_inverse, &local);
        mapping.meshes_reparented_to_armature.insert(mesh.object);
    }
}
