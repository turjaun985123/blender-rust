//! Rust conversion of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_volume_coefficients.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_volume_coefficients.cc";
pub const ORIGINAL_LINES: u32 = 181;
pub const STATUS: &str = "written-partial: volume closure decomposition in renderer omitted; coefficient record only";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "ShaderNodeVolumeCoefficients";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "SH_NODE_VOLUME_COEFFICIENTS";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Volume Coefficients";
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
    SocketDef::new("Weight", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Absorption Coefficients", SocketKind::Vector, [1.0, 1.0, 1.0, 0.0], 0.0, 1000.0),
    SocketDef::new("Scatter Coefficients", SocketKind::Vector, [1.0, 1.0, 1.0, 0.0], 0.0, 1000.0),
    SocketDef::new("Anisotropy", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -1.0, 1.0),
    SocketDef::new("IOR", SocketKind::Float, [1.33, 0.0, 0.0, 1.0], 1.0, 2.0),
    SocketDef::new("Backscatter", SocketKind::Float, [0.1, 0.0, 0.0, 1.0], 0.0, 0.5),
    SocketDef::new("Alpha", SocketKind::Float, [0.5, 0.0, 0.0, 1.0], 0.0, 500.0),
    SocketDef::new("Diameter", SocketKind::Float, [20.0, 0.0, 0.0, 1.0], 0.0, 50.0),
    SocketDef::new("Emission Coefficients", SocketKind::Vector, [0.0, 0.0, 0.0, 0.0], 0.0, 1000.0),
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

/// Decomposed volume coefficients (the node's outputs).
#[derive(Clone, Copy, Debug, Default)]
pub struct VolumeCoefficients {
    pub absorption: Vec3, pub scatter: Vec3, pub anisotropy: f32,
    pub ior: f32, pub backscatter: f32, pub alpha: f32, pub diameter: f32,
    pub emission: Vec3,
}
impl VolumeCoefficients {
    /// Extinction = absorption + scatter, per channel.
    pub fn extinction(&self) -> Vec3 {
        [self.absorption[0] + self.scatter[0], self.absorption[1] + self.scatter[1],
         self.absorption[2] + self.scatter[2]]
    }
    /// Single-scattering albedo, guarded against zero extinction.
    pub fn albedo(&self) -> Vec3 {
        let e = self.extinction();
        [if e[0] > 0.0 { self.scatter[0] / e[0] } else { 0.0 },
         if e[1] > 0.0 { self.scatter[1] / e[1] } else { 0.0 },
         if e[2] > 0.0 { self.scatter[2] / e[2] } else { 0.0 }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn extinction_sums() {
        let v = VolumeCoefficients { absorption: [1.0; 3], scatter: [2.0; 3], ..Default::default() };
        assert_eq!(v.extinction(), [3.0; 3]);
    }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/shader/nodes/node_shader_volume_coefficients.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
