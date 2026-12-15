//! Rust conversion of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_vector_math.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_vector_math.cc";
pub const ORIGINAL_LINES: u32 = 600;
pub const STATUS: &str = "written-partial: GPU/Cycles emission omitted; all CPU operations implemented";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "ShaderNodeVectorMath";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "SH_NODE_VECTOR_MATH";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Vector Math";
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
    SocketDef::new("Vector", SocketKind::Vector, [0.0, 0.0, 0.0, 1.0], -10000.0, 10000.0),
    SocketDef::new("Vector", SocketKind::Vector, [0.0, 0.0, 0.0, 1.0], -10000.0, 10000.0),
    SocketDef::new("Vector", SocketKind::Vector, [0.0, 0.0, 0.0, 1.0], -10000.0, 10000.0),
    SocketDef::new("Scale", SocketKind::Float, [1.0, 0.0, 0.0, 1.0], -10000.0, 10000.0),
];
/// Declared output sockets, in declaration order.
pub const OUTPUTS: &[SocketDef] = &[
    SocketDef::new("Vector", SocketKind::Vector, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Value", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
];
/// Enum items declared for this node's properties (value = order here;
/// DNA values for the principal enums are named constants in the logic).
pub const ENUM_ITEMS: &[EnumItem] = &[
    // (none declared in this file)
];

// DNA NODE_VECTOR_MATH_* operation values.
pub const OP_ADD: i32 = 0; pub const OP_SUBTRACT: i32 = 1; pub const OP_MULTIPLY: i32 = 2;
pub const OP_DIVIDE: i32 = 3; pub const OP_CROSS: i32 = 4; pub const OP_PROJECT: i32 = 5;
pub const OP_REFLECT: i32 = 6; pub const OP_DOT: i32 = 7; pub const OP_DISTANCE: i32 = 8;
pub const OP_LENGTH: i32 = 9; pub const OP_SCALE: i32 = 10; pub const OP_NORMALIZE: i32 = 11;
pub const OP_SNAP: i32 = 12; pub const OP_FLOOR: i32 = 13; pub const OP_CEIL: i32 = 14;
pub const OP_MODULO: i32 = 15; pub const OP_FRACTION: i32 = 16; pub const OP_ABSOLUTE: i32 = 17;
pub const OP_MINIMUM: i32 = 18; pub const OP_MAXIMUM: i32 = 19; pub const OP_WRAP: i32 = 20;
pub const OP_SINE: i32 = 21; pub const OP_COSINE: i32 = 22; pub const OP_TANGENT: i32 = 23;
pub const OP_REFRACT: i32 = 24; pub const OP_FACEFORWARD: i32 = 25;
pub const OP_MULTIPLY_ADD: i32 = 26; pub const OP_POWER: i32 = 27; pub const OP_SIGN: i32 = 28;
pub const OP_ROUND: i32 = 29;
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn safe_div(a: f32, b: f32) -> f32 { if b == 0.0 { 0.0 } else { a / b } }
/// Evaluate a Vector Math operation; returns (vector output, value output).
pub fn vector_math(op: i32, a: Vec3, b: Vec3, c: Vec3, scale: f32) -> (Vec3, f32) {
    let comp = |f: &dyn Fn(f32, f32) -> f32| [f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2])];
    let v = match op {
        OP_ADD => comp(&|x, y| x + y),
        OP_SUBTRACT => comp(&|x, y| x - y),
        OP_MULTIPLY => comp(&|x, y| x * y),
        OP_DIVIDE => comp(&|x, y| safe_div(x, y)),
        OP_CROSS => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]],
        OP_PROJECT => { let d = dot(b, b); if d == 0.0 { [0.0; 3] }
            else { let s = dot(a, b) / d; [b[0] * s, b[1] * s, b[2] * s] } }
        OP_REFLECT => { let d = 2.0 * dot(a, b); [a[0] - d * b[0], a[1] - d * b[1], a[2] - d * b[2]] }
        OP_SCALE => [a[0] * scale, a[1] * scale, a[2] * scale],
        OP_NORMALIZE => { let l = dot(a, a).sqrt();
            if l == 0.0 { [0.0; 3] } else { [a[0] / l, a[1] / l, a[2] / l] } }
        OP_SNAP => comp(&|x, y| if y == 0.0 { 0.0 } else { (x / y).floor() * y }),
        OP_FLOOR => [a[0].floor(), a[1].floor(), a[2].floor()],
        OP_CEIL => [a[0].ceil(), a[1].ceil(), a[2].ceil()],
        OP_MODULO => comp(&|x, y| if y == 0.0 { 0.0 } else { x - (x / y).trunc() * y }),
        OP_FRACTION => [fract(a[0]), fract(a[1]), fract(a[2])],
        OP_ABSOLUTE => [a[0].abs(), a[1].abs(), a[2].abs()],
        OP_MINIMUM => comp(&|x, y| x.min(y)),
        OP_MAXIMUM => comp(&|x, y| x.max(y)),
        OP_WRAP => [wrap(a[0], b[0], c[0]), wrap(a[1], b[1], c[1]), wrap(a[2], b[2], c[2])],
        OP_SINE => [a[0].sin(), a[1].sin(), a[2].sin()],
        OP_COSINE => [a[0].cos(), a[1].cos(), a[2].cos()],
        OP_TANGENT => [a[0].tan(), a[1].tan(), a[2].tan()],
        OP_REFRACT => refract(a, b, scale),
        OP_FACEFORWARD => if dot(b, c) < 0.0 { a } else { [-a[0], -a[1], -a[2]] },
        OP_MULTIPLY_ADD => [a[0] * b[0] + c[0], a[1] * b[1] + c[1], a[2] * b[2] + c[2]],
        OP_POWER => comp(&|x, y| x.powf(y)),
        OP_SIGN => [a[0].signum(), a[1].signum(), a[2].signum()],
        OP_ROUND => [a[0].round(), a[1].round(), a[2].round()],
        _ => a,
    };
    let value = match op {
        OP_DOT => dot(a, b),
        OP_DISTANCE => dot([a[0] - b[0], a[1] - b[1], a[2] - b[2]],
                           [a[0] - b[0], a[1] - b[1], a[2] - b[2]]).sqrt(),
        OP_LENGTH => dot(a, a).sqrt(),
        _ => 0.0,
    };
    (v, value)
}
fn wrap(x: f32, max: f32, min: f32) -> f32 {
    let range = max - min;
    if range == 0.0 { min } else { min + (x - min).rem_euclid(range) }
}
fn refract(incident: Vec3, normal: Vec3, ior: f32) -> Vec3 {
    let cosi = dot(incident, normal).clamp(-1.0, 1.0);
    let eta = if cosi < 0.0 { 1.0 / ior.max(1e-6) } else { ior };
    let k = 1.0 - eta * eta * (1.0 - cosi * cosi);
    if k < 0.0 { return [0.0; 3]; }
    let s = eta * cosi.abs() - k.sqrt();
    let n = if cosi < 0.0 { normal } else { [-normal[0], -normal[1], -normal[2]] };
    [eta * incident[0] + s * n[0], eta * incident[1] + s * n[1], eta * incident[2] + s * n[2]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn cross_and_dot() {
        assert_eq!(vector_math(OP_CROSS, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0; 3], 1.0).0, [0.0, 0.0, 1.0]);
        assert_eq!(vector_math(OP_DOT, [1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [0.0; 3], 1.0).1, 32.0);
    }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/shader/nodes/node_shader_vector_math.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
