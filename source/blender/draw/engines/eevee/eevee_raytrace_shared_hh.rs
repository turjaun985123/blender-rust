//! Ray-tracing uniform data: screen-thickness parameters, trace/AO blocks shared with shaders.
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_raytrace_shared.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 126;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Converts a pixel footprint into a depth-buffer thickness so screen
/// tracing can accept hits slightly behind the recorded surface.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ScreenThicknessParameters {
    pub thickness_ndc_scale: f32,
    pub thickness_ndc_bias: f32,
    pub thickness_vs_scale: f32,
    pub thickness_vs_bias: f32,
}
impl ScreenThicknessParameters {
    /// `winmat` is column-major [col][row]; only [3][3], [3][2] and
    /// [2][2] are read. Perspective when winmat[3][3] == 0.
    pub fn build(winmat: [[f32; 4]; 4], avg_pixel_radius_unit: f32,
                 min_pixel_thickness: f32, min_constant_thickness: f32) -> Self {
        let radius = avg_pixel_radius_unit * min_pixel_thickness;
        if winmat[3][3] == 0.0 {
            // Perspective: footprint grows with distance.
            Self {
                thickness_vs_scale: radius,
                thickness_vs_bias: -min_constant_thickness,
                // NDC to screen range halves the scale.
                thickness_ndc_scale: winmat[3][2] * 0.5,
                thickness_ndc_bias: 0.0,
            }
        } else {
            // Orthographic: fixed footprint; vs bias 1 avoids NaN.
            Self {
                thickness_vs_scale: 0.0,
                thickness_vs_bias: 1.0,
                thickness_ndc_scale: 0.0,
                thickness_ndc_bias: -(radius + min_constant_thickness)
                    * winmat[2][2] * 0.5,
            }
        }
    }
    /// Depth-buffer Z thickness of a pixel at view-space depth `vs_z`.
    pub fn pixel_depth_thickness_at(&self, vs_z: f32) -> f32 {
        let vs_thickness = vs_z * self.thickness_vs_scale + self.thickness_vs_bias;
        let ndc_thickness = vs_thickness / (vs_z * (vs_z + vs_thickness));
        ndc_thickness * self.thickness_ndc_scale + self.thickness_ndc_bias
    }
}

/// Main ray-trace uniform block.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct RayTraceData {
    /// View-projection used to render the previous frame.
    pub history_persmat: [[f32; 4]; 4],
    /// View-projection used to denoise the previous frame.
    pub denoise_history_persmat: [[f32; 4]; 4],
    pub full_resolution: [i32; 2],
    pub full_resolution_inv: [f32; 2],
    /// Scale/bias from trace resolution to input resolution.
    pub trace_pixel_offset: [i32; 2],
    pub trace_pixel_scale: i32,
    /// View-space object thickness for screen tracing.
    pub thickness: f32,
    pub fast_gi_resolution_bias: [i32; 2],
    pub fast_gi_resolution_scale: i32,
    /// LOD bias for the down-scaled radiance buffer.
    pub fast_gi_lod_bias: f32,
    /// UV scale removing fast-GI padding.
    pub fast_gi_uv_scale: [f32; 2],
    /// How fast trace steps grow.
    pub quality: f32,
    /// Roughness mask: traced while roughness*scale - bias stays positive.
    pub roughness_mask_scale: f32,
    pub roughness_mask_bias: f32,
    pub skip_denoise: u32,
    pub trace_refraction: u32,
    pub closure_index: i32,
    pub use_backface_hit: u32,
    pub backface_hit_scale: f32,
    pub _pad: [u32; 2],
    pub fast_gi_thickness: ScreenThicknessParameters,
    pub ray_thickness: ScreenThicknessParameters,
}
impl Default for RayTraceData {
    fn default() -> Self {
        Self {
            history_persmat: [[0.0; 4]; 4], denoise_history_persmat: [[0.0; 4]; 4],
            full_resolution: [0; 2], full_resolution_inv: [0.0; 2],
            trace_pixel_offset: [0; 2], trace_pixel_scale: 1, thickness: 0.0,
            fast_gi_resolution_bias: [0; 2], fast_gi_resolution_scale: 1,
            fast_gi_lod_bias: 0.0, fast_gi_uv_scale: [1.0; 2], quality: 0.0,
            roughness_mask_scale: 0.0, roughness_mask_bias: 0.0,
            skip_denoise: 0, trace_refraction: 1, closure_index: 0,
            use_backface_hit: 0, backface_hit_scale: 0.0, _pad: [0; 2],
            fast_gi_thickness: ScreenThicknessParameters::default(),
            ray_thickness: ScreenThicknessParameters::default(),
        }
    }
}
impl RayTraceData {
    /// Roughness mask fade width used upstream.
    pub const ROUGHNESS_MASK_FADE: f32 = 0.2;
    pub fn set_roughness_mask(&mut self, trace_max_roughness: f32) {
        self.roughness_mask_scale = 1.0 / Self::ROUGHNESS_MASK_FADE;
        self.roughness_mask_bias = self.roughness_mask_scale * trace_max_roughness;
    }
    /// 1 at/below max roughness fading to 0 across the fade band.
    pub fn roughness_mask(&self, roughness: f32) -> f32 {
        (self.roughness_mask_bias - roughness * self.roughness_mask_scale + 1.0)
            .clamp(0.0, 1.0)
    }
    pub fn set_full_resolution(&mut self, extent: [i32; 2]) {
        self.full_resolution = extent;
        self.full_resolution_inv = [1.0 / extent[0].max(1) as f32,
                                    1.0 / extent[1].max(1) as f32];
    }
}

/// Ambient-occlusion / fast-GI uniform block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct AoData {
    pub pixel_size: [f32; 2],
    pub distance: f32,
    pub lod_factor: f32,
    pub thickness_near: f32,
    pub thickness_far: f32,
    pub angle_bias: f32,
    pub gi_distance: f32,
    pub lod_factor_ao: f32,
    pub _pad: [f32; 3],
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thickness_branches() {
        let mut persp = [[0.0f32; 4]; 4];
        persp[3][2] = -0.2; // winmat[3][3] stays 0: perspective
        let p = ScreenThicknessParameters::build(persp, 0.01, 3.0, 0.05);
        assert_eq!(p.thickness_vs_bias, -0.05);
        assert!((p.thickness_ndc_scale + 0.1).abs() < 1e-6);
        let mut ortho = [[0.0f32; 4]; 4];
        ortho[3][3] = 1.0; ortho[2][2] = -0.5;
        let o = ScreenThicknessParameters::build(ortho, 0.01, 3.0, 0.05);
        assert_eq!(o.thickness_vs_bias, 1.0);
        assert!(o.thickness_ndc_bias > 0.0);
        let mut d = RayTraceData::default();
        d.set_roughness_mask(0.5);
        assert_eq!(d.roughness_mask(0.5), 1.0);
        assert_eq!(d.roughness_mask(0.7), 0.0);
    }
}
