//! Rust conversion of upstream Blender file `source/blender/nodes/texture/nodes/node_texture_combine_color.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/texture/nodes/node_texture_combine_color.cc";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written-partial: legacy exec omitted; colour-space combine implemented";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "TextureNodeCombineColor";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "TEX_NODE_COMBINE_COLOR";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Combine Color";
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
    SocketDef::new("Red", SocketKind::Float, [0.0, 0.0, 0.0, 0.0], 0.0, 1.0),
    SocketDef::new("Green", SocketKind::Float, [0.0, 0.0, 0.0, 0.0], 0.0, 1.0),
    SocketDef::new("Blue", SocketKind::Float, [0.0, 0.0, 0.0, 0.0], 0.0, 1.0),
    SocketDef::new("Alpha", SocketKind::Float, [1.0, 0.0, 0.0, 0.0], 0.0, 1.0),
];
/// Declared output sockets, in declaration order.
pub const OUTPUTS: &[SocketDef] = &[
    SocketDef::new("Color", SocketKind::Color, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
];
/// Enum items declared for this node's properties (value = order here;
/// DNA values for the principal enums are named constants in the logic).
pub const ENUM_ITEMS: &[EnumItem] = &[
    // (none declared in this file)
];

pub const MODE_RGB: i32 = 0; pub const MODE_HSV: i32 = 1; pub const MODE_HSL: i32 = 2;
/// Combine three channels in RGB, HSV or HSL mode into RGBA.
pub fn combine_color(mode: i32, a: f32, b: f32, c: f32, alpha: f32) -> Color {
    let rgb = match mode {
        MODE_HSV => hsv_to_rgb(a, b, c),
        MODE_HSL => hsl_to_rgb(a, b, c),
        _ => [a, b, c],
    };
    [rgb[0], rgb[1], rgb[2], alpha]
}
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Vec3 {
    let h = fract(h) * 6.0;
    let i = h.floor() as i32; let f = h - i as f32;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    match i.rem_euclid(6) { 0 => [v, t, p], 1 => [q, v, p], 2 => [p, v, t],
                            3 => [p, q, v], 4 => [t, p, v], _ => [v, p, q] }
}
pub fn hsl_to_rgb(h: f32, s: f32, l: f32) -> Vec3 {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((fract(h) * 6.0) % 2.0 - 1.0).abs());
    let m = l - c * 0.5;
    let base = match (fract(h) * 6.0).floor() as i32 {
        0 => [c, x, 0.0], 1 => [x, c, 0.0], 2 => [0.0, c, x],
        3 => [0.0, x, c], 4 => [x, 0.0, c], _ => [c, 0.0, x],
    };
    [base[0] + m, base[1] + m, base[2] + m]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn hsv_red() { assert_eq!(combine_color(MODE_HSV, 0.0, 1.0, 1.0, 1.0), [1.0, 0.0, 0.0, 1.0]); }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/texture/nodes/node_texture_combine_color.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
