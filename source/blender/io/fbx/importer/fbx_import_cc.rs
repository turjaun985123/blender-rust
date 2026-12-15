//! Rust equivalent of upstream Blender file `source/blender/io/fbx/importer/fbx_import.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/fbx/importer/fbx_import.cc";
pub const ORIGINAL_LINES: u32 = 545;
pub const STATUS: &str = "written-partial: ufbx scene loading and Blender datablock creation behind FbxSceneProvider trait; axis conversion, camera/light/empty import and importer_main flow preserved";

use std::collections::{HashMap, HashSet};

pub const OB_EMPTY: i32 = 0;
pub const OB_MESH: i32 = 1;
pub const OB_LAMP: i32 = 10;
pub const OB_CAMERA: i32 = 11;
pub const CAM_PERSP: i32 = 0;
pub const CAM_ORTHO: i32 = 1;
pub const LA_LOCAL: i32 = 0;
pub const LA_SUN: i32 = 1;
pub const LA_SPOT: i32 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f64, pub y: f64, pub z: f64 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat { pub x: f64, pub y: f64, pub z: f64, pub w: f64 }
impl Default for Quat {
    fn default() -> Self { Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 } }
}
pub type Mat4 = [[f64; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}
pub fn mat4_transpose(m: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        for row in 0..4 { out[col][row] = m[row][col]; }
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
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub translation: Vec3, pub rotation: Quat, pub scale: Vec3 }
impl Default for Transform {
    fn default() -> Self {
        Self {
            translation: Vec3::default(), rotation: Quat::default(),
            scale: Vec3 { x: 1.0, y: 1.0, z: 1.0 },
        }
    }
}
pub fn transform_to_matrix(t: &Transform) -> Mat4 {
    let q = t.rotation;
    let (x, y, z, w) = (q.x, q.y, q.z, q.w);
    let r = [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + z * w), 2.0 * (x * z - y * w)],
        [2.0 * (x * y - z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + x * w)],
        [2.0 * (x * z + y * w), 2.0 * (y * z - x * w), 1.0 - 2.0 * (x * x + y * y)],
    ];
    let s = [t.scale.x, t.scale.y, t.scale.z];
    let mut m = MAT4_IDENTITY;
    for col in 0..3 {
        for row in 0..3 { m[col][row] = r[col][row] * s[col]; }
    }
    m[3] = [t.translation.x, t.translation.y, t.translation.z, 1.0];
    m
}
pub fn matrix_rotation_quat(m: &Mat4) -> Quat {
    let r = [
        [m[0][0], m[1][0], m[2][0]],
        [m[0][1], m[1][1], m[2][1]],
        [m[0][2], m[1][2], m[2][2]],
    ];
    let trace = r[0][0] + r[1][1] + r[2][2];
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        Quat { w: 0.25 * s, x: (r[2][1] - r[1][2]) / s, y: (r[0][2] - r[2][0]) / s, z: (r[1][0] - r[0][1]) / s }
    } else if r[0][0] > r[1][1] && r[0][0] > r[2][2] {
        let s = (1.0 + r[0][0] - r[1][1] - r[2][2]).sqrt() * 2.0;
        Quat { w: (r[2][1] - r[1][2]) / s, x: 0.25 * s, y: (r[0][1] + r[1][0]) / s, z: (r[0][2] + r[2][0]) / s }
    } else if r[1][1] > r[2][2] {
        let s = (1.0 + r[1][1] - r[0][0] - r[2][2]).sqrt() * 2.0;
        Quat { w: (r[0][2] - r[2][0]) / s, x: (r[0][1] + r[1][0]) / s, y: 0.25 * s, z: (r[1][2] + r[2][1]) / s }
    } else {
        let s = (1.0 + r[2][2] - r[0][0] - r[1][1]).sqrt() * 2.0;
        Quat { w: (r[1][0] - r[0][1]) / s, x: (r[0][2] + r[2][0]) / s, y: (r[1][2] + r[2][1]) / s, z: 0.25 * s }
    }
}
fn axis_vector(axis: i32) -> Vec3 {
    match axis {
        0 => Vec3 { x: 1.0, y: 0.0, z: 0.0 },
        1 => Vec3 { x: 0.0, y: 1.0, z: 0.0 },
        2 => Vec3 { x: 0.0, y: 0.0, z: 1.0 },
        3 => Vec3 { x: -1.0, y: 0.0, z: 0.0 },
        4 => Vec3 { x: 0.0, y: -1.0, z: 0.0 },
        _ => Vec3 { x: 0.0, y: 0.0, z: -1.0 },
    }
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    Vec3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}
/// Rotation taking the (forward, up) convention `from` to `to`,
/// as a column-major 3x3 embedded in a Mat4.
pub fn mat3_from_axis_conversion(
    from_forward: i32, from_up: i32, to_forward: i32, to_up: i32,
) -> Mat4 {
    let frame = |forward: i32, up: i32| {
        let f = axis_vector(forward);
        let u = axis_vector(up);
        let r = cross(u, f);
        [r, f, u] // columns: right, forward, up
    };
    let from = frame(from_forward, from_up);
    let to = frame(to_forward, to_up);
    // R = To * From^T
    let mut out = MAT4_IDENTITY;
    for col in 0..3 {
        for row in 0..3 {
            out[col][row] = (0..3).map(|k| {
                let to_rc = [to[0], to[1], to[2]][k];
                let to_val = [to_rc.x, to_rc.y, to_rc.z][row];
                let from_col = from[col];
                let from_val = [from_col.x, from_col.y, from_col.z][k];
                to_val * from_val
            }).sum();
        }
    }
    out
}
/// Round an axis-conversion matrix to exact entries; returns
/// whether it is not identity.
pub fn round_axis_matrix(matrix: &mut Mat4) -> bool {
    let mut is_identity = true;
    for col in 0..3 {
        for row in 0..3 {
            matrix[col][row] = matrix[col][row].round();
            is_identity &= matrix[col][row] == if col == row { 1.0 } else { 0.0 };
        }
    }
    !is_identity
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FbxImportParams {
    pub filepath: String,
    pub global_scale: f32,
    pub bake_space_transform: bool,
    pub use_manual_orientation: bool,
    pub forward_axis: i32,
    pub up_axis: i32,
    pub use_custom_normals: bool,
    pub use_custom_props: bool,
    pub props_enum_as_string: bool,
    pub use_anim: bool,
    pub anim_offset: f32,
    pub reports: Option<u64>,
}
#[derive(Clone, Debug, Default)]
pub struct NodeRecord {
    pub id: u64,
    pub name: String,
    pub parent: Option<u64>,
    pub is_root: bool,
    pub node_depth: i32,
    pub children_count: usize,
    pub visible: bool,
    pub attrib_type: String,
}
#[derive(Clone, Debug, Default)]
pub struct CameraRecord {
    pub name: String,
    pub instances: Vec<u64>,
    pub orthographic: bool,
    pub focal_length_mm: f32,
    pub film_size_inch: (f64, f64),
    pub near_plane: f64,
    pub far_plane: f64,
    pub props: HashMap<String, f64>,
    pub bool_props: HashMap<String, bool>,
}
#[derive(Clone, Debug, Default)]
pub struct LightRecord {
    pub name: String,
    pub instances: Vec<u64>,
    pub light_type: String, // point/directional/spot
    pub color: Vec3,
    pub intensity: f32,
    pub inner_angle: f32,
    pub outer_angle: f32,
    pub cast_shadows: bool,
    pub props: HashMap<String, f64>,
}
#[derive(Clone, Debug, Default)]
pub struct FbxScene {
    pub nodes: Vec<NodeRecord>,
    pub cameras: Vec<CameraRecord>,
    pub lights: Vec<LightRecord>,
    pub root_rotation: Quat,
    pub root_scale: f64,
    pub geometry_scale: f64,
    pub frames_per_second: f64,
    pub original_application: String,
}
#[derive(Clone, Debug, Default)]
pub struct ObjectRecord {
    pub id: u64,
    pub name: String,
    pub object_type: i32,
    pub data: Option<u64>,
    pub parent: Option<u64>,
    pub parent_type: Option<i32>,
    pub partype: i32,
    pub hidden_viewport: bool,
    pub local_matrix: Mat4,
    pub parent_inverse: Mat4,
}
impl ObjectRecord {
    pub fn new(id: u64, name: &str, object_type: i32) -> Self {
        Self {
            id, name: name.into(), object_type,
            local_matrix: MAT4_IDENTITY, parent_inverse: MAT4_IDENTITY,
            ..Self::default()
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Mapping {
    pub imported_objects: Vec<ObjectRecord>,
    pub el_to_object: HashMap<u64, u64>,
    pub node_is_blender_bone: HashSet<u64>,
    pub global_conv_matrix: Mat4,
    pub rotate_scene: bool,
    pub scene_matrix: Mat4,
    pub scene_rotation: Quat,
    pub bake_axes: bool,
    pub bake_axes_matrix: Mat4,
    pub bake_axes_rotation: Quat,
}
impl Mapping {
    pub fn new() -> Self {
        Self {
            global_conv_matrix: MAT4_IDENTITY, scene_matrix: MAT4_IDENTITY,
            bake_axes_matrix: MAT4_IDENTITY, ..Self::default()
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct CameraData {
    pub name: String,
    pub camera_type: i32,
    pub focus_distance: f32,
    pub dof_enabled: bool,
    pub lens: f32,
    pub sensor_x: f32,
    pub sensor_y: f32,
    pub ortho_scale: f32,
    pub shift_x: f32,
    pub shift_y: f32,
    pub clip_start: f32,
    pub clip_end: f32,
}
#[derive(Clone, Debug, Default)]
pub struct LightData {
    pub name: String,
    pub light_type: i32,
    pub color: Vec3,
    pub energy: f32,
    pub exposure: f32,
    pub shadow: bool,
    pub spot_size: f32,
    pub spot_blend: f32,
}
#[derive(Clone, Debug, Default)]
pub struct LoadOptions {
    pub filename: String,
    pub evaluate_skinning: bool,
    pub evaluate_caches: bool,
    pub load_external_files: bool,
    pub clean_skin_weights: bool,
    pub use_blender_pbr_material: bool,
    pub index_error_no_index: bool,
    pub geometry_transform_modify_geometry: bool,
    pub pivot_adjust_to_rotation_pivot: bool,
    pub space_conversion_modify_geometry: bool,
    pub target_axes: (String, String, String),
    pub target_unit_meters: f32,
    pub target_camera_axes: (String, String, String),
    pub target_light_axes: (String, String, String),
}

/// ufbx loading and Blender datablock operations.
pub trait FbxSceneProvider {
    fn file_exists(&self, filepath: &str) -> bool;
    fn load_scene(&mut self, options: &LoadOptions) -> Result<FbxScene, String>;
    fn import_materials(&mut self, ctx: &mut FbxImportContext);
    fn import_armatures(&mut self, ctx: &mut FbxImportContext);
    fn import_meshes(&mut self, ctx: &mut FbxImportContext);
    fn import_animation(&mut self, ctx: &mut FbxImportContext, fps: f64);
    fn setup_skinned_mesh_parenting(&mut self, ctx: &mut FbxImportContext);
    fn create_camera(&mut self, data: &CameraData) -> u64;
    fn create_light(&mut self, data: &LightData) -> u64;
    fn next_object_id(&mut self) -> u64;
    fn read_custom_properties(&mut self, element: u64, target: u64, enums_as_strings: bool);
    fn node_matrix_to_obj(&mut self, node: u64, object: &mut ObjectRecord, mapping: &Mapping);
    fn mesh_transform(&mut self, mesh: u64, matrix: &Mat4);
    fn report_error(&mut self, message: &str);
    fn report_warning(&mut self, message: &str);
    fn log_error(&mut self, message: &str);
    fn collection_editable(&self) -> bool;
    fn add_to_collection_and_select(&mut self, objects: &[ObjectRecord]);
}

pub struct FbxImportContext {
    pub scene: FbxScene,
    pub params: FbxImportParams,
    pub base_dir: String,
    pub mapping: Mapping,
}
impl FbxImportContext {
    pub fn new(scene: FbxScene, params: FbxImportParams) -> Self {
        let base_dir = match params.filepath.rfind('/') {
            Some(i) => params.filepath[..i].to_string(),
            None => String::new(),
        };
        let root_transform = Transform {
            translation: Vec3::default(),
            rotation: scene.root_rotation,
            scale: Vec3 { x: scene.root_scale, y: scene.root_scale, z: scene.root_scale },
        };
        let mut mapping = Mapping::new();
        mapping.global_conv_matrix = transform_to_matrix(&root_transform);
        let mut ctx = Self { scene, params, base_dir, mapping };
        ctx.init_axis_conversion();
        ctx
    }
    pub fn init_axis_conversion(&mut self) {
        let file_rotation = Transform {
            rotation: self.scene.root_rotation, ..Transform::default()
        };
        let file_matrix = transform_to_matrix(&file_rotation);
        let mut matrix = file_matrix;
        if self.params.use_manual_orientation {
            // Desired rotation: from Blender Y-forward/Z-up to the
            // requested forward/up axes.
            matrix = mat3_from_axis_conversion(
                1, 2, self.params.forward_axis, self.params.up_axis);
            let mut scene_matrix = mat4_mul(&matrix, &mat4_invert(&file_matrix));
            if round_axis_matrix(&mut scene_matrix) {
                self.mapping.rotate_scene = true;
                self.mapping.scene_matrix = scene_matrix;
                self.mapping.scene_rotation = matrix_rotation_quat(&scene_matrix);
            }
        }
        if self.params.bake_space_transform && round_axis_matrix(&mut matrix) {
            self.mapping.bake_axes = true;
            self.mapping.bake_axes_matrix = matrix;
            self.mapping.bake_axes_rotation = matrix_rotation_quat(&matrix);
        }
    }
    pub fn adjust_axis_conversion<P: FbxSceneProvider>(&mut self, provider: &mut P) {
        if !self.mapping.rotate_scene && !self.mapping.bake_axes { return; }
        let scene_rotation = self.mapping.scene_matrix;
        let rotation = self.mapping.bake_axes_matrix;
        let rotation_inv = mat4_transpose(&rotation);
        let mut meshes = HashSet::new();
        for obj in &mut self.mapping.imported_objects {
            let rotates_scene = self.mapping.rotate_scene && obj.parent.is_none();
            let rotates_data = self.mapping.bake_axes
                && obj.object_type != OB_CAMERA && obj.object_type != OB_LAMP;
            let rotates_parent = self.mapping.bake_axes
                && obj.parent.is_some() && obj.partype != 7
                && obj.parent_type.is_some_and(|t| t != OB_CAMERA && t != OB_LAMP);
            if rotates_data && obj.object_type == OB_MESH {
                if let Some(data) = obj.data { meshes.insert(data); }
            }
            if !rotates_scene && !rotates_data && !rotates_parent { continue; }
            let mut local = obj.local_matrix;
            if rotates_scene { local = mat4_mul(&scene_rotation, &local); }
            if rotates_parent {
                local = mat4_mul(&rotation, &local);
                obj.parent_inverse =
                    mat4_mul(&mat4_mul(&rotation, &obj.parent_inverse), &rotation_inv);
            }
            if rotates_data { local = mat4_mul(&local, &rotation_inv); }
            obj.local_matrix = local;
        }
        for mesh in meshes {
            provider.mesh_transform(mesh, &rotation);
        }
    }
    pub fn import_globals(&self, scene_fps: &mut (i32, f32)) {
        let fps = self.scene.frames_per_second;
        scene_fps.0 = fps.round() as i32;
        scene_fps.1 = scene_fps.0 as f32 / fps as f32;
    }
    fn node(&self, id: u64) -> Option<&NodeRecord> {
        self.scene.nodes.iter().find(|n| n.id == id)
    }
    pub fn import_cameras<P: FbxSceneProvider>(&mut self, provider: &mut P) {
        for fcam in self.scene.cameras.clone() {
            let Some(&node_id) = fcam.instances.first() else { continue };
            if !should_import_camera(&self.scene, &fcam) { continue; }
            let node = self.node(node_id).cloned().unwrap_or_default();
            const M_TO_IN: f64 = 0.0393700787;
            let sensor_x = (fcam.film_size_inch.0 / M_TO_IN) as f32;
            let data = CameraData {
                name: get_fbx_name(&fcam.name, "Camera").to_string(),
                camera_type: if fcam.orthographic { CAM_ORTHO } else { CAM_PERSP },
                focus_distance: (*fcam.props.get("FocusDistance").unwrap_or(&10.0)
                    * self.scene.geometry_scale * self.scene.root_scale) as f32,
                dof_enabled: *fcam.bool_props.get("UseDepthOfField").unwrap_or(&false),
                lens: fcam.focal_length_mm,
                sensor_x,
                sensor_y: (fcam.film_size_inch.1 / M_TO_IN) as f32,
                // Orthographic extent deliberately not used (Python parity).
                ortho_scale: *fcam.props.get("OrthoZoom").unwrap_or(&1.0) as f32,
                shift_x: (*fcam.props.get("FilmOffsetX").unwrap_or(&0.0)
                    / (M_TO_IN * sensor_x as f64)) as f32,
                shift_y: (*fcam.props.get("FilmOffsetY").unwrap_or(&0.0)
                    / (M_TO_IN * sensor_x as f64)) as f32,
                clip_start: (fcam.near_plane * self.scene.root_scale) as f32,
                clip_end: (fcam.far_plane * self.scene.root_scale) as f32,
            };
            let camera_id = provider.create_camera(&data);
            if self.params.use_custom_props {
                provider.read_custom_properties(node_id, camera_id, self.params.props_enum_as_string);
            }
            let object_id = provider.next_object_id();
            let mut obj = ObjectRecord::new(
                object_id, get_fbx_name(&node.name, "Untitled"), OB_CAMERA);
            obj.data = Some(camera_id);
            obj.hidden_viewport = !node.visible;
            if self.params.use_custom_props {
                provider.read_custom_properties(node_id, object_id, self.params.props_enum_as_string);
            }
            provider.node_matrix_to_obj(node_id, &mut obj, &self.mapping);
            self.mapping.el_to_object.insert(node_id, object_id);
            self.mapping.imported_objects.push(obj);
        }
    }
    pub fn import_lights<P: FbxSceneProvider>(&mut self, provider: &mut P) {
        for flight in self.scene.lights.clone() {
            let Some(&node_id) = flight.instances.first() else { continue };
            let node = self.node(node_id).cloned().unwrap_or_default();
            let mut data = LightData {
                name: get_fbx_name(&flight.name, "Light").to_string(),
                color: flight.color,
                energy: flight.intensity,
                exposure: *flight.props.get("Exposure").unwrap_or(&0.0) as f32,
                shadow: flight.cast_shadows,
                ..LightData::default()
            };
            match flight.light_type.as_str() {
                "point" => data.light_type = LA_LOCAL,
                "directional" => data.light_type = LA_SUN,
                "spot" => {
                    data.light_type = LA_SPOT;
                    data.spot_size = flight.outer_angle.to_radians();
                    data.spot_blend = 1.0 - flight.inner_angle / flight.outer_angle;
                }
                _ => {}
            }
            let light_id = provider.create_light(&data);
            if self.params.use_custom_props {
                provider.read_custom_properties(node_id, light_id, self.params.props_enum_as_string);
            }
            let object_id = provider.next_object_id();
            let mut obj = ObjectRecord::new(
                object_id, get_fbx_name(&node.name, "Untitled"), OB_LAMP);
            obj.data = Some(light_id);
            obj.hidden_viewport = !node.visible;
            if self.params.use_custom_props {
                provider.read_custom_properties(node_id, object_id, self.params.props_enum_as_string);
            }
            provider.node_matrix_to_obj(node_id, &mut obj, &self.mapping);
            self.mapping.el_to_object.insert(node_id, object_id);
            self.mapping.imported_objects.push(obj);
        }
    }
    pub fn import_empties<P: FbxSceneProvider>(&mut self, provider: &mut P) {
        for node in self.scene.nodes.clone() {
            if node.is_root
                || self.mapping.node_is_blender_bone.contains(&node.id)
                || self.mapping.el_to_object.contains_key(&node.id)
            {
                continue;
            }
            if (node.attrib_type == "camera" || node.attrib_type == "camera_switcher")
                && node.node_depth == 1 && node.children_count == 0
            {
                continue;
            }
            let object_id = provider.next_object_id();
            let mut obj = ObjectRecord::new(
                object_id, get_fbx_name(&node.name, "Untitled"), OB_EMPTY);
            obj.hidden_viewport = !node.visible;
            if self.params.use_custom_props {
                provider.read_custom_properties(node.id, object_id, self.params.props_enum_as_string);
            }
            provider.node_matrix_to_obj(node.id, &mut obj, &self.mapping);
            self.mapping.el_to_object.insert(node.id, object_id);
            self.mapping.imported_objects.push(obj);
        }
    }
    pub fn setup_hierarchy(&mut self) {
        let parents: HashMap<u64, Option<u64>> = self.scene.nodes.iter()
            .map(|n| (n.id, n.parent)).collect();
        for (element, object_id) in self.mapping.el_to_object.clone() {
            let Some(obj) = self.mapping.imported_objects.iter_mut()
                .find(|o| o.id == object_id) else { continue };
            if obj.parent.is_some() { continue; }
            if let Some(Some(parent_node)) = parents.get(&element) {
                if let Some(&parent_object) = self.mapping.el_to_object.get(parent_node) {
                    if parent_object != object_id {
                        obj.parent = Some(parent_object);
                    }
                }
            }
        }
    }
}
pub fn get_fbx_name<'a>(name: &'a str, default: &'a str) -> &'a str {
    if name.is_empty() { default } else { name }
}
/// MotionBuilder root viewport cameras are not imported.
pub fn should_import_camera(scene: &FbxScene, camera: &CameraRecord) -> bool {
    let Some(&node_id) = camera.instances.first() else { return false };
    let Some(node) = scene.nodes.iter().find(|n| n.id == node_id) else { return true };
    if node.node_depth == 1 && node.children_count == 0
        && scene.original_application == "MotionBuilder"
        && node.name == camera.name
        && [
            "Producer Perspective", "Producer Front", "Producer Back",
            "Producer Right", "Producer Left", "Producer Top", "Producer Bottom",
        ].contains(&node.name.as_str())
    {
        return false;
    }
    true
}

pub fn importer_main<P: FbxSceneProvider>(
    provider: &mut P,
    params: &FbxImportParams,
    scene_unit_scale_length: f32,
    scene_fps: Option<&mut (i32, f32)>,
    has_view_layer: bool,
) {
    if !provider.file_exists(&params.filepath) {
        provider.log_error(&format!("Failed to open FBX file '{}'", params.filepath));
        provider.report_error(&format!(
            "FBX Import: Cannot open file '{}'", params.filepath));
        return;
    }
    let options = LoadOptions {
        filename: params.filepath.clone(),
        evaluate_skinning: false,
        evaluate_caches: false,
        load_external_files: false,
        clean_skin_weights: true,
        use_blender_pbr_material: true,
        // Preserve invalid normal indices so the layer can be discarded.
        index_error_no_index: params.use_custom_normals,
        geometry_transform_modify_geometry: true,
        pivot_adjust_to_rotation_pivot: true,
        space_conversion_modify_geometry: params.bake_space_transform,
        target_axes: ("+X".into(), "+Z".into(), "-Y".into()),
        target_unit_meters: scene_unit_scale_length / params.global_scale,
        target_camera_axes: ("+X".into(), "+Y".into(), "+Z".into()),
        target_light_axes: ("+X".into(), "+Y".into(), "+Z".into()),
    };
    let scene = match provider.load_scene(&options) {
        Ok(scene) => scene,
        Err(description) => {
            provider.log_error(&format!(
                "Failed to import FBX file '{}': '{}'", params.filepath, description));
            provider.report_error(&format!(
                "FBX Import: Cannot import file '{}': '{}'", params.filepath, description));
            return;
        }
    };
    if has_view_layer && !provider.collection_editable() {
        provider.report_warning(
            "Could not find an editable collection in current scene, imported data will not be instantiated");
    }
    let fps = scene.frames_per_second;
    let mut ctx = FbxImportContext::new(scene, params.clone());
    if let Some(scene_fps) = scene_fps {
        ctx.import_globals(scene_fps);
    }
    provider.import_materials(&mut ctx);
    provider.import_armatures(&mut ctx);
    provider.import_meshes(&mut ctx);
    ctx.import_cameras(provider);
    ctx.import_lights(provider);
    ctx.import_empties(provider);
    ctx.setup_hierarchy();
    provider.setup_skinned_mesh_parenting(&mut ctx);
    ctx.adjust_axis_conversion(provider);
    if params.use_anim {
        provider.import_animation(&mut ctx, fps);
    }
    if has_view_layer {
        provider.add_to_collection_and_select(&ctx.mapping.imported_objects);
    }
}
