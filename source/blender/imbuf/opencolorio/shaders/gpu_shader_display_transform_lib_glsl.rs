//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/shaders/gpu_shader_display_transform_lib.glsl` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/shaders/gpu_shader_display_transform_lib.glsl";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written-partial: runtime-generated OCIO functions are identity placeholders";

/// Placeholder library replaced at runtime by OCIO-generated code.
pub const RUNTIME_GENERATED: bool = true;
pub fn ocio_to_scene_linear(pixel: [f32; 4]) -> [f32; 4] { pixel }
pub fn ocio_to_display(pixel: [f32; 4]) -> [f32; 4] { pixel }
pub fn srgb_to_linear_rgb(c: f32) -> f32 {
    if c < 0.04045 {
        if c < 0.0 { 0.0 } else { c * (1.0 / 12.92) }
    } else { ((c + 0.055) * (1.0 / 1.055)).powf(2.4) }
}
pub fn linear_rgb_to_srgb(c: f32) -> f32 {
    if c < 0.0031308 {
        if c < 0.0 { 0.0 } else { c * 12.92 }
    } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn identity_placeholders() {
        assert_eq!(ocio_to_display([0.1, 0.2, 0.3, 1.0]), [0.1, 0.2, 0.3, 1.0]);
        assert!(RUNTIME_GENERATED);
    }
}
