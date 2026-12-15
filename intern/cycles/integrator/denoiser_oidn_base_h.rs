//! Rust port of `intern/cycles/integrator/denoiser_oidn_base.h`: shared
//! OIDN state (device/filter handles, quality, configured size) composed
//! into both CPU and GPU OIDN denoisers.
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/denoiser_oidn_base.h";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written-partial: OIDN device/filter handles are stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DenoiserQuality { Fast, Balanced, High }
impl Default for DenoiserQuality { fn default() -> Self { DenoiserQuality::High } }

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OidnDenoiserBase {
    pub has_device: bool,
    pub has_filter: bool,
    pub has_albedo_filter: bool,
    pub has_normal_filter: bool,
    pub quality: DenoiserQuality,
    pub is_configured: bool,
    pub configured_size: (i32, i32),
    pub custom_weights: Vec<u8>,
    pub use_pass_albedo: bool,
    pub use_pass_normal: bool,
}
impl OidnDenoiserBase {
    pub fn new() -> Self { Self::default() }
    pub fn needs_configure(&self, width: i32, height: i32) -> bool {
        !self.is_configured || self.configured_size != (width, height)
    }
    pub fn interface() -> &'static [&'static str] {
        &["create_filters", "load_custom_weights", "release_all_resources",
          "denoise_configure_if_needed", "new_filter"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults() {
        let b = OidnDenoiserBase::new();
        assert_eq!(b.quality, DenoiserQuality::High);
        assert!(b.needs_configure(64, 64));
        assert!(!b.has_device && !b.has_filter);
    }
}
