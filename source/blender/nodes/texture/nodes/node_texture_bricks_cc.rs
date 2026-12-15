//! Rust conversion of upstream Blender file `source/blender/nodes/texture/nodes/node_texture_bricks.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/texture/nodes/node_texture_bricks.cc";
pub const ORIGINAL_LINES: u32 = 125;
pub const STATUS: &str = "written-partial: legacy exec/thread stack omitted; brick pattern logic only";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "TextureNodeBricks";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "TEX_NODE_BRICKS";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Bricks";
/// Node class constant name.
pub const NODE_CLASS: &str = "NODE_CLASS_PATTERN";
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
    SocketDef::new("Bricks 1", SocketKind::Color, [0.596, 0.282, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Bricks 2", SocketKind::Color, [0.632, 0.504, 0.05, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Mortar", SocketKind::Color, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Thickness", SocketKind::Float, [0.02, 0.0, 0.0, 0.0], 0.0, 1.0),
    SocketDef::new("Bias", SocketKind::Float, [0.0, 0.0, 0.0, 0.0], -1.0, 1.0),
    SocketDef::new("Brick Width", SocketKind::Float, [0.5, 0.0, 0.0, 0.0], 0.001, 99.0),
    SocketDef::new("Row Height", SocketKind::Float, [0.25, 0.0, 0.0, 0.0], 0.001, 99.0),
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

/// Legacy bricks: rows of bricks with mortar gaps; custom1..4 hold
/// offset frequency, squash frequency and related pattern settings.
#[derive(Clone, Copy, Debug)]
pub struct BricksSettings { pub offset: f32, pub offset_freq: i32, pub squash: f32, pub squash_freq: i32 }
impl Default for BricksSettings {
    fn default() -> Self { Self { offset: 0.5, offset_freq: 1, squash: 1.0, squash_freq: 1 } }
}
pub fn bricks_factor(co: Vec3, width: f32, height: f32, mortar: f32, st: &BricksSettings) -> f32 {
    let row = (co[1] / height.max(1e-6)).floor() as i32;
    let squashed = st.squash_freq > 0 && row.rem_euclid(st.squash_freq.max(1)) == 0;
    let w = width.max(1e-6) * if squashed { st.squash } else { 1.0 };
    let offset = if st.offset_freq > 0 && row.rem_euclid(st.offset_freq.max(1)) == 0 { st.offset } else { 0.0 };
    let fx = fract(co[0] / w + offset);
    let fy = fract(co[1] / height.max(1e-6));
    let edge = fx.min(1.0 - fx).min(fy.min(1.0 - fy));
    if edge < mortar { 0.0 } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn mortar_gap() { assert_eq!(bricks_factor([0.0, 0.0, 0.0], 1.0, 1.0, 0.1, &BricksSettings::default()), 0.0); }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/texture/nodes/node_texture_bricks.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
