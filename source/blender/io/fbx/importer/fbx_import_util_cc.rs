//! Rust equivalent of upstream Blender file `source/blender/io/fbx/importer/fbx_import_util.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/fbx/importer/fbx_import_util.cc";
pub const ORIGINAL_LINES: u32 = 411;
pub const STATUS: &str = "written-partial: ufbx math and IDProperty storage replaced by local math and stand-in property records; XXH3 name hash replaced by a local hash with the same truncation format";

use std::collections::{HashMap, HashSet};

pub const OB_CAMERA: i32 = 11;
pub const OB_LAMP: i32 = 10;
pub const PARBONE: i32 = 7;
pub const MAX_IDPROP_NAME: usize = 64;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f64, pub y: f64, pub z: f64 }
impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self { Self { x, y, z } }
    pub fn length(&self) -> f64 { (self.x * self.x + self.y * self.y + self.z * self.z).sqrt() }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat { pub x: f64, pub y: f64, pub z: f64, pub w: f64 }
impl Default for Quat {
    fn default() -> Self { Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 } }
}
impl Quat {
    pub fn conjugate(&self) -> Self { Self { x: -self.x, y: -self.y, z: -self.z, w: self.w } }
    pub fn mul(&self, other: &Quat) -> Quat {
        Quat {
            w: self.w * other.w - self.x * other.x - self.y * other.y - self.z * other.z,
            x: self.w * other.x + self.x * other.w + self.y * other.z - self.z * other.y,
            y: self.w * other.y - self.x * other.z + self.y * other.w + self.z * other.x,
            z: self.w * other.z + self.x * other.y - self.y * other.x + self.z * other.w,
        }
    }
    pub fn rotate_vec3(&self, v: Vec3) -> Vec3 {
        let q = Quat { x: v.x, y: v.y, z: v.z, w: 0.0 };
        let r = self.mul(&q).mul(&self.conjugate());
        Vec3::new(r.x, r.y, r.z)
    }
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
            scale: Vec3::new(1.0, 1.0, 1.0),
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
    // r[col][row] basis columns, scaled.
    let s = [t.scale.x, t.scale.y, t.scale.z];
    let mut m = MAT4_IDENTITY;
    for col in 0..3 {
        for row in 0..3 { m[col][row] = r[col][row] * s[col]; }
    }
    m[3] = [t.translation.x, t.translation.y, t.translation.z, 1.0];
    m
}
pub fn matrix_to_transform(m: &Mat4) -> Transform {
    let scale = Vec3::new(
        Vec3::new(m[0][0], m[0][1], m[0][2]).length(),
        Vec3::new(m[1][0], m[1][1], m[1][2]).length(),
        Vec3::new(m[2][0], m[2][1], m[2][2]).length(),
    );
    let inv = [
        if scale.x != 0.0 { 1.0 / scale.x } else { 0.0 },
        if scale.y != 0.0 { 1.0 / scale.y } else { 0.0 },
        if scale.z != 0.0 { 1.0 / scale.z } else { 0.0 },
    ];
    // Rotation rows.
    let r = [
        [m[0][0] * inv[0], m[1][0] * inv[1], m[2][0] * inv[2]],
        [m[0][1] * inv[0], m[1][1] * inv[1], m[2][1] * inv[2]],
        [m[0][2] * inv[0], m[1][2] * inv[1], m[2][2] * inv[2]],
    ];
    let trace = r[0][0] + r[1][1] + r[2][2];
    let rotation = if trace > 0.0 {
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
    };
    Transform {
        translation: Vec3::new(m[3][0], m[3][1], m[3][2]),
        rotation,
        scale,
    }
}

#[derive(Clone, Debug, Default)]
pub struct KeyBlock {
    pub name: String,
    pub slidermin: f32,
    pub slidermax: f32,
}
/// Expand a shape key slider range to cover the weights, leaving
/// editing room, within the hard [-10, 10] RNA limits. Returns a
/// warning when weights fall outside the supported range.
pub fn expand_shape_key_range(
    block: &mut KeyBlock, min_weight: f32, max_weight: f32,
) -> Option<String> {
    const HARD_MIN: f32 = -10.0;
    const HARD_MAX: f32 = 10.0;
    if min_weight < block.slidermin {
        block.slidermin = HARD_MIN.max((2.0 * min_weight).floor());
    }
    if max_weight > block.slidermax {
        block.slidermax = HARD_MAX.min((2.0 * max_weight).ceil());
    }
    if min_weight < HARD_MIN || max_weight > HARD_MAX {
        Some(format!(
            "Shape key '{}' has weights outside the supported range [-10, 10]", block.name))
    } else {
        None
    }
}
pub fn get_fbx_name<'a>(name: &'a str, default: &'a str) -> &'a str {
    if name.is_empty() { default } else { name }
}

