//! Rust conversion of upstream Blender file `source/blender/nodes/texture/nodes/node_texture_mixRgb.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/texture/nodes/node_texture_mixRgb.cc";
pub const ORIGINAL_LINES: u32 = 74;
pub const STATUS: &str = "written-partial: legacy exec omitted; blend modes implemented for common set";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "TextureNodeMixRGB";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "TEX_NODE_MIX_RGB";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Mix";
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
    SocketDef::new("Factor", SocketKind::Float, [0.5, 0.0, 0.0, 0.0], 0.0, 1.0),
    SocketDef::new("Color1", SocketKind::Color, [0.5, 0.5, 0.5, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Color2", SocketKind::Color, [0.5, 0.5, 0.5, 1.0], -3.4028235e+38, 3.4028235e+38),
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

// Blend modes (DNA MA_RAMP_BLEND family subset used by MixRGB).
pub const BLEND_MIX: i32 = 0; pub const BLEND_ADD: i32 = 1; pub const BLEND_MULTIPLY: i32 = 2;
pub const BLEND_SUBTRACT: i32 = 3; pub const BLEND_SCREEN: i32 = 4; pub const BLEND_OVERLAY: i32 = 5;
pub const BLEND_DIFFERENCE: i32 = 6; pub const BLEND_DARKEN: i32 = 7; pub const BLEND_LIGHTEN: i32 = 8;
pub const BLEND_SOFT_LIGHT: i32 = 9; pub const BLEND_LINEAR_LIGHT: i32 = 10;
fn blend_channel(mode: i32, a: f32, b: f32) -> f32 {
    match mode {
        BLEND_ADD => a + b, BLEND_MULTIPLY => a * b, BLEND_SUBTRACT => a - b,
        BLEND_SCREEN => 1.0 - (1.0 - a) * (1.0 - b),
        BLEND_OVERLAY => if a < 0.5 { 2.0 * a * b } else { 1.0 - 2.0 * (1.0 - a) * (1.0 - b) },
        BLEND_DIFFERENCE => (a - b).abs(), BLEND_DARKEN => a.min(b), BLEND_LIGHTEN => a.max(b),
        BLEND_SOFT_LIGHT => (1.0 - 2.0 * b) * a * a + 2.0 * b * a,
        BLEND_LINEAR_LIGHT => a + 2.0 * b - 1.0,
        _ => b,
    }
}
/// Mix two colours with a blend mode, factor, and optional clamping.
pub fn mix_rgb(mode: i32, factor: f32, a: Color, b: Color, clamp_result: bool) -> Color {
    let f = clamp01(factor);
    let mut out = [0.0f32; 4];
    for i in 0..3 {
        out[i] = lerp(a[i], blend_channel(mode, a[i], b[i]), f);
        if clamp_result { out[i] = clamp01(out[i]); }
    }
    out[3] = lerp(a[3], b[3], f);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn multiply() {
        assert_eq!(mix_rgb(BLEND_MULTIPLY, 1.0, [0.5; 4], [0.5; 4], false)[0], 0.25);
    }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/texture/nodes/node_texture_mixRgb.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
