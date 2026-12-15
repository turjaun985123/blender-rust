//! Rust conversion of upstream Blender file `source/blender/nodes/texture/nodes/node_texture_hueSatVal.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/texture/nodes/node_texture_hueSatVal.cc";
pub const ORIGINAL_LINES: u32 = 109;
pub const STATUS: &str = "written-partial: legacy exec omitted; HSV adjust implemented";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "TextureNodeHueSaturation";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "TEX_NODE_HUE_SAT";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Hue/Saturation/Value";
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
    SocketDef::new("Hue", SocketKind::Float, [0.0, 0.0, 0.0, 0.0], -0.5, 0.5),
    SocketDef::new("Saturation", SocketKind::Float, [1.0, 0.0, 0.0, 0.0], 0.0, 2.0),
    SocketDef::new("Value", SocketKind::Float, [1.0, 0.0, 0.0, 0.0], 0.0, 2.0),
    SocketDef::new("Factor", SocketKind::Float, [1.0, 0.0, 0.0, 0.0], 0.0, 1.0),
    SocketDef::new("Color", SocketKind::Color, [0.8, 0.8, 0.8, 1.0], -3.4028235e+38, 3.4028235e+38),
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

/// Hue/Saturation/Value adjust: hue is offset by (hue-0.5), saturation and
/// value are multiplied, result clamped.
pub fn hue_sat_val(color: Color, hue: f32, saturation: f32, value: f32, factor: f32) -> Color {
    let (h, s, v) = rgb_to_hsv(color);
    let adjusted = hsv_to_rgb(fract(h + hue - 0.5), clamp01(s * saturation), clamp01(v * value));
    mix_color(color, [adjusted[0], adjusted[1], adjusted[2], color[3]], clamp01(factor))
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
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Vec3 {
    let h = fract(h) * 6.0; let i = h.floor() as i32; let f = h - i as f32;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    match i.rem_euclid(6) { 0 => [v, t, p], 1 => [q, v, p], 2 => [p, v, t],
                            3 => [p, q, v], 4 => [t, p, v], _ => [v, p, q] }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn neutral_is_identity() {
        let c = hue_sat_val([1.0, 0.0, 0.0, 1.0], 0.5, 1.0, 1.0, 1.0);
        assert!((c[0] - 1.0).abs() < 1e-6 && c[1].abs() < 1e-6);
    }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/texture/nodes/node_texture_hueSatVal.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
