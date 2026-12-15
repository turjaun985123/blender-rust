//! Rust conversion of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_vector_rotate.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_vector_rotate.cc";
pub const ORIGINAL_LINES: u32 = 291;
pub const STATUS: &str = "written-partial: GPU/Cycles emission omitted; CPU rotation modes implemented";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "ShaderNodeVectorRotate";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "SH_NODE_VECTOR_ROTATE";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Vector Rotate";
/// Node class constant name.
pub const NODE_CLASS: &str = "NODE_CLASS_OP_VECTOR";
/// RNA property identifiers defined by this node.
pub const PROPERTIES: &[&str] = &[];

/// Stand-in 3-component vector (upstream float3 / socket vector value).
pub type Vec3 = [f32; 3];
/// Stand-in RGBA colour (upstream ColorRGBA socket value).
pub type Color = [f32; 4];

/// Socket value kinds used by this node's declaration table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketKind { Float, Int, Bool, Vector, Color, Shader, String }

/// One declared socket: name, kind, default value, and UI range.
#[derive(Clone, Copy, Debug)]
pub struct SocketDef {
    pub name: &'static str,
    pub kind: SocketKind,
    pub default: [f32; 4],
    pub min: f32,
    pub max: f32,
}
impl SocketDef {
    pub const fn new(name: &'static str, kind: SocketKind, default: [f32; 4], min: f32, max: f32) -> Self {
        Self { name, kind, default, min, max }
    }
    /// Default clamped into the declared range (scalar sockets).
    pub fn clamped_default(&self) -> f32 { self.default[0].clamp(self.min, self.max) }
}

/// One enum item of a node property: DNA value, RNA identifier, UI label.
#[derive(Clone, Copy, Debug)]
pub struct EnumItem { pub value: i32, pub identifier: &'static str, pub label: &'static str }

pub fn clamp01(x: f32) -> f32 { x.clamp(0.0, 1.0) }
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn mix_color(a: Color, b: Color, t: f32) -> Color {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t), lerp(a[3], b[3], t)]
}
pub fn fract(x: f32) -> f32 { x - x.floor() }
/// Deterministic integer hash of a lattice cell, in [0, 1).
pub fn hash_cell(x: i32, y: i32, z: i32, seed: u32) -> f32 {
    let mut h = seed ^ (x as u32).wrapping_mul(0x8da6_b343);
    h ^= (y as u32).wrapping_mul(0xd816_3841);
    h ^= (z as u32).wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13; h = h.wrapping_mul(0x1656_67b1); h ^= h >> 16;
    (h >> 8) as f32 / 16_777_216.0
}
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    if (edge1 - edge0).abs() < f32::EPSILON { return if x < edge0 { 0.0 } else { 1.0 }; }
    let t = clamp01((x - edge0) / (edge1 - edge0));
    t * t * (3.0 - 2.0 * t)
}

/// Declared input sockets, in declaration order.
pub const INPUTS: &[SocketDef] = &[
    SocketDef::new("Vector", SocketKind::Vector, [0.0, 0.0, 0.0, 1.0], 0.0, 1.0),
    SocketDef::new("Center", SocketKind::Vector, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Axis", SocketKind::Vector, [0.0, 0.0, 1.0, 0.0], -1.0, 1.0),
    SocketDef::new("Angle", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Rotation", SocketKind::Vector, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
];
/// Declared output sockets, in declaration order.
pub const OUTPUTS: &[SocketDef] = &[
    SocketDef::new("Vector", SocketKind::Vector, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
];
/// Enum items declared for this node's properties (value = order here;
/// DNA values for the principal enums are named constants in the logic).
pub const ENUM_ITEMS: &[EnumItem] = &[
    // (none declared in this file)
];

// DNA NODE_VECTOR_ROTATE_TYPE_* values.
pub const ROT_AXIS: i32 = 0; pub const ROT_AXIS_X: i32 = 1; pub const ROT_AXIS_Y: i32 = 2;
pub const ROT_AXIS_Z: i32 = 3; pub const ROT_EULER_XYZ: i32 = 4;
fn rotate_axis(v: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let l = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if l == 0.0 { return v; }
    let k = [axis[0] / l, axis[1] / l, axis[2] / l];
    let (s, c) = (angle.sin(), angle.cos());
    let cross = [k[1] * v[2] - k[2] * v[1], k[2] * v[0] - k[0] * v[2], k[0] * v[1] - k[1] * v[0]];
    let d = k[0] * v[0] + k[1] * v[1] + k[2] * v[2];
    [v[0] * c + cross[0] * s + k[0] * d * (1.0 - c),
     v[1] * c + cross[1] * s + k[1] * d * (1.0 - c),
     v[2] * c + cross[2] * s + k[2] * d * (1.0 - c)]
}
/// Rotate `vector` about `center`; `invert` negates the rotation.
pub fn vector_rotate(vector: Vec3, center: Vec3, axis: Vec3, angle: f32,
                     rotation: Vec3, mode: i32, invert: bool) -> Vec3 {
    let sign = if invert { -1.0 } else { 1.0 };
    let v = [vector[0] - center[0], vector[1] - center[1], vector[2] - center[2]];
    let r = match mode {
        ROT_AXIS_X => rotate_axis(v, [1.0, 0.0, 0.0], sign * angle),
        ROT_AXIS_Y => rotate_axis(v, [0.0, 1.0, 0.0], sign * angle),
        ROT_AXIS_Z => rotate_axis(v, [0.0, 0.0, 1.0], sign * angle),
        ROT_EULER_XYZ => {
            let a = rotate_axis(v, [1.0, 0.0, 0.0], sign * rotation[0]);
            let b = rotate_axis(a, [0.0, 1.0, 0.0], sign * rotation[1]);
            rotate_axis(b, [0.0, 0.0, 1.0], sign * rotation[2])
        }
        _ => rotate_axis(v, axis, sign * angle),
    };
    [r[0] + center[0], r[1] + center[1], r[2] + center[2]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn z_quarter_turn() {
        let r = vector_rotate([1.0, 0.0, 0.0], [0.0; 3], [0.0; 3],
                              std::f32::consts::FRAC_PI_2, [0.0; 3], ROT_AXIS_Z, false);
        assert!(r[0].abs() < 1e-6 && (r[1] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/shader/nodes/node_shader_vector_rotate.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
