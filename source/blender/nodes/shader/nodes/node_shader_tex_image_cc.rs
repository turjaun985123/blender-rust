//! Rust conversion of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_tex_image.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_tex_image.cc";
pub const ORIGINAL_LINES: u32 = 325;
pub const STATUS: &str = "written-partial: image datablock sampling, colour management, UDIM/tile handling and GPU/Cycles emission omitted; projection/extension mapping only";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "ShaderNodeTexImage";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "SH_NODE_TEX_IMAGE";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Image Texture";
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
    SocketDef::new("Alpha", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
];
/// Enum items declared for this node's properties (value = order here;
/// DNA values for the principal enums are named constants in the logic).
pub const ENUM_ITEMS: &[EnumItem] = &[
    // (none declared in this file)
];

// DNA: projection, interpolation, extension enums.
pub const PROJ_FLAT: i32 = 0; pub const PROJ_BOX: i32 = 1;
pub const PROJ_SPHERE: i32 = 2; pub const PROJ_TUBE: i32 = 3;
pub const INTERP_LINEAR: i32 = 0; pub const INTERP_CLOSEST: i32 = 1;
pub const INTERP_CUBIC: i32 = 2; pub const INTERP_SMART: i32 = 3;
pub const EXT_REPEAT: i32 = 0; pub const EXT_EXTEND: i32 = 1;
pub const EXT_CLIP: i32 = 2; pub const EXT_MIRROR: i32 = 3;
/// Apply extension mode to one UV coordinate; None means clipped away.
pub fn extend_coord(u: f32, extension: i32) -> Option<f32> {
    match extension {
        EXT_EXTEND => Some(clamp01(u)),
        EXT_CLIP => if (0.0..=1.0).contains(&u) { Some(u) } else { None },
        EXT_MIRROR => { let m = u.rem_euclid(2.0); Some(if m > 1.0 { 2.0 - m } else { m }) }
        _ => Some(fract(u)),
    }
}
/// Project a 3D coordinate to UV for flat/sphere/tube; box picks the
/// dominant-axis face (blend weight returned separately by caller).
pub fn project_uv(vector: Vec3, projection: i32, normal: Vec3) -> [f32; 2] {
    match projection {
        PROJ_SPHERE => {
            let r = (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt().max(1e-9);
            [0.5 + vector[0].atan2(vector[1]) / (2.0 * std::f32::consts::PI),
             0.5 - (vector[2] / r).clamp(-1.0, 1.0).asin() / std::f32::consts::PI]
        }
        PROJ_TUBE => [0.5 + vector[0].atan2(vector[1]) / (2.0 * std::f32::consts::PI), vector[2]],
        PROJ_BOX => {
            let a = [normal[0].abs(), normal[1].abs(), normal[2].abs()];
            if a[0] >= a[1] && a[0] >= a[2] { [vector[1], vector[2]] }
            else if a[1] >= a[2] { [vector[0], vector[2]] } else { [vector[0], vector[1]] }
        }
        _ => [vector[0], vector[1]],
    }
}
/// Bilinear sample of a tiny in-memory RGBA image (row-major, bottom-up).
pub fn sample_bilinear(pixels: &[Color], width: usize, height: usize, uv: [f32; 2]) -> Color {
    if pixels.is_empty() || width == 0 || height == 0 { return [0.0, 0.0, 0.0, 0.0]; }
    let x = (clamp01(uv[0]) * (width - 1) as f32).clamp(0.0, (width - 1) as f32);
    let y = (clamp01(uv[1]) * (height - 1) as f32).clamp(0.0, (height - 1) as f32);
    let (x0, y0) = (x.floor() as usize, y.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(width - 1), (y0 + 1).min(height - 1));
    let (tx, ty) = (x - x0 as f32, y - y0 as f32);
    let at = |xx: usize, yy: usize| pixels[(yy * width + xx).min(pixels.len() - 1)];
    mix_color(mix_color(at(x0, y0), at(x1, y0), tx), mix_color(at(x0, y1), at(x1, y1), tx), ty)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn clip() { assert_eq!(extend_coord(1.5, EXT_CLIP), None); assert_eq!(extend_coord(1.5, EXT_REPEAT), Some(0.5)); }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/shader/nodes/node_shader_tex_image.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
