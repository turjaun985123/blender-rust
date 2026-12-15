//! Rust conversion of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_tex_sky.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_tex_sky.cc";
pub const ORIGINAL_LINES: u32 = 405;
pub const STATUS: &str = "written-partial: Preetham/Hosek/Nishita sky models, sun disc rendering and GPU/Cycles emission omitted; storage, sun direction and simplified gradient only";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "ShaderNodeTexSky";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "SH_NODE_TEX_SKY";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Sky Texture";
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

// DNA sky models.
pub const SKY_PREETHAM: i32 = 0; pub const SKY_HOSEK: i32 = 1;
pub const SKY_SINGLE_SCATTERING: i32 = 2; pub const SKY_MULTIPLE_SCATTERING: i32 = 3;
/// DNA NodeTexSky fields.
#[derive(Clone, Copy, Debug)]
pub struct SkyStorage {
    pub sky_model: i32, pub sun_direction: Vec3, pub turbidity: f32,
    pub ground_albedo: f32, pub sun_size: f32, pub sun_intensity: f32,
    pub sun_elevation: f32, pub sun_rotation: f32, pub altitude: f32,
    pub air_density: f32, pub aerosol_density: f32, pub ozone_density: f32,
    pub sun_disc: bool,
}
impl Default for SkyStorage {
    fn default() -> Self { Self { sky_model: SKY_MULTIPLE_SCATTERING,
        sun_direction: [0.0, 0.0, 1.0], turbidity: 2.2, ground_albedo: 0.3,
        sun_size: 0.545, sun_intensity: 1.0, sun_elevation: 0.2618,
        sun_rotation: 0.0, altitude: 0.0, air_density: 1.0,
        aerosol_density: 1.0, ozone_density: 1.0, sun_disc: true } }
}
/// Sun direction from elevation/rotation (radians).
pub fn sun_direction(elevation: f32, rotation: f32) -> Vec3 {
    [elevation.cos() * rotation.sin(), elevation.cos() * rotation.cos(), elevation.sin()]
}
/// Simplified sky gradient: horizon haze to zenith blue, warm near the sun.
pub fn sky_color(dir: Vec3, st: &SkyStorage) -> Color {
    let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt().max(1e-9);
    let d = [dir[0] / len, dir[1] / len, dir[2] / len];
    let sun = sun_direction(st.sun_elevation, st.sun_rotation);
    let cosang = (d[0] * sun[0] + d[1] * sun[1] + d[2] * sun[2]).clamp(-1.0, 1.0);
    let zenith = [0.15, 0.35, 0.75, 1.0];
    let horizon = [0.75, 0.82, 0.9, 1.0];
    let ground = [st.ground_albedo, st.ground_albedo, st.ground_albedo, 1.0];
    let base = if d[2] >= 0.0 { mix_color(horizon, zenith, smoothstep(0.0, 0.6, d[2])) }
               else { mix_color(horizon, ground, smoothstep(0.0, -0.3, d[2])) };
    let glow = cosang.max(0.0).powf(64.0) * st.sun_intensity;
    let disc = if st.sun_disc && cosang > (st.sun_size.to_radians() * 0.5).cos() {
        st.sun_intensity * 10.0 } else { 0.0 };
    [base[0] + glow + disc, base[1] + glow * 0.9 + disc, base[2] + glow * 0.7 + disc, 1.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn sun_up() { assert!((sun_direction(std::f32::consts::FRAC_PI_2, 0.0)[2] - 1.0).abs() < 1e-6); }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/shader/nodes/node_shader_tex_sky.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
