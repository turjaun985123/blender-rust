//! Rust conversion of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_tex_gabor.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_tex_gabor.cc";
pub const ORIGINAL_LINES: u32 = 243;
pub const STATUS: &str = "written-partial: GPU/Cycles emission and exact upstream Gabor kernel omitted; CPU Gabor approximation only";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "ShaderNodeTexGabor";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "SH_NODE_TEX_GABOR";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Gabor Texture";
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
    SocketDef::new("Scale", SocketKind::Float, [5.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Frequency", SocketKind::Float, [2.0, 0.0, 0.0, 1.0], 0.0, 3.4028235e+38),
    SocketDef::new("Anisotropy", SocketKind::Float, [1.0, 0.0, 0.0, 1.0], 0.0, 1.0),
    SocketDef::new("Orientation", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Orientation", SocketKind::Vector, [0.0, 0.0, 0.0, 0.0], -3.4028235e+38, 3.4028235e+38),
];
/// Declared output sockets, in declaration order.
pub const OUTPUTS: &[SocketDef] = &[
    SocketDef::new("Value", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Phase", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Intensity", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
];
/// Enum items declared for this node's properties (value = order here;
/// DNA values for the principal enums are named constants in the logic).
pub const ENUM_ITEMS: &[EnumItem] = &[
    // (none declared in this file)
];

pub const GABOR_2D: i32 = 0; // DNA SHD_GABOR_TYPE_2D
pub const GABOR_3D: i32 = 1; // DNA SHD_GABOR_TYPE_3D
/// Gabor noise: sum of Gaussian-windowed sinusoids at hashed lattice points.
/// Returns (value, phase, intensity) with value in roughly [-1, 1].
pub fn gabor_texture(vector: Vec3, scale: f32, frequency: f32, anisotropy: f32,
                     orientation: Vec3, gabor_type: i32) -> (f32, f32, f32) {
    let p = [vector[0] * scale, vector[1] * scale,
             if gabor_type == GABOR_3D { vector[2] * scale } else { 0.0 }];
    let base = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
    let (mut value, mut phase, mut intensity) = (0.0f32, 0.0f32, 0.0f32);
    for dz in -1..=1 { for dy in -1..=1 { for dx in -1..=1 {
        let cell = [base[0] + dx, base[1] + dy, base[2] + dz];
        let jitter = [hash_cell(cell[0], cell[1], cell[2], 11),
                      hash_cell(cell[0], cell[1], cell[2], 23),
                      hash_cell(cell[0], cell[1], cell[2], 37)];
        let d = [p[0] - (cell[0] as f32 + jitter[0]), p[1] - (cell[1] as f32 + jitter[1]),
                 p[2] - (cell[2] as f32 + jitter[2])];
        let dist2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        let gauss = (-std::f32::consts::PI * dist2).exp();
        let angle = if gabor_type == GABOR_3D {
            d[0] * orientation[0] + d[1] * orientation[1] + d[2] * orientation[2]
        } else {
            let a = orientation[0];
            d[0] * a.cos() + d[1] * a.sin()
        };
        let wave = (2.0 * std::f32::consts::PI * frequency * angle).cos();
        let w = gauss * (1.0 - anisotropy.clamp(0.0, 1.0) * 0.5);
        value += w * wave; phase += w * angle; intensity += w;
    }}}
    (value, phase, intensity)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn finite() { let (v, _, i) = gabor_texture([0.3, 0.7, 0.0], 5.0, 5.0, 1.0, [0.0; 3], GABOR_2D);
        assert!(v.is_finite() && i > 0.0); }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/shader/nodes/node_shader_tex_gabor.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
