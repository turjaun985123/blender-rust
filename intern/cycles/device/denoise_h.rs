//! Rust port of `intern/cycles/device/denoise.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/denoise.h";
pub const ORIGINAL_LINES: u32 = 99;
pub const STATUS: &str = "written";

/// Denoiser kinds; values are bit flags so masks can combine them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DenoiserType {
    None = 0,
    Optix = 2,
    OpenImageDenoise = 4,
    Dlss = 8,
}

pub const DENOISER_NUM: i32 = 9;
pub const DENOISER_ALL: i32 = !0;
pub type DenoiserTypeMask = i32;

/// Auxiliary passes a denoiser can consume.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DenoiserPass {
    None = 0,
    Albedo = 1 << 0,
    SpecularAlbedo = 1 << 1,
    Normal = 1 << 2,
    Roughness = 1 << 3,
    Depth = 1 << 4,
    BackwardMotion = 1 << 5,
    SpecularMotion = 1 << 6,
}

pub type DenoiserPassMask = i32;

/// Guiding-pass prefiltering strength.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DenoiserPrefilter {
    None = 1,
    Fast = 2,
    Accurate = 3,
}

pub const DENOISER_PREFILTER_NUM: i32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DenoiserQuality {
    High = 1,
    Balanced = 2,
    Fast = 3,
}

pub const DENOISER_QUALITY_NUM: i32 = 4;

/// Denoise parameters (node-serialised in the original; defaults are
/// always overwritten from the integrator node).
#[derive(Clone, Debug, PartialEq)]
pub struct DenoiseParams {
    pub use_denoiser: bool,
    pub denoiser_type: DenoiserType,
    pub start_sample: i32,
    pub passes: DenoiserPassMask,
    pub temporally_stable: bool,
    pub use_gpu: bool,
    pub prefilter: DenoiserPrefilter,
    pub quality: DenoiserQuality,
    pub upscale_factor: f32,
}

impl Default for DenoiseParams {
    fn default() -> Self {
        Self {
            use_denoiser: false,
            denoiser_type: DenoiserType::OpenImageDenoise,
            start_sample: 0,
            passes: DenoiserPass::Albedo as i32 | DenoiserPass::Normal as i32,
            temporally_stable: false,
            use_gpu: true,
            prefilter: DenoiserPrefilter::Fast,
            quality: DenoiserQuality::High,
            upscale_factor: 1.0,
        }
    }
}

impl DenoiseParams {
    pub fn has_pass(&self, pass: DenoiserPass) -> bool {
        self.passes & pass as i32 != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults() {
        let params = DenoiseParams::default();
        assert!(!params.use_denoiser);
        assert_eq!(params.denoiser_type, DenoiserType::OpenImageDenoise);
        assert!(params.has_pass(DenoiserPass::Albedo));
        assert!(params.has_pass(DenoiserPass::Normal));
        assert!(!params.has_pass(DenoiserPass::Depth));
        assert_eq!(params.upscale_factor, 1.0);
    }
}
