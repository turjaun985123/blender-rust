//! Rust equivalent of upstream Blender file `source/blender/io/common/IO_gsplat.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/IO_gsplat.hh";
pub const ORIGINAL_LINES: u32 = 125;
pub const STATUS: &str = "written-partial: point-cloud attribute storage replaced by owned stand-in buffers (see gsplat.cc)";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quaternion { pub w: f32, pub x: f32, pub y: f32, pub z: f32 }
impl Default for Quaternion {
    fn default() -> Self { Self { w: 1.0, x: 0.0, y: 0.0, z: 0.0 } }
}

/// Mutable access to the Gaussian-splat attributes of a point cloud:
/// positions, `radiance:base`, `scale`, `rotation`, and one
/// `radiance:sh_<i>` float3 attribute per spherical-harmonic term.
/// Construction/finish live in gsplat.cc.
#[derive(Clone, Debug, Default)]
pub struct GsplatMutableAttributeAccessor {
    pub positions: Vec<Float3>,
    pub radiance_base: Vec<Float4>,
    pub scales: Vec<Float3>,
    pub rotations: Vec<Quaternion>,
    pub sh: Vec<Vec<Float3>>,
    pub finished: bool,
}
impl GsplatMutableAttributeAccessor {
    pub fn positions_for_write(&mut self) -> &mut [Float3] { &mut self.positions }
    pub fn radiance_base_for_write(&mut self) -> &mut [Float4] { &mut self.radiance_base }
    pub fn scales_for_write(&mut self) -> &mut [Float3] { &mut self.scales }
    pub fn rotations_for_write(&mut self) -> &mut [Quaternion] { &mut self.rotations }
    pub fn sh_for_write(&mut self) -> &mut [Vec<Float3>] { &mut self.sh }
}

/// SH degree needed for `dimension` harmonic terms beyond the base.
pub fn degree_for_dimension(dimension: i32) -> i32 {
    if dimension < 3 { 0 } else if dimension < 8 { 1 }
    else if dimension < 15 { 2 } else if dimension < 24 { 3 } else { 4 }
}
/// Harmonic terms (excluding base) stored for a degree; 0 out of range.
pub fn dimension_for_degree(degree: i32) -> i32 {
    match degree { 0 => 0, 1 => 3, 2 => 8, 3 => 15, 4 => 24, _ => 0 }
}
/// Gather one point's harmonics across the per-term attributes.
pub fn get_spherical_harmonics(sh_attrs: &[Vec<Float3>], point_index: usize, out: &mut [Float3]) {
    assert_eq!(out.len(), sh_attrs.len());
    for (i, attr) in sh_attrs.iter().enumerate() { out[i] = attr[point_index]; }
}
/// Scatter one point's harmonics into the per-term attributes.
pub fn set_spherical_harmonics(sh_attrs: &mut [Vec<Float3>], point_index: usize, values: &[Float3]) {
    assert_eq!(values.len(), sh_attrs.len());
    for (k, attr) in sh_attrs.iter_mut().enumerate() { attr[point_index] = values[k]; }
}

/// Activation decoding for files from the original Gaussian Splatting
/// paper, which store opacity/scale before activation.
pub struct OriginalActivationFunctions;
impl OriginalActivationFunctions {
    pub fn decode_opacity(opacity: f32) -> f32 {
        (1.0 / (1.0 + (-opacity).exp())).clamp(0.0, 1.0)
    }
    pub fn decode_scale(scale: Float3) -> Float3 {
        Float3 { x: scale.x.exp(), y: scale.y.exp(), z: scale.z.exp() }
    }
}
