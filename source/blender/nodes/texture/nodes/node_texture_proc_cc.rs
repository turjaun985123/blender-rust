//! Rust conversion of upstream Blender file `source/blender/nodes/texture/nodes/node_texture_proc.cc`.
//!
//! Self-contained equivalent: node declaration table (sockets verified
//! against the original declaration), properties/enums, and the node's
//! logic as pure functions over local stand-in types. Renderer/GPU
//! integration is represented by stand-in inputs where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/texture/nodes/node_texture_proc.cc";
pub const ORIGINAL_LINES: u32 = 283;
pub const STATUS: &str = "written-partial: exact legacy procedural texture kernels (clouds/marble/wood/etc.) omitted; simplified CPU patterns only";

/// Node idname (empty for infrastructure files without a node type).
pub const IDNAME: &str = "";
/// Legacy/DNA node type constant name, when declared.
pub const LEGACY_TYPE: &str = "";
/// UI name shown in the Add menu.
pub const UI_NAME: &str = "";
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
    // (none declared in this file)
];
/// Declared output sockets, in declaration order.
pub const OUTPUTS: &[SocketDef] = &[
    // (none declared in this file)
];
/// Enum items declared for this node's properties (value = order here;
/// DNA values for the principal enums are named constants in the logic).
pub const ENUM_ITEMS: &[EnumItem] = &[
    // (none declared in this file)
];

// Procedural texture kinds registered by this file.
pub const PROC_BLEND: i32 = 0; pub const PROC_CLOUDS: i32 = 1; pub const PROC_DISTNOISE: i32 = 2;
pub const PROC_MAGIC: i32 = 3; pub const PROC_MARBLE: i32 = 4; pub const PROC_MUSGRAVE: i32 = 5;
pub const PROC_NOISE: i32 = 6; pub const PROC_STUCCI: i32 = 7; pub const PROC_VORONOI: i32 = 8;
pub const PROC_WOOD: i32 = 9;
fn value_noise(p: Vec3, seed: u32) -> f32 {
    let base = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
    let f = [fract(p[0]), fract(p[1]), fract(p[2])];
    let mut acc = 0.0;
    for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
        let w = (if dx == 1 { f[0] } else { 1.0 - f[0] })
              * (if dy == 1 { f[1] } else { 1.0 - f[1] })
              * (if dz == 1 { f[2] } else { 1.0 - f[2] });
        acc += w * hash_cell(base[0] + dx, base[1] + dy, base[2] + dz, seed);
    }}}
    acc
}
fn fbm(p: Vec3, octaves: i32) -> f32 {
    let (mut amp, mut freq, mut sum, mut norm) = (1.0f32, 1.0f32, 0.0f32, 0.0f32);
    for i in 0..octaves.max(1) {
        sum += amp * value_noise([p[0] * freq, p[1] * freq, p[2] * freq], 7 + i as u32);
        norm += amp; amp *= 0.5; freq *= 2.0;
    }
    sum / norm
}
/// Simplified procedural pattern value in [0, 1] per kind.
pub fn proc_texture(kind: i32, co: Vec3, scale: f32) -> f32 {
    let p = [co[0] * scale, co[1] * scale, co[2] * scale];
    let v = match kind {
        PROC_BLEND => clamp01(p[0]),
        PROC_CLOUDS | PROC_MUSGRAVE => fbm(p, 4),
        PROC_DISTNOISE => fbm([p[0] + fbm(p, 2), p[1], p[2]], 3),
        PROC_MAGIC => 0.5 + 0.5 * ((p[0] + p[1] + p[2]) * 5.0).sin(),
        PROC_MARBLE => 0.5 + 0.5 * ((p[0] + fbm(p, 4) * 4.0) * std::f32::consts::PI).sin(),
        PROC_NOISE => hash_cell(p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32, 3),
        PROC_STUCCI => (fbm(p, 3) - 0.5).abs() * 2.0,
        PROC_VORONOI => {
            let base = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
            let mut best = f32::MAX;
            for dz in -1..=1 { for dy in -1..=1 { for dx in -1..=1 {
                let cell = [base[0] + dx, base[1] + dy, base[2] + dz];
                let point = [cell[0] as f32 + hash_cell(cell[0], cell[1], cell[2], 19),
                             cell[1] as f32 + hash_cell(cell[0], cell[1], cell[2], 29),
                             cell[2] as f32 + hash_cell(cell[0], cell[1], cell[2], 39)];
                let d = ((p[0] - point[0]).powi(2) + (p[1] - point[1]).powi(2)
                       + (p[2] - point[2]).powi(2)).sqrt();
                best = best.min(d);
            }}}
            clamp01(best)
        }
        PROC_WOOD => fract((p[0] * p[0] + p[1] * p[1]).sqrt() + fbm(p, 3)),
        _ => 0.0,
    };
    clamp01(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn bounded() {
        for kind in 0..=9 { assert!((0.0..=1.0).contains(&proc_texture(kind, [0.3, 0.4, 0.5], 2.0))); }
    }

    #[test]
    fn declaration_table_sane() {
        assert_eq!(ORIGINAL_PATH, "source/blender/nodes/texture/nodes/node_texture_proc.cc");
        for s in INPUTS.iter().chain(OUTPUTS.iter()) {
            assert!(!s.name.is_empty());
            assert!(s.min <= s.max);
        }
    }
}