#[derive(Clone, Debug, Default)]
pub struct ObjectRecord {
    pub id: u64,
    pub object_type: i32,
    pub parent: Option<u64>,
    pub parent_type: Option<i32>,
    pub partype: i32,
    pub parsubstr: String,
    pub matrix: Mat4,
}
/// Baking axis conversion rotates object data, except cameras/lights
/// whose local axes have meaning.
pub fn bake_axes_rotates_object_data(obj: &ObjectRecord) -> bool {
    obj.object_type != OB_CAMERA && obj.object_type != OB_LAMP
}
/// Whether the parent space is rotated by baking (not for
/// bone-parented objects, cameras or lights).
pub fn bake_axes_rotates_parent_space(obj: &ObjectRecord) -> bool {
    obj.parent.is_some()
        && obj.partype != PARBONE
        && obj.parent_type.is_some_and(|t| t != OB_CAMERA && t != OB_LAMP)
}
#[derive(Clone, Debug)]
pub struct MappingView {
    pub rotate_scene: bool,
    pub scene_rotation: Quat,
    pub bake_axes: bool,
    pub bake_axes_matrix: Mat4,
    pub bake_axes_rotation: Quat,
    pub node_is_blender_bone: HashSet<u64>,
    pub bone_to_armature: HashMap<u64, u64>,
    pub node_to_name: HashMap<u64, String>,
    pub bone_to_length: HashMap<u64, f64>,
    pub bone_to_correction: HashMap<u64, Mat4>,
}
impl Default for MappingView {
    fn default() -> Self {
        Self {
            rotate_scene: false, scene_rotation: Quat::default(),
            bake_axes: false, bake_axes_matrix: MAT4_IDENTITY,
            bake_axes_rotation: Quat::default(),
            node_is_blender_bone: HashSet::new(), bone_to_armature: HashMap::new(),
            node_to_name: HashMap::new(), bone_to_length: HashMap::new(),
            bone_to_correction: HashMap::new(),
        }
    }
}
impl MappingView {
    pub fn calc_bone_child_offset_matrix(&self, bone_node: u64) -> Mat4 {
        let mut offset = match self.bone_to_correction.get(&bone_node) {
            Some(c) => mat4_invert(c),
            None => MAT4_IDENTITY,
        };
        offset[3][1] = -self.bone_to_length.get(&bone_node).copied().unwrap_or(0.0);
        offset
    }
}
/// Adjust a local transform for manual orientation / baked axes:
/// left rotation when the containing space rotates, inverse right
/// rotation (and scale-axis permutation) when data rotates.
pub fn adjust_object_transform(mapping: &MappingView, obj: &ObjectRecord, xform: &mut Transform) {
    if obj.parent.is_none() {
        if mapping.rotate_scene {
            xform.translation = mapping.scene_rotation.rotate_vec3(xform.translation);
            xform.rotation = mapping.scene_rotation.mul(&xform.rotation);
        }
    } else if mapping.bake_axes && bake_axes_rotates_parent_space(obj) {
        xform.translation = mapping.bake_axes_rotation.rotate_vec3(xform.translation);
        xform.rotation = mapping.bake_axes_rotation.mul(&xform.rotation);
    }
    if mapping.bake_axes && bake_axes_rotates_object_data(obj) {
        let rotation_inv = mapping.bake_axes_rotation.conjugate();
        xform.rotation = xform.rotation.mul(&rotation_inv);
        let m = &mapping.bake_axes_matrix;
        let scale = xform.scale;
        let components = [scale.x, scale.y, scale.z];
        let mut new_scale = [0.0; 3];
        for row in 0..3 {
            new_scale[row] = (0..3).map(|col| m[col][row].abs() * components[col]).sum();
        }
        xform.scale = Vec3::new(new_scale[0], new_scale[1], new_scale[2]);
    }
}
/// ufbx matrix to Blender float 4x4 (same column-major layout).
pub fn matrix_to_m44(src: &Mat4) -> [[f32; 4]; 4] {
    let mut dst = [[0.0f32; 4]; 4];
    for col in 0..3 {
        for row in 0..4 { dst[col][row] = src[col][row] as f32; }
    }
    dst[3] = [src[3][0] as f32, src[3][1] as f32, src[3][2] as f32, 1.0];
    dst
}
pub fn calc_bone_pose_matrix(
    local_xform: &Transform,
    adjust_post_scale: f64,
    local_bind_inv_matrix: &Mat4,
    correction: Option<&Mat4>,
) -> Mat4 {
    let mut xform = *local_xform;
    // Undo global scale ufbx applied for ignore-parent-scale bones.
    if adjust_post_scale != 1.0 {
        xform.scale.x /= adjust_post_scale;
        xform.scale.y /= adjust_post_scale;
        xform.scale.z /= adjust_post_scale;
    }
    let mut matrix = mat4_mul(local_bind_inv_matrix, &transform_to_matrix(&xform));
    if let Some(correction) = correction {
        // Express the pose in corrected axes: inv(c) * m * c.
        let correction_inv = mat4_invert(correction);
        matrix = mat4_mul(&mat4_mul(&correction_inv, &matrix), correction);
    }
    matrix
}
pub fn ufbx_matrix_to_obj(mtx: &Mat4, obj: &mut ObjectRecord) {
    obj.matrix = *mtx;
}
#[derive(Clone, Debug, Default)]
pub struct NodeRecord {
    pub id: u64,
    pub parent: Option<u64>,
    pub node_depth: i32,
    pub node_to_world: Mat4,
    pub node_to_parent: Mat4,
    pub geometry_to_node: Mat4,
    pub local_transform: Transform,
    pub is_camera: bool,
    pub is_light: bool,
    pub parent_is_camera: bool,
    pub parent_is_light: bool,
    pub adjust_post_rotation: Quat,
    pub parent_adjust_post_rotation: Quat,
    pub parent_node_to_world: Mat4,
}
impl NodeRecord {
    pub fn new(id: u64) -> Self {
        Self {
            id, node_to_world: MAT4_IDENTITY, node_to_parent: MAT4_IDENTITY,
            geometry_to_node: MAT4_IDENTITY, parent_node_to_world: MAT4_IDENTITY,
            ..Self::default()
        }
    }
}
pub fn camera_light_transform_to_matrix(transform: &Transform, node: &NodeRecord) -> Mat4 {
    let mut local = *transform;
    let mut correction = Transform::default();
    if node.is_camera || node.is_light {
        correction.rotation = node.adjust_post_rotation;
        local.rotation = local.rotation.mul(&correction.rotation.conjugate());
    }
    let mut matrix = mat4_mul(&transform_to_matrix(&local), &transform_to_matrix(&correction));
    if node.parent.is_some() && (node.parent_is_camera || node.parent_is_light) {
        correction.rotation = node.parent_adjust_post_rotation;
        let parent_post = transform_to_matrix(&correction);
        matrix = mat4_mul(&mat4_invert(&parent_post), &matrix);
    }
    matrix
}
pub fn node_matrix_to_obj(node: &NodeRecord, obj: &mut ObjectRecord, mapping: &MappingView) {
    let mut local = if node.node_depth < 2 { node.node_to_world } else { node.node_to_parent };
    if node.is_camera || node.is_light || node.parent_is_camera || node.parent_is_light {
        local = camera_light_transform_to_matrix(&node.local_transform, node);
        if node.node_depth < 2 && node.parent.is_some() {
            local = mat4_mul(&node.parent_node_to_world, &local);
        }
    }
    let mut mtx = mat4_mul(&local, &node.geometry_to_node);
    // Object parented to a bone: attach at the bone tail.
    if obj.parent.is_none() {
        if let Some(mut parbone) = node.parent {
            if mapping.node_is_blender_bone.contains(&parbone) {
                if let Some(&arm) = mapping.bone_to_armature.get(&parbone) {
                    if mapping.node_is_blender_bone.contains(&node.id) {
                        // Fake bone: parent to itself, identity matrix.
                        parbone = node.id;
                        mtx = MAT4_IDENTITY;
                    }
                    let offset = mapping.calc_bone_child_offset_matrix(parbone);
                    mtx = mat4_mul(&offset, &mtx);
                    obj.parent = Some(arm);
                    obj.partype = PARBONE;
                    obj.parsubstr =
                        mapping.node_to_name.get(&parbone).cloned().unwrap_or_default();
                }
            }
        }
    }
    ufbx_matrix_to_obj(&mtx, obj);
}

