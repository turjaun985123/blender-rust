//! Rust conversion of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_vector_transform.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_vector_transform.cc";
pub const ORIGINAL_LINES: u32 = 262;
pub const STATUS: &str = "written-partial: renderer space matrices are stand-in inputs; transform math only";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "ShaderNodeVectorTransform";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "SH_NODE_VECT_TRANSFORM";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Vector Transform";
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
    SocketDef::new("Vector", SocketKind::Vector, [0.5, 0.5, 0.5, 0.0], -10000.0, 10000.0),
    SocketDef::new("LightIndex", SocketKind::Int, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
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

pub const TYPE_VECTOR: i32 = 0; pub const TYPE_POINT: i32 = 1; pub const TYPE_NORMAL: i32 = 2;
pub const SPACE_WORLD: i32 = 0; pub const SPACE_OBJECT: i32 = 1;
pub const SPACE_CAMERA: i32 = 2; pub const SPACE_LIGHT: i32 = 3;
/// Row-major 4x4 stand-in for renderer space matrices.
pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY: Mat4 = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
                            [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
/// Points take translation, vectors do not, normals use the upper 3x3
/// and are re-normalised (full inverse-transpose needs the matrix inverse).
pub fn vector_transform(vector: Vec3, matrix: &Mat4, transform_type: i32) -> Vec3 {
    let w = if transform_type == TYPE_POINT { 1.0 } else { 0.0 };
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        out[i] = matrix[i][0] * vector[0] + matrix[i][1] * vector[1]
               + matrix[i][2] * vector[2] + matrix[i][3] * w;
    }
    if transform_type == TYPE_NORMAL {
        let l = (out[0] * out[0] + out[1] * out[1] + out[2] * out[2]).sqrt();
        if l > 0.0 { out = [out[0] / l, out[1] / l, out[2] / l]; }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn identity_point() { assert_eq!(vector_transform([1.0, 2.0, 3.0], &IDENTITY, TYPE_POINT), [1.0, 2.0, 3.0]); }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/shader/nodes/node_shader_vector_transform.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
