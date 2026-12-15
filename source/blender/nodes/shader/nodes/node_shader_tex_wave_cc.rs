//! Rust conversion of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_tex_wave.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_tex_wave.cc";
pub const ORIGINAL_LINES: u32 = 387;
pub const STATUS: &str = "written-partial: GPU/Cycles emission and exact distortion noise omitted; CPU wave bands/rings only";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "ShaderNodeTexWave";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "SH_NODE_TEX_WAVE";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Wave Texture";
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
    SocketDef::new("Scale", SocketKind::Float, [5.0, 0.0, 0.0, 1.0], -1000.0, 1000.0),
    SocketDef::new("Distortion", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -1000.0, 1000.0),
    SocketDef::new("Detail", SocketKind::Float, [2.0, 0.0, 0.0, 1.0], 0.0, 15.0),
    SocketDef::new("Detail Scale", SocketKind::Float, [1.0, 0.0, 0.0, 1.0], -1000.0, 1000.0),
    SocketDef::new("Detail Roughness", SocketKind::Float, [0.5, 0.0, 0.0, 1.0], 0.0, 1.0),
    SocketDef::new("Phase Offset", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -1000.0, 1000.0),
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

pub const WAVE_BANDS: i32 = 0; pub const WAVE_RINGS: i32 = 1;
pub const PROFILE_SIN: i32 = 0; pub const PROFILE_SAW: i32 = 1; pub const PROFILE_TRI: i32 = 2;
fn profile(x: f32, kind: i32) -> f32 {
    match kind {
        PROFILE_SAW => fract(x),
        PROFILE_TRI => 1.0 - (2.0 * fract(x) - 1.0).abs(),
        _ => 0.5 + 0.5 * (x * 2.0 * std::f32::consts::PI).sin(),
    }
}
#[derive(Clone, Copy, Debug)]
pub struct WaveInputs { pub vector: Vec3, pub scale: f32, pub distortion: f32,
    pub detail: f32, pub detail_scale: f32, pub detail_roughness: f32, pub phase_offset: f32 }
/// Bands along an axis (0=X,1=Y,2=Z,3=diagonal) or rings about an axis
/// (3=spherical); distortion adds hashed-lattice wobble by detail octaves.
pub fn wave_texture(inp: &WaveInputs, wave_type: i32, direction: i32, profile_kind: i32) -> (Color, f32) {
    let p = [inp.vector[0] * inp.scale, inp.vector[1] * inp.scale, inp.vector[2] * inp.scale];
    let mut coord = if wave_type == WAVE_RINGS {
        match direction {
            0 => (p[1] * p[1] + p[2] * p[2]).sqrt(),
            1 => (p[0] * p[0] + p[2] * p[2]).sqrt(),
            3 => (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt(),
            _ => (p[0] * p[0] + p[1] * p[1]).sqrt(),
        }
    } else {
        match direction { 0 => p[0], 1 => p[1], 3 => (p[0] + p[1] + p[2]) / 3.0, _ => p[2] }
    };
    if inp.distortion != 0.0 {
        let octaves = inp.detail.clamp(0.0, 15.0).floor() as i32;
        let (mut amp, mut freq) = (1.0f32, inp.detail_scale);
        for i in 0..=octaves {
            coord += inp.distortion * amp
                * (hash_cell((p[0] * freq).floor() as i32, (p[1] * freq).floor() as i32,
                             (p[2] * freq).floor() as i32, 31 + i as u32) - 0.5);
            amp *= inp.detail_roughness.clamp(0.0, 1.0); freq *= 2.0;
        }
    }
    let fac = profile(coord + inp.phase_offset / (2.0 * std::f32::consts::PI), profile_kind);
    ([fac, fac, fac, 1.0], fac)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn saw_wraps() { assert!((profile(1.25, PROFILE_SAW) - 0.25).abs() < 1e-6); }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/shader/nodes/node_shader_tex_wave.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
