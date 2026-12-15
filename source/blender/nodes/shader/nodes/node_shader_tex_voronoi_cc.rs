//! Rust conversion of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_tex_voronoi.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_tex_voronoi.cc";
pub const ORIGINAL_LINES: u32 = 861;
pub const STATUS: &str = "written-partial: GPU/Cycles emission and fractal/detail octave composition omitted; single-octave Voronoi features only";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "ShaderNodeTexVoronoi";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "SH_NODE_TEX_VORONOI";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "Voronoi Texture";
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
    SocketDef::new("Detail", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], 0.0, 15.0),
    SocketDef::new("Roughness", SocketKind::Float, [0.5, 0.0, 0.0, 1.0], 0.0, 1.0),
    SocketDef::new("Lacunarity", SocketKind::Float, [2.0, 0.0, 0.0, 1.0], 0.0, 1000.0),
    SocketDef::new("Smoothness", SocketKind::Float, [1.0, 0.0, 0.0, 1.0], 0.0, 1.0),
    SocketDef::new("Exponent", SocketKind::Float, [0.5, 0.0, 0.0, 1.0], 0.0, 32.0),
    SocketDef::new("Randomness", SocketKind::Float, [1.0, 0.0, 0.0, 1.0], 0.0, 1.0),
];
/// Declared output sockets, in declaration order.
pub const OUTPUTS: &[SocketDef] = &[
    SocketDef::new("Distance", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Color", SocketKind::Color, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Position", SocketKind::Vector, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("W", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
    SocketDef::new("Radius", SocketKind::Float, [0.0, 0.0, 0.0, 1.0], -3.4028235e+38, 3.4028235e+38),
];
/// Enum items declared for this node's properties (value = order here;
/// DNA values for the principal enums are named constants in the logic).
pub const ENUM_ITEMS: &[EnumItem] = &[
    // (none declared in this file)
];

// DNA distance metrics and feature outputs.
pub const VOR_EUCLIDEAN: i32 = 0; pub const VOR_MANHATTAN: i32 = 1;
pub const VOR_CHEBYCHEV: i32 = 2; pub const VOR_MINKOWSKI: i32 = 3;
pub const VOR_F1: i32 = 0; pub const VOR_F2: i32 = 1;
pub const VOR_SMOOTH_F1: i32 = 2; pub const VOR_DISTANCE_TO_EDGE: i32 = 3;
pub const VOR_N_SPHERE_RADIUS: i32 = 4;
fn metric(d: Vec3, kind: i32, exponent: f32) -> f32 {
    match kind {
        VOR_MANHATTAN => d[0].abs() + d[1].abs() + d[2].abs(),
        VOR_CHEBYCHEV => d[0].abs().max(d[1].abs()).max(d[2].abs()),
        VOR_MINKOWSKI => { let e = exponent.max(0.01);
            (d[0].abs().powf(e) + d[1].abs().powf(e) + d[2].abs().powf(e)).powf(1.0 / e) }
        _ => (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(),
    }
}
#[derive(Clone, Copy, Debug)]
pub struct VoronoiResult { pub distance: f32, pub color: Color, pub position: Vec3,
                           pub w: f32, pub radius: f32 }
/// Voronoi over the 3x3x3 neighbourhood of hashed feature points.
pub fn voronoi_texture(vector: Vec3, w_in: f32, scale: f32, smoothness: f32,
                       exponent: f32, randomness: f32, feature: i32, distance_kind: i32,
                       dimensions: i32) -> VoronoiResult {
    let p = [vector[0] * scale, vector[1] * scale,
             if dimensions >= 3 { vector[2] * scale } else { w_in * scale }];
    let base = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
    let (mut f1, mut f2) = (f32::MAX, f32::MAX);
    let (mut nearest, mut nearest_cell) = ([0.0f32; 3], [0i32; 3]);
    let mut smooth = 0.0f32; let mut smooth_w = 0.0f32;
    for dz in -1..=1 { for dy in -1..=1 { for dx in -1..=1 {
        let cell = [base[0] + dx, base[1] + dy, base[2] + dz];
        let jitter = [0.5 + (hash_cell(cell[0], cell[1], cell[2], 41) - 0.5) * randomness,
                      0.5 + (hash_cell(cell[0], cell[1], cell[2], 53) - 0.5) * randomness,
                      0.5 + (hash_cell(cell[0], cell[1], cell[2], 67) - 0.5) * randomness];
        let point = [cell[0] as f32 + jitter[0], cell[1] as f32 + jitter[1], cell[2] as f32 + jitter[2]];
        let d = metric([p[0] - point[0], p[1] - point[1], p[2] - point[2]], distance_kind, exponent);
        if d < f1 { f2 = f1; f1 = d; nearest = point; nearest_cell = cell; }
        else if d < f2 { f2 = d; }
        let wgt = (-d / smoothness.max(1e-4)).exp();
        smooth += wgt * d; smooth_w += wgt;
    }}}
    let distance = match feature {
        VOR_F2 => f2,
        VOR_SMOOTH_F1 => if smooth_w > 0.0 { smooth / smooth_w } else { f1 },
        VOR_DISTANCE_TO_EDGE => (f2 - f1) * 0.5,
        VOR_N_SPHERE_RADIUS => f2 * 0.5,
        _ => f1,
    };
    let color = [hash_cell(nearest_cell[0], nearest_cell[1], nearest_cell[2], 71),
                 hash_cell(nearest_cell[0], nearest_cell[1], nearest_cell[2], 83),
                 hash_cell(nearest_cell[0], nearest_cell[1], nearest_cell[2], 97), 1.0];
    VoronoiResult { distance, color,
        position: [nearest[0] / scale.max(1e-9), nearest[1] / scale.max(1e-9), nearest[2] / scale.max(1e-9)],
        w: nearest[2], radius: f2 * 0.5 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn f2_ge_f1() {
        let a = voronoi_texture([0.3, 0.4, 0.5], 0.0, 5.0, 1.0, 0.5, 1.0, VOR_F1, VOR_EUCLIDEAN, 3);
        let b = voronoi_texture([0.3, 0.4, 0.5], 0.0, 5.0, 1.0, 0.5, 1.0, VOR_F2, VOR_EUCLIDEAN, 3);
        assert!(b.distance >= a.distance);
    }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/shader/nodes/node_shader_tex_voronoi.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
