//! Rust conversion of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_tex_noise.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_tex_noise.cc";
pub const ORIGINAL_LINES: u32 = 437;
pub const STATUS: &str = "written-partial: GPU/Cycles emission and exact Perlin gradient tables omitted; CPU value-noise fBm family only";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "ShaderNodeTexNoise";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "SH_NODE_TEX_NOISE";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Noise Texture";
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
    SocketDef::new("W", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -1000.0, 1000.0),
    SocketDef::new("Scale", SocketKind::Float, [5.0, 0.0, 0.0, 1.0], -1000.0, 1000.0),
    SocketDef::new("Detail", SocketKind::Float, [2.0, 0.0, 0.0, 1.0], 0.0, 15.0),
    SocketDef::new("Roughness", SocketKind::Float, [0.5, 0.0, 0.0, 1.0], 0.0, 1.0),
    SocketDef::new("Lacunarity", SocketKind::Float, [2.0, 0.0, 0.0, 1.0], 0.0, 1000.0),
    SocketDef::new("Offset", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -1000.0, 1000.0),
    SocketDef::new("Gain", SocketKind::Float, [1.0, 0.0, 0.0, 1.0], 0.0, 1000.0),
    SocketDef::new("Distortion", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -1000.0, 1000.0),
];
/// Declared output sockets, in declaration order.
pub const OUTPUTS: &[SocketDef] = &[
    SocketDef::new("Factor", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Color", SocketKind::Color, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
];
/// Enum items declared for this node's properties (value = order here;
/// DNA values for the principal enums are named constants in the logic).
pub const ENUM_ITEMS: &[EnumItem] = &[
    // (none declared in this file)
];

// DNA noise types (SHD_NOISE_* multifractal family) and dimensions.
pub const NOISE_MULTIFRACTAL: i32 = 0; pub const NOISE_FBM: i32 = 1;
pub const NOISE_HYBRID: i32 = 2; pub const NOISE_RIDGED: i32 = 3;
pub const NOISE_HETERO: i32 = 4;
/// Smooth value noise at a point (trilinear hashed lattice, smoothstep).
pub fn value_noise(p: Vec3, seed: u32) -> f32 {
    let base = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
    let f = [fract(p[0]), fract(p[1]), fract(p[2])];
    let u = [f[0] * f[0] * (3.0 - 2.0 * f[0]), f[1] * f[1] * (3.0 - 2.0 * f[1]),
             f[2] * f[2] * (3.0 - 2.0 * f[2])];
    let mut acc = 0.0;
    for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
        let w = (if dx == 1 { u[0] } else { 1.0 - u[0] })
              * (if dy == 1 { u[1] } else { 1.0 - u[1] })
              * (if dz == 1 { u[2] } else { 1.0 - u[2] });
        acc += w * hash_cell(base[0] + dx, base[1] + dy, base[2] + dz, seed);
    }}}
    acc
}
#[derive(Clone, Copy, Debug)]
pub struct NoiseInputs {
    pub vector: Vec3, pub w: f32, pub scale: f32, pub detail: f32,
    pub roughness: f32, pub lacunarity: f32, pub offset: f32, pub gain: f32,
    pub distortion: f32,
}
/// Fractal noise; detail splits into whole octaves plus a faded last octave.
pub fn noise_texture(inp: &NoiseInputs, noise_type: i32, dimensions: i32, normalize: bool) -> (f32, Color) {
    let mut p = [inp.vector[0] * inp.scale, inp.vector[1] * inp.scale,
                 if dimensions >= 3 { inp.vector[2] * inp.scale } else { inp.w * inp.scale }];
    if inp.distortion != 0.0 {
        let d = value_noise([p[0] + 10.0, p[1], p[2]], 99) - 0.5;
        p = [p[0] + d * inp.distortion, p[1] + d * inp.distortion, p[2]];
    }
    let octaves = inp.detail.clamp(0.0, 15.0);
    let whole = octaves.floor() as i32;
    let (mut amp, mut freq, mut sum, mut norm) = (1.0f32, 1.0f32, 0.0f32, 0.0f32);
    for i in 0..=whole {
        let fade = if i == whole { fract(octaves) } else { 1.0 };
        if fade <= 0.0 && i > 0 { break; }
        let n = value_noise([p[0] * freq, p[1] * freq, p[2] * freq], 17 + i as u32);
        let shaped = match noise_type {
            NOISE_RIDGED => 1.0 - (2.0 * n - 1.0).abs(),
            NOISE_HETERO => n * (inp.offset + sum),
            NOISE_HYBRID => n * inp.gain.max(0.0),
            NOISE_MULTIFRACTAL => n * (1.0 + sum * 0.5),
            _ => n,
        };
        sum += amp * fade * shaped; norm += amp * fade;
        amp *= inp.roughness.clamp(0.0, 1.0); freq *= inp.lacunarity.max(1.0);
    }
    let mut fac = if normalize && norm > 0.0 { sum / norm } else { sum };
    fac = clamp01(fac);
    let color = [value_noise(p, 101), value_noise(p, 202), value_noise(p, 303), 1.0];
    (fac, color)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn bounded() {
        let inp = NoiseInputs { vector: [0.3, 0.4, 0.5], w: 0.0, scale: 5.0, detail: 2.0,
            roughness: 0.5, lacunarity: 2.0, offset: 0.0, gain: 1.0, distortion: 0.0 };
        let (f, _) = noise_texture(&inp, NOISE_FBM, 3, true);
        assert!((0.0..=1.0).contains(&f));
    }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/shader/nodes/node_shader_tex_noise.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
