// Port of upstream Blender `source/blender/draw/engines/workbench/workbench_shader_shared.hh` (commit 7d892b4e).
// Self-contained stand-ins; GPU work is recorded as plans, not executed.
// Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/workbench_shader_shared.hh";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written";

// Host/shared uniform layouts. Field order and padding mirror the shader
// structs so byte offsets can be reasoned about without a GPU.

pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct SolidLightData {
    pub direction: Float4,
    pub specular_color: Float4,
    /// rgb: diffuse color, a: wrapped-lighting factor.
    pub diffuse_color_wrap: Float4,
}
pub const SOLID_LIGHT_DATA_BYTES: usize = 48;

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct WorldData {
    pub viewport_size: Float2,
    pub viewport_size_inv: Float2,
    pub object_outline_color: Float4,
    pub shadow_direction_vs: Float4,
    pub shadow_focus: f32,
    pub shadow_shift: f32,
    pub shadow_mul: f32,
    pub shadow_add: f32,
    pub lights: [SolidLightData; 4],
    pub ambient_color: Float4,
    pub cavity_sample_start: i32,
    pub cavity_sample_end: i32,
    pub cavity_sample_count_inv: f32,
    pub cavity_jitter_scale: f32,
    pub cavity_valley_factor: f32,
    pub cavity_ridge_factor: f32,
    pub cavity_attenuation: f32,
    pub cavity_distance: f32,
    pub curvature_ridge: f32,
    pub curvature_valley: f32,
    pub ui_scale: f32,
    pub alpha_hash_scale: f32,
    pub matcap_orientation: i32,
    pub use_specular: u32, // bool32_t
    pub xray_mode: u32,    // bool32_t
    pub xray_alpha: f32,
    pub background_color: Float4,
}
impl Default for WorldData {
    fn default() -> Self {
        Self { viewport_size: [0.0; 2], viewport_size_inv: [0.0; 2],
               object_outline_color: [0.0; 4], shadow_direction_vs: [0.0; 4],
               shadow_focus: 0.0, shadow_shift: 0.0, shadow_mul: 0.0, shadow_add: 0.0,
               lights: [SolidLightData::default(); 4], ambient_color: [0.0; 4],
               cavity_sample_start: 0, cavity_sample_end: 0, cavity_sample_count_inv: 0.0,
               cavity_jitter_scale: 0.0, cavity_valley_factor: 0.0, cavity_ridge_factor: 0.0,
               cavity_attenuation: 0.0, cavity_distance: 0.0, curvature_ridge: 0.0,
               curvature_valley: 0.0, ui_scale: 0.0, alpha_hash_scale: 0.0,
               matcap_orientation: 0, use_specular: 0, xray_mode: 0, xray_alpha: 0.0,
               background_color: [0.0; 4] }
    }
}
/// 64 (header) + 4*48 lights + 16 ambient + 4*16 scalars + 16 background.
/// Upstream WorldData has four groups of four 4-byte scalars between
/// ambient_color and background_color (cavity x8, curvature/ui/alpha x4,
/// matcap/use_specular/xray x4), i.e. 64 scalar bytes, for 352 total.
pub const WORLD_DATA_BYTES: usize = 64 + 192 + 16 + 64 + 16;

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct ExtrudedFrustum {
    /// float3 corners padded to float4.
    pub corners: [Float4; 16],
    pub planes: [Float4; 12],
    pub corners_count: i32,
    pub planes_count: i32,
    pub _pad0: i32,
    pub _pad1: i32,
}
impl Default for ExtrudedFrustum {
    fn default() -> Self { Self { corners: [[0.0; 4]; 16], planes: [[0.0; 4]; 12],
                                  corners_count: 0, planes_count: 0, _pad0: 0, _pad1: 0 } }
}
pub const EXTRUDED_FRUSTUM_BYTES: usize = (16 + 12) * 16 + 16;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ShadowPassData {
    pub far_plane: Float4,
    pub light_direction_ws: Float3, // packed_float3
    /// Pixel size at 1 unit from the view origin.
    pub pixel_size: f32,
}
pub const SHADOW_PASS_DATA_BYTES: usize = 32;

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;
    #[test] fn layouts() {
        assert_eq!(size_of::<SolidLightData>(), SOLID_LIGHT_DATA_BYTES);
        assert_eq!(size_of::<WorldData>(), WORLD_DATA_BYTES);
        assert_eq!(size_of::<ExtrudedFrustum>(), EXTRUDED_FRUSTUM_BYTES);
        assert_eq!(size_of::<ShadowPassData>(), SHADOW_PASS_DATA_BYTES);
    }
}
