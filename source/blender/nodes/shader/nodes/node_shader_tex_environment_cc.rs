//! Rust conversion of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_tex_environment.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_tex_environment.cc";
pub const ORIGINAL_LINES: u32 = 227;
pub const STATUS: &str = "written-partial: image datablock sampling, colour management and GPU/Cycles emission omitted; projection mapping only";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "ShaderNodeTexEnvironment";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "SH_NODE_TEX_ENVIRONMENT";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Environment Texture";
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
    SocketDef::new("Vector", SocketKind::Vector, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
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

/// DNA projection values for environment textures.
pub const PROJ_EQUIRECTANGULAR: i32 = 0;
pub const PROJ_MIRROR_BALL: i32 = 1;
/// Map a direction to equirectangular UV (u wraps around Y, v from pole).
pub fn equirect_uv(dir: Vec3) -> [f32; 2] {
    let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt().max(1e-9);
    let d = [dir[0] / len, dir[1] / len, dir[2] / len];
    [0.5 + d[0].atan2(d[1]) / (2.0 * std::f32::consts::PI),
     0.5 - d[2].clamp(-1.0, 1.0).asin() / std::f32::consts::PI]
}
/// Mirror-ball UV: reflect view direction, project onto disc.
pub fn mirror_ball_uv(dir: Vec3) -> [f32; 2] {
    let m = 2.0 * (dir[0] * dir[0] + dir[1] * dir[1] + (dir[2] + 1.0) * (dir[2] + 1.0)).sqrt().max(1e-9);
    [dir[0] / m + 0.5, dir[1] / m + 0.5]
}
pub fn environment_uv(dir: Vec3, projection: i32) -> [f32; 2] {
    if projection == PROJ_MIRROR_BALL { mirror_ball_uv(dir) } else { equirect_uv(dir) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn equirect_pole() { assert!((equirect_uv([0.0, 0.0, 1.0])[1]).abs() < 1e-6); }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/shader/nodes/node_shader_tex_environment.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
