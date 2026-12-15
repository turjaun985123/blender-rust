//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/shaders/gpu_shader_display_transform_fallback_lib.glsl` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/shaders/gpu_shader_display_transform_fallback_lib.glsl";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written";

/// Hardcoded sRGB transfer functions (fallback display transform).
pub fn srgb_to_linear_rgb(c: f32) -> f32 {
    if c < 0.04045 {
        if c < 0.0 { 0.0 } else { c * (1.0 / 12.92) }
    } else {
        ((c + 0.055) * (1.0 / 1.055)).powf(2.4)
    }
}
pub fn srgb_to_linear_rgb3(c: [f32; 3]) -> [f32; 3] {
    [srgb_to_linear_rgb(c[0]), srgb_to_linear_rgb(c[1]), srgb_to_linear_rgb(c[2])] }
pub fn linear_rgb_to_srgb(c: f32) -> f32 {
    if c < 0.0031308 {
        if c < 0.0 { 0.0 } else { c * 12.92 }
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}
pub fn linear_rgb_to_srgb3(c: [f32; 3]) -> [f32; 3] {
    [linear_rgb_to_srgb(c[0]), linear_rgb_to_srgb(c[1]), linear_rgb_to_srgb(c[2])] }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn round_trip() {
        for v in [0.0f32, 0.01, 0.18, 0.5, 1.0] {
            let back = linear_rgb_to_srgb(srgb_to_linear_rgb(v));
            assert!((back - v).abs() < 1e-5, "{v} -> {back}");
        }
        assert_eq!(srgb_to_linear_rgb(-1.0), 0.0);
        assert_eq!(linear_rgb_to_srgb(-1.0), 0.0);
    }
}
