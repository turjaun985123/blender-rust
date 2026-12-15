//! Rust conversion of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_volume_principled.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_volume_principled.cc";
pub const ORIGINAL_LINES: u32 = 190;
pub const STATUS: &str = "written-partial: volume closure, blackbody tables and attribute sampling omitted; coefficient derivation only";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "ShaderNodeVolumePrincipled";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "SH_NODE_VOLUME_PRINCIPLED";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Principled Volume";
/// Node class constant name.
pub const NODE_CLASS: &str = "NODE_CLASS_SHADER";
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
    SocketDef::new("Color", SocketKind::Color, [0.5, 0.5, 0.5, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Color Attribute", SocketKind::String, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Density", SocketKind::Float, [1.0, 0.0, 0.0, 1.0], 0.0, 1000.0),
    SocketDef::new("Density Attribute", SocketKind::String, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Anisotropy", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -1.0, 1.0),
    SocketDef::new("Absorption Color", SocketKind::Color, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Emission Strength", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], 0.0, 1000.0),
    SocketDef::new("Emission Color", SocketKind::Color, [1.0, 1.0, 1.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Blackbody Intensity", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], 0.0, 1.0),
    SocketDef::new("Blackbody Tint", SocketKind::Color, [1.0, 1.0, 1.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Temperature", SocketKind::Float, [1000.0, 0.0, 0.0, 1.0], 0.0, 6500.0),
    SocketDef::new("Temperature Attribute", SocketKind::String, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Weight", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
];
/// Declared output sockets, in declaration order.
pub const OUTPUTS: &[SocketDef] = &[
    SocketDef::new("Volume", SocketKind::Shader, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
];
/// Enum items declared for this node's properties (value = order here;
/// DNA values for the principal enums are named constants in the logic).
pub const ENUM_ITEMS: &[EnumItem] = &[
    // (none declared in this file)
];

#[derive(Clone, Copy, Debug)]
pub struct PrincipledVolumeInputs {
    pub color: Color, pub density: f32, pub anisotropy: f32,
    pub absorption_color: Color, pub emission_strength: f32,
    pub emission_color: Color, pub blackbody_intensity: f32,
    pub blackbody_tint: Color, pub temperature: f32,
}
/// Derived coefficients: scatter from colour*density, absorption from
/// (1-absorption colour)*density, emission scaled by strength.
pub fn principled_volume_coefficients(inp: &PrincipledVolumeInputs) -> (Vec3, Vec3, Vec3) {
    let scatter = [inp.color[0] * inp.density, inp.color[1] * inp.density, inp.color[2] * inp.density];
    let absorption = [(1.0 - inp.absorption_color[0]) * inp.density,
                      (1.0 - inp.absorption_color[1]) * inp.density,
                      (1.0 - inp.absorption_color[2]) * inp.density];
    let bb = blackbody_approx(inp.temperature) ;
    let emission = [0usize, 1, 2].map(|i| inp.emission_color[i] * inp.emission_strength
        + bb[i] * inp.blackbody_tint[i] * inp.blackbody_intensity);
    (scatter, absorption, emission)
}
/// Crude blackbody tint ramp (red -> orange -> white) by temperature.
pub fn blackbody_approx(temperature: f32) -> Vec3 {
    let t = clamp01((temperature - 1000.0) / 9000.0);
    [1.0, lerp(0.25, 0.95, t), lerp(0.0, 0.9, t * t)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn hot_is_whiter() { assert!(blackbody_approx(9000.0)[2] > blackbody_approx(1500.0)[2]); }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/shader/nodes/node_shader_volume_principled.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
