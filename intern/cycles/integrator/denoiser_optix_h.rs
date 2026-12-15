//! Rust port of `intern/cycles/integrator/denoiser_optix.h`: declaration
//! of the OptiX denoiser with its state/scratch buffer layout.
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/denoiser_optix.h";
pub const ORIGINAL_LINES: u32 = 67;
pub const STATUS: &str = "written-partial: OptixDenoiser handle and device state buffer are stand-ins";

pub const MAX_TILE: i32 = 4096;
pub const PASS_ALBEDO: u32 = 1 << 0;
pub const PASS_NORMAL: u32 = 1 << 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelKind { Aov, Temporal, Upscale2x, TemporalUpscale2x }
/// Model from motion/upscale combination.
pub fn model_kind(use_motion: bool, use_upscale: bool) -> ModelKind {
    match (use_motion, use_upscale) {
        (true, true) => ModelKind::TemporalUpscale2x,
        (true, false) => ModelKind::Temporal,
        (false, true) => ModelKind::Upscale2x,
        (false, false) => ModelKind::Aov,
    }
}
/// Tile size capped at 4096 per dimension.
pub fn tile_size(width: i32, height: i32) -> (i32, i32) {
    (width.min(MAX_TILE), height.min(MAX_TILE))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DenoiserSizes {
    pub state_bytes: usize,
    pub scratch_bytes: usize,
    pub overlap_pixels: i32,
}
impl DenoiserSizes {
    /// Single allocation layout: [state][scratch].
    pub fn total_bytes(&self) -> usize { self.state_bytes + self.scratch_bytes }
    pub fn scratch_offset(&self) -> usize { self.state_bytes }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OptixDenoiser {
    pub has_handle: bool,
    pub is_configured: bool,
    pub configured_size: (i32, i32),
    pub state_bytes: usize,
    pub sizes: DenoiserSizes,
    pub use_pass_albedo: bool,
    pub use_pass_normal: bool,
    pub use_pass_motion: bool,
    pub use_upscale_model: bool,
}
impl OptixDenoiser {
    pub fn needs_recreate(&self, albedo: bool, normal: bool,
                          motion: bool, upscale: bool) -> bool {
        !self.has_handle || self.use_pass_albedo != albedo
            || self.use_pass_normal != normal || self.use_pass_motion != motion
            || self.use_upscale_model != upscale
    }
    pub fn interface() -> &'static [&'static str] {
        &["denoise_buffer", "is_device_supported",
          "denoise_filter_guiding_set_fake_albedo",
          "denoise_create_if_needed", "denoise_configure_if_needed",
          "denoise_run"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_and_tile_rules() {
        assert_eq!(model_kind(true, true), ModelKind::TemporalUpscale2x);
        assert_eq!(model_kind(false, false), ModelKind::Aov);
        assert_eq!(tile_size(8000, 100), (4096, 100));
        let sizes = DenoiserSizes { state_bytes: 10, scratch_bytes: 5,
                                    overlap_pixels: 16 };
        assert_eq!(sizes.total_bytes(), 15);
        assert_eq!(sizes.scratch_offset(), 10);
    }
}
