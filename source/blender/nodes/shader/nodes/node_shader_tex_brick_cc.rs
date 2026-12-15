//! Rust conversion of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_tex_brick.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_tex_brick.cc";
pub const ORIGINAL_LINES: u32 = 350;
pub const STATUS: &str = "written-partial: GPU/Cycles shader emission and multi-function field evaluation omitted; CPU brick pattern only";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "ShaderNodeTexBrick";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "SH_NODE_TEX_BRICK";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Brick Texture";
/// Node class constant name.
pub const NODE_CLASS: &str = "NODE_CLASS_TEXTURE";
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
    SocketDef::new("Color1", SocketKind::Color, [0.8, 0.8, 0.8, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Color2", SocketKind::Color, [0.2, 0.2, 0.2, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Mortar", SocketKind::Color, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Scale", SocketKind::Float, [5.0, 0.0, 0.0, 1.0], -1000.0, 1000.0),
    SocketDef::new("Mortar Size", SocketKind::Float, [0.02, 0.0, 0.0, 1.0], 0.0, 0.125),
    SocketDef::new("Mortar Smooth", SocketKind::Float, [0.1, 0.0, 0.0, 1.0], 0.0, 1.0),
    SocketDef::new("Bias", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -1.0, 1.0),
    SocketDef::new("Brick Width", SocketKind::Float, [0.5, 0.0, 0.0, 1.0], 0.01, 100.0),
    SocketDef::new("Row Height", SocketKind::Float, [0.25, 0.0, 0.0, 1.0], 0.01, 100.0),
];
/// Declared output sockets, in declaration order.
pub const OUTPUTS: &[SocketDef] = &[
    SocketDef::new("Color", SocketKind::Color, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Factor", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
];
/// Enum items declared for this node's properties (value = order here;
/// DNA values for the principal enums are named constants in the logic).
pub const ENUM_ITEMS: &[EnumItem] = &[
    // (none declared in this file)
];

/// Brick texture storage (DNA NodeTexBrick): row offset / squash pattern.
#[derive(Clone, Copy, Debug)]
pub struct BrickStorage { pub offset: f32, pub offset_freq: i32, pub squash: f32, pub squash_freq: i32 }
impl Default for BrickStorage {
    fn default() -> Self { Self { offset: 0.5, offset_freq: 1, squash: 1.0, squash_freq: 1 } }
}
#[derive(Clone, Copy, Debug)]
pub struct BrickInputs {
    pub vector: Vec3, pub color1: Color, pub color2: Color, pub mortar: Color,
    pub scale: f32, pub mortar_size: f32, pub mortar_smooth: f32, pub bias: f32,
    pub brick_width: f32, pub row_height: f32,
}
/// Returns (colour, mortar factor). Rows alternate horizontal offset and
/// optional squash; each brick blends Color1/Color2 by a per-brick hash
/// shifted by Bias; mortar blends in near brick edges.
pub fn brick_texture(inp: &BrickInputs, st: &BrickStorage) -> (Color, f32) {
    let p = [inp.vector[0] * inp.scale, inp.vector[1] * inp.scale];
    let row_h = if inp.row_height.abs() < 1e-6 { 0.25 } else { inp.row_height };
    let row = (p[1] / row_h).floor();
    let row_i = row as i32;
    let squashed = st.squash_freq > 0 && row_i.rem_euclid(st.squash_freq.max(1)) == 0;
    let width = (if inp.brick_width.abs() < 1e-6 { 0.5 } else { inp.brick_width })
        * if squashed { st.squash } else { 1.0 };
    let offset = if st.offset_freq > 0 && row_i.rem_euclid(st.offset_freq.max(1)) == 0 { st.offset } else { 0.0 };
    let x = p[0] / width + offset;
    let col = x.floor();
    let fx = fract(x); let fy = fract(p[1] / row_h);
    let mx = inp.mortar_size / width.max(1e-6);
    let my = inp.mortar_size / row_h.max(1e-6);
    let edge = fx.min(1.0 - fx) / mx.max(1e-6);
    let edge = edge.min(fy.min(1.0 - fy) / my.max(1e-6));
    let mortar_fac = 1.0 - smoothstep(0.0, 1.0 + inp.mortar_smooth, edge);
    let pick = clamp01(hash_cell(col as i32, row_i, 0, 7) + inp.bias);
    let brick = mix_color(inp.color1, inp.color2, pick);
    (mix_color(brick, inp.mortar, mortar_fac), mortar_fac)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn mortar_at_edge() {
        let inp = BrickInputs { vector: [0.0, 0.0, 0.0], color1: [1.0; 4], color2: [0.0, 0.0, 0.0, 1.0],
            mortar: [0.5, 0.5, 0.5, 1.0], scale: 1.0, mortar_size: 0.02, mortar_smooth: 0.1,
            bias: 0.0, brick_width: 0.5, row_height: 0.25 };
        let (_, f) = brick_texture(&inp, &BrickStorage::default());
        assert!(f > 0.5);
    }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/shader/nodes/node_shader_tex_brick.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
