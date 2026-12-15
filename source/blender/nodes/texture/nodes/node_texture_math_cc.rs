//! Rust conversion of upstream Blender file `source/blender/nodes/texture/nodes/node_texture_math.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/texture/nodes/node_texture_math.cc";
pub const ORIGINAL_LINES: u32 = 403;
pub const STATUS: &str = "written-partial: legacy exec omitted; all scalar operations implemented";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "TextureNodeMath";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "TEX_NODE_MATH";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Math";
/// Node class constant name.
pub const NODE_CLASS: &str = "NODE_CLASS_CONVERTER";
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
    SocketDef::new("Value", SocketKind::Float, [0.5, 0.5, 0.5, 1.0], -100.0, 100.0),
    SocketDef::new("Value", SocketKind::Float, [0.5, 0.5, 0.5, 1.0], -100.0, 100.0),
    SocketDef::new("Value", SocketKind::Float, [0.0, 0.5, 0.5, 1.0], -100.0, 100.0),
];
/// Declared output sockets, in declaration order.
pub const OUTPUTS: &[SocketDef] = &[
    SocketDef::new("Value", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
];
/// Enum items declared for this node's properties (value = order here;
/// DNA values for the principal enums are named constants in the logic).
pub const ENUM_ITEMS: &[EnumItem] = &[
    // (none declared in this file)
];

// DNA NODE_MATH_* operation values (shared with shader Math node).
pub const M_ADD: i32 = 0; pub const M_SUBTRACT: i32 = 1; pub const M_MULTIPLY: i32 = 2;
pub const M_DIVIDE: i32 = 3; pub const M_SINE: i32 = 4; pub const M_COSINE: i32 = 5;
pub const M_TANGENT: i32 = 6; pub const M_ARCSINE: i32 = 7; pub const M_ARCCOSINE: i32 = 8;
pub const M_ARCTANGENT: i32 = 9; pub const M_POWER: i32 = 10; pub const M_LOGARITHM: i32 = 11;
pub const M_MINIMUM: i32 = 12; pub const M_MAXIMUM: i32 = 13; pub const M_ROUND: i32 = 14;
pub const M_LESS_THAN: i32 = 15; pub const M_GREATER_THAN: i32 = 16; pub const M_MODULO: i32 = 17;
pub const M_ABSOLUTE: i32 = 18; pub const M_ARCTAN2: i32 = 19; pub const M_FLOOR: i32 = 20;
pub const M_CEIL: i32 = 21; pub const M_FRACTION: i32 = 22; pub const M_SQRT: i32 = 23;
pub const M_INV_SQRT: i32 = 24; pub const M_SIGN: i32 = 25; pub const M_EXPONENT: i32 = 26;
pub const M_RADIANS: i32 = 27; pub const M_DEGREES: i32 = 28; pub const M_SINH: i32 = 29;
pub const M_COSH: i32 = 30; pub const M_TANH: i32 = 31; pub const M_TRUNC: i32 = 32;
pub const M_SNAP: i32 = 33; pub const M_WRAP: i32 = 34; pub const M_COMPARE: i32 = 35;
pub const M_MULTIPLY_ADD: i32 = 36; pub const M_PINGPONG: i32 = 37;
pub const M_SMOOTH_MIN: i32 = 38; pub const M_SMOOTH_MAX: i32 = 39;
pub const M_FLOORED_MODULO: i32 = 40;
fn safe_div(a: f32, b: f32) -> f32 { if b == 0.0 { 0.0 } else { a / b } }
/// Evaluate a Math operation on up to three inputs; optional clamp to [0,1].
pub fn math_op(op: i32, a: f32, b: f32, c: f32, clamp_result: bool) -> f32 {
    let v = match op {
        M_ADD => a + b, M_SUBTRACT => a - b, M_MULTIPLY => a * b,
        M_DIVIDE => safe_div(a, b), M_SINE => a.sin(), M_COSINE => a.cos(),
        M_TANGENT => a.tan(), M_ARCSINE => a.clamp(-1.0, 1.0).asin(),
        M_ARCCOSINE => a.clamp(-1.0, 1.0).acos(), M_ARCTANGENT => a.atan(),
        M_POWER => a.powf(b), M_LOGARITHM => if a > 0.0 && b > 0.0 { a.ln() / b.ln() } else { 0.0 },
        M_MINIMUM => a.min(b), M_MAXIMUM => a.max(b), M_ROUND => a.round(),
        M_LESS_THAN => if a < b { 1.0 } else { 0.0 },
        M_GREATER_THAN => if a > b { 1.0 } else { 0.0 },
        M_MODULO => if b == 0.0 { 0.0 } else { a - (a / b).trunc() * b },
        M_ABSOLUTE => a.abs(), M_ARCTAN2 => a.atan2(b), M_FLOOR => a.floor(),
        M_CEIL => a.ceil(), M_FRACTION => fract(a),
        M_SQRT => if a > 0.0 { a.sqrt() } else { 0.0 },
        M_INV_SQRT => if a > 0.0 { 1.0 / a.sqrt() } else { 0.0 },
        M_SIGN => a.signum(), M_EXPONENT => a.exp(),
        M_RADIANS => a.to_radians(), M_DEGREES => a.to_degrees(),
        M_SINH => a.sinh(), M_COSH => a.cosh(), M_TANH => a.tanh(), M_TRUNC => a.trunc(),
        M_SNAP => if b == 0.0 { 0.0 } else { (a / b).floor() * b },
        M_WRAP => { let range = b - c; if range == 0.0 { c } else { c + (a - c).rem_euclid(range) } }
        M_COMPARE => if (a - b).abs() <= c.max(0.0) { 1.0 } else { 0.0 },
        M_MULTIPLY_ADD => a * b + c,
        M_PINGPONG => { if b == 0.0 { 0.0 } else { let t = (a / b).rem_euclid(2.0);
            if t > 1.0 { (2.0 - t) * b } else { t * b } } }
        M_SMOOTH_MIN => smooth_min(a, b, c), M_SMOOTH_MAX => -smooth_min(-a, -b, c),
        M_FLOORED_MODULO => if b == 0.0 { 0.0 } else { a - (a / b).floor() * b },
        _ => a,
    };
    if clamp_result { clamp01(v) } else { v }
}
fn smooth_min(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 { return a.min(b); }
    let h = clamp01(0.5 + 0.5 * (b - a) / k);
    lerp(b, a, h) - k * h * (1.0 - h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn ops() {
        assert_eq!(math_op(M_ADD, 1.0, 2.0, 0.0, false), 3.0);
        assert_eq!(math_op(M_DIVIDE, 1.0, 0.0, 0.0, false), 0.0);
        assert_eq!(math_op(M_FLOORED_MODULO, -1.0, 3.0, 0.0, false), 2.0);
    }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/texture/nodes/node_texture_math.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
