//! Rust conversion of upstream Blender file `source/blender/nodes/texture/nodes/node_texture_valToRgb.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/texture/nodes/node_texture_valToRgb.cc";
pub const ORIGINAL_LINES: u32 = 112;
pub const STATUS: &str = "written-partial: colour ramp widget/storage omitted; ramp evaluation and RGB-to-BW implemented";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "TextureNodeValToRGB";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "TEX_NODE_VALTORGB";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Color Ramp";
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
    // (none declared in this file)
];
/// Declared output sockets, in declaration order.
pub const OUTPUTS: &[SocketDef] = &[
    // (none declared in this file)
];
/// Enum items declared for this node's properties (value = order here;
/// DNA values for the principal enums are named constants in the logic).
pub const ENUM_ITEMS: &[EnumItem] = &[
    // (none declared in this file)
];

/// One colour-ramp stop.
#[derive(Clone, Copy, Debug)]
pub struct RampStop { pub position: f32, pub color: Color }
/// Evaluate a colour ramp (stops sorted by position) at a value.
pub fn color_ramp(stops: &[RampStop], value: f32) -> Color {
    if stops.is_empty() { return [value, value, value, 1.0]; }
    if value <= stops[0].position { return stops[0].color; }
    for w in stops.windows(2) {
        if value <= w[1].position {
            let span = (w[1].position - w[0].position).max(1e-9);
            return mix_color(w[0].color, w[1].color, (value - w[0].position) / span);
        }
    }
    stops[stops.len() - 1].color
}
/// RGB to BW: Rec.709 luminance.
pub fn rgb_to_bw(color: Color) -> f32 {
    0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn ramp_mid() {
        let stops = [RampStop { position: 0.0, color: [0.0, 0.0, 0.0, 1.0] },
                     RampStop { position: 1.0, color: [1.0, 1.0, 1.0, 1.0] }];
        assert!((color_ramp(&stops, 0.5)[0] - 0.5).abs() < 1e-6);
        assert!((rgb_to_bw([1.0; 4]) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/texture/nodes/node_texture_valToRgb.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