/// Long custom property names: prefix plus '_' and 7 hex digits of a
/// 28-bit hash of the full name, fitting MAX_IDPROP_NAME.
pub fn get_custom_property_name(name: &str) -> String {
    if name.len() < MAX_IDPROP_NAME { return name.to_string(); }
    const SUFFIX_SIZE: usize = 8;
    let mut end = (MAX_IDPROP_NAME - SUFFIX_SIZE).min(name.len());
    while end > 0 && !name.is_char_boundary(end) { end -= 1; }
    // Local stand-in hash (upstream: XXH3_64bits & 0x0fffffff).
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in name.bytes() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{}_{:07x}", &name[..end], hash & 0x0fff_ffff)
}

#[derive(Clone, Debug, PartialEq)]
pub enum CustomPropertyValue {
    Boolean(i64),
    Int(i64),
    Double(f64),
    String(String),
    ArrayDouble(Vec<f64>),
}
#[derive(Clone, Debug, PartialEq)]
pub struct UfbxProp {
    pub name: String,
    pub kind: String, // boolean/integer/number/string/vector/color/color_with_alpha
    pub user_defined: bool,
    pub has_value_str: bool,
    pub value_int: i64,
    pub value_real: f64,
    pub value_str: String,
    pub value_vec: Vec<f64>,
}
impl Default for UfbxProp {
    fn default() -> Self {
        Self {
            name: String::new(), kind: String::new(), user_defined: false,
            has_value_str: false, value_int: 0, value_real: 0.0,
            value_str: String::new(), value_vec: Vec::new(),
        }
    }
}
fn add_custom_property(
    group: &mut Vec<(String, CustomPropertyValue)>,
    property: Option<(String, CustomPropertyValue)>,
) {
    if let Some((name, value)) = property {
        if !group.iter().any(|(n, _)| n == &name) {
            group.push((name, value));
        }
    }
}
fn read_ufbx_property(
    prop: &UfbxProp, group: &mut Vec<(String, CustomPropertyValue)>, enums_as_strings: bool,
) {
    let name = get_custom_property_name(&prop.name);
    let mut property = None;
    match prop.kind.as_str() {
        "boolean" => {
            property = Some((name, CustomPropertyValue::Boolean(prop.value_int)));
        }
        "integer" => {
            let mut parsed_as_enum = false;
            if enums_as_strings && prop.has_value_str && !prop.value_str.is_empty() {
                // Enum names are '~' separated; pick by integer index.
                for (index, part) in prop.value_str.split('~').enumerate() {
                    if part.is_empty() { break; }
                    if index as i64 == prop.value_int {
                        property = Some((
                            name.clone(),
                            CustomPropertyValue::String(part.trim().to_string()),
                        ));
                        parsed_as_enum = true;
                        break;
                    }
                }
            }
            if !parsed_as_enum {
                property = Some((name, CustomPropertyValue::Int(prop.value_int)));
            }
        }
        "number" => {
            property = Some((name, CustomPropertyValue::Double(prop.value_real)));
        }
        "string" => {
            if name == "UDP3DSMAX" {
                // 3ds Max user properties: "name=value" per line.
                for line in prop.value_str.lines() {
                    if line.is_empty() { break; }
                    if let Some(eq) = line.find('=') {
                        let key = get_custom_property_name(line[..eq].trim());
                        add_custom_property(group, Some((
                            key,
                            CustomPropertyValue::String(line[eq + 1..].trim().to_string()),
                        )));
                    }
                }
            } else {
                property = Some((name, CustomPropertyValue::String(prop.value_str.clone())));
            }
        }
        "vector" | "color" => {
            let mut values = prop.value_vec.clone();
            values.resize(3, 0.0);
            property = Some((name, CustomPropertyValue::ArrayDouble(values)));
        }
        "color_with_alpha" => {
            let mut values = prop.value_vec.clone();
            values.resize(4, 0.0);
            property = Some((name, CustomPropertyValue::ArrayDouble(values)));
        }
        _ => {}
    }
    add_custom_property(group, property);
}
/// Read user-defined custom properties into an ID property group.
pub fn read_custom_properties(
    props: &[UfbxProp],
    group: &mut Vec<(String, CustomPropertyValue)>,
    enums_as_strings: bool,
) {
    for prop in props {
        if !prop.user_defined { continue; }
        read_ufbx_property(prop, group, enums_as_strings);
    }
}
