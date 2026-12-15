//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/ocio_shader_shared.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/ocio_shader_shared.hh";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written";

/// Uniform-block layouts shared between C++ and GLSL (std140-style fields).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OcioGpuCurveMappingParameters {
    pub mintable: [f32; 4], pub range: [f32; 4],
    pub ext_in_x: [f32; 4], pub ext_in_y: [f32; 4],
    pub ext_out_x: [f32; 4], pub ext_out_y: [f32; 4],
    pub first_x: [f32; 4], pub first_y: [f32; 4],
    pub last_x: [f32; 4], pub last_y: [f32; 4],
    pub black: [f32; 4], pub bwmul: [f32; 4],
    pub lut_size: i32, pub use_extend_extrapolate: i32,
    pub pad0: i32, pub pad1: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OcioGpuParameters {
    pub dither: f32, pub exponent: f32, pub opacity: f32,
    pub use_predivide: i32, pub do_overlay_merge: i32, pub use_hdr_display: i32,
    pub pad0: i32, pub pad1: i32,
    pub scene_linear_matrix: [[f32; 4]; 4],
}
impl OcioGpuParameters {
    pub fn identity_matrix() -> [[f32; 4]; 4] {
        [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]] }
    /// Scale (exposure) embedded in a 4x4, as done before binding.
    pub fn with_scale(scale: f32) -> Self {
        let mut m = Self::identity_matrix();
        m[0][0] = scale; m[1][1] = scale; m[2][2] = scale;
        Self { exponent: 1.0, opacity: 1.0, scene_linear_matrix: m, ..Default::default() }
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn layout_sizes() {
        assert_eq!(std::mem::size_of::<OcioGpuCurveMappingParameters>(), 12 * 16 + 16);
        assert_eq!(std::mem::size_of::<OcioGpuParameters>(), 32 + 64);
        assert_eq!(OcioGpuParameters::with_scale(2.0).scene_linear_matrix[1][1], 2.0);
    }
}
