//! Rust conversion of upstream Blender file `source/blender/nodes/texture/nodes/node_texture_separate_color.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/texture/nodes/node_texture_separate_color.cc";
pub const ORIGINAL_LINES: u32 = 110;
pub const STATUS: &str = "written-partial: legacy exec omitted; colour-space separate implemented";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "TextureNodeSeparateColor";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "TEX_NODE_SEPARATE_COLOR";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Separate Color";
/// Node class constant name.
pub const NODE_CLASS: &str = "NODE_CLASS_OP_COLOR";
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
    SocketDef::new("Color", SocketKind::Color, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
];
/// Declared output sockets, in declaration order.
pub const OUTPUTS: &[SocketDef] = &[
    SocketDef::new("Red", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Green", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Blue", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Alpha", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
];
/// Enum items declared for this node's properties (value = order here;
/// DNA values for the principal enums are named constants in the logic).
pub const ENUM_ITEMS: &[EnumItem] = &[
    // (none declared in this file)
];

pub const MODE_RGB: i32 = 0; pub const MODE_HSV: i32 = 1; pub const MODE_HSL: i32 = 2;
/// Separate a colour into three channels plus alpha, by mode.
pub fn separate_color(mode: i32, color: Color) -> (f32, f32, f32, f32) {
    match mode {
        MODE_HSV => { let (h, s, v) = rgb_to_hsv(color); (h, s, v, color[3]) }
        MODE_HSL => { let (h, s, l) = rgb_to_hsl(color); (h, s, l, color[3]) }
        _ => (color[0], color[1], color[2], color[3]),
    }
}
pub fn rgb_to_hsv(c: Color) -> (f32, f32, f32) {
    let max = c[0].max(c[1]).max(c[2]); let min = c[0].min(c[1]).min(c[2]);
    let d = max - min;
    let h = if d == 0.0 { 0.0 }
        else if max == c[0] { fract((c[1] - c[2]) / d / 6.0) }
        else if max == c[1] { ((c[2] - c[0]) / d + 2.0) / 6.0 }
        else { ((c[0] - c[1]) / d + 4.0) / 6.0 };
    (h, if max == 0.0 { 0.0 } else { d / max }, max)
}
pub fn rgb_to_hsl(c: Color) -> (f32, f32, f32) {
    let (h, _, v) = rgb_to_hsv(c);
    let min = c[0].min(c[1]).min(c[2]);
    let l = (v + min) * 0.5;
    let s = if v == min { 0.0 } else if l < 0.5 { (v - min) / (v + min) }
            else { (v - min) / (2.0 - v - min) };
    (h, s, l)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn rgb_split() { assert_eq!(separate_color(MODE_RGB, [0.1, 0.2, 0.3, 0.4]), (0.1, 0.2, 0.3, 0.4)); }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/texture/nodes/node_texture_separate_color.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
