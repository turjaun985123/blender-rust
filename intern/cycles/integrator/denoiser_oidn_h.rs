//! Rust port of `intern/cycles/integrator/denoiser_oidn.h`: declaration of
//! the CPU OpenImageDenoise denoiser.
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/denoiser_oidn.h";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written-partial: OIDN handles and thread mutex are stand-ins";

/// Passes denoised in order (real-albedo passes before fake-albedo pass).
pub const DENOISE_PASSES: &[&str] = &["combined", "shadow_catcher_matte", "shadow_catcher"];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OidnDenoiser {
    pub has_base: bool, // WITH_OPENIMAGEDENOISE
    pub mutex_locked: bool,
    pub cancelled: bool,
}
impl OidnDenoiser {
    pub fn new(with_oidn: bool) -> Self {
        Self { has_base: with_oidn, ..Default::default() }
    }
    /// One denoise at a time: OIDN is itself multithreaded.
    pub fn try_lock(&mut self) -> bool {
        if self.mutex_locked { return false; }
        self.mutex_locked = true;
        true
    }
    pub fn unlock(&mut self) { self.mutex_locked = false; }
    pub fn interface() -> &'static [&'static str] {
        &["denoise_buffer", "denoise_create_if_needed", "denoise_run",
          "commit_and_execute_filter", "set_common_filter_params"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mutex_exclusion() {
        let mut d = OidnDenoiser::new(true);
        assert!(d.try_lock());
        assert!(!d.try_lock());
        d.unlock();
        assert!(d.try_lock());
        assert_eq!(DENOISE_PASSES.len(), 3);
    }
}
