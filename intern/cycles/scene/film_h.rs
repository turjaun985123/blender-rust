//! Rust mirror of upstream `intern/cycles/scene/film.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/film.h";
pub const ORIGINAL_LINES: u32 = 90;
pub const STATUS: &str = "written";

pub const FILTER_TABLE_SIZE: usize = 1024;
pub const TABLE_OFFSET_INVALID: i64 = -1;
pub const PASS_UNUSED: i32 = -1;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum FilterType { #[default] Box = 0, Gaussian = 1, BlackmanHarris = 2 }
pub const FILTER_NUM_TYPES: i32 = 3;
pub const FILTER_ENUM: &[(&str, FilterType)] = &[("box", FilterType::Box),
    ("gaussian", FilterType::Gaussian), ("blackman_harris", FilterType::BlackmanHarris)];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum PassType { #[default] None = 0, Combined = 1, Emission = 2, Background = 3, Ao = 4,
    Diffuse = 5, DiffuseDirect = 6, DiffuseIndirect = 7, Glossy = 8, GlossyDirect = 9,
    GlossyIndirect = 10, Transmission = 11, TransmissionDirect = 12, TransmissionIndirect = 13,
    Volume = 14, VolumeDirect = 15, VolumeIndirect = 16, VolumeScatter = 17, VolumeTransmit = 18,
    Depth = 32, Position = 33, Normal = 34, Roughness = 35, Uv = 36, ObjectId = 37,
    MaterialId = 38, Motion = 39, MotionWeight = 40, Cryptomatte = 41, AovColor = 42,
    AovValue = 43, AdaptiveAuxBuffer = 44, SampleCount = 45, DiffuseColor = 46,
    GlossyColor = 47, TransmissionColor = 48, Mist = 49, RenderTime = 50,
    ShadowCatcher = 51, ShadowCatcherSampleCount = 52, ShadowCatcherMatte = 53,
    GuidingColor = 54, GuidingProbability = 55, GuidingAvgRoughness = 56,
    VolumeMajorant = 57, VolumeMajorantSampleCount = 58,
    DenoisingAlbedo = 64, DenoisingSpecularAlbedo = 65, DenoisingNormal = 66,
    DenoisingRoughness = 67, DenoisingDepth = 68, DenoisingBackwardMotion = 69,
    DenoisingSpecularMotion = 70, BakePrimitive = 96, BakeSeed = 97, BakeDifferential = 98,
    DenoisingPrevious = 128 }
pub const PASS_CATEGORY_LIGHT_END: i32 = 31;
pub const PASS_CATEGORY_DATA_END: i32 = 63;
pub const PASS_CATEGORY_DENOISING_END: i32 = 95;
pub const PASS_CATEGORY_BAKE_END: i32 = 127;
pub const PASS_NUM: i32 = 129;
pub fn pass_mask(pass: PassType) -> u32 { 1u32 << ((pass as u32) % 32) }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum CryptomatteType { #[default] None = 0, Object = 1, Material = 2, Asset = 4, Accurate = 8 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PassMode { #[default] Noisy, Denoised }
#[derive(Clone, Debug, PartialEq)]
pub struct Pass {
    pub pass_type: PassType, pub mode: PassMode, pub name: String,
    pub lightgroup: String, pub is_auto: bool, pub components: i32,
    pub support_denoise: bool, pub divide_type: PassType,
    pub direct_type: PassType, pub indirect_type: PassType,
}
impl Pass {
    pub fn new(pass_type: PassType) -> Self {
        Self { pass_type, mode: PassMode::Noisy, name: String::new(), lightgroup: String::new(),
               is_auto: false, components: 4, support_denoise: false,
               divide_type: PassType::None, direct_type: PassType::None,
               indirect_type: PassType::None }
    }
}
pub const FILM_NODE_TYPE: &str = "film";
pub const FILM_SOCKETS: &[(&str, &str, &str, &str)] = &[
    ("exposure", "Exposure", "float", "1.0"),
    ("pass_alpha_threshold", "Pass Alpha Threshold", "float", "0.5"),
    ("filter_type", "Filter Type", "enum", "box"),
    ("filter_width", "Filter Width", "float", "1.0"),
    ("mist_start", "Mist Start", "float", "0.0"),
    ("mist_depth", "Mist Depth", "float", "100.0"),
    ("mist_falloff", "Mist Falloff", "float", "1.0"),
    ("display_pass", "Display Pass", "enum", "combined"),
    ("show_active_pixels", "Show Active Pixels", "boolean", "false"),
    ("cryptomatte_passes", "Cryptomatte Passes", "enum", "none"),
    ("cryptomatte_depth", "Cryptomatte Depth", "int", "0"),
    ("use_approximate_shadow_catcher", "Use Approximate Shadow Catcher", "boolean", "false"),
    ("use_sample_count", "Use Sample Count Pass", "boolean", "false"),
    ("denoising_pass_follow_reflections", "Denoising Pass Reflections", "boolean", "true"),
    ("denoising_pass_use_albedo_roughness_weighting",
     "Denoising Pass Albedo Roughness Weighting", "boolean", "true"),
];
#[derive(Clone, Debug, PartialEq)]
pub struct Film {
    pub exposure: f32, pub pass_alpha_threshold: f32, pub display_pass: PassType,
    pub show_active_pixels: bool, pub filter_type: FilterType, pub filter_width: f32,
    pub mist_start: f32, pub mist_depth: f32, pub mist_falloff: f32,
    pub cryptomatte_passes: CryptomatteType, pub cryptomatte_depth: i32,
    pub use_approximate_shadow_catcher: bool, pub use_sample_count: bool,
    pub denoising_pass_follow_reflections: bool,
    pub denoising_pass_use_albedo_roughness_weighting: bool,
    pub filter_table_offset: i64, pub modified: bool,
    pub prev_have_uv_pass: bool, pub prev_have_motion_pass: bool, pub prev_have_ao_pass: bool,
}
impl Default for Film {
    fn default() -> Self { Self { exposure: 1.0, pass_alpha_threshold: 0.5,
        display_pass: PassType::Combined, show_active_pixels: false,
        filter_type: FilterType::Box, filter_width: 1.0, mist_start: 0.0, mist_depth: 100.0,
        mist_falloff: 1.0, cryptomatte_passes: CryptomatteType::None, cryptomatte_depth: 0,
        use_approximate_shadow_catcher: false, use_sample_count: false,
        denoising_pass_follow_reflections: true,
        denoising_pass_use_albedo_roughness_weighting: true,
        filter_table_offset: TABLE_OFFSET_INVALID, modified: true,
        prev_have_uv_pass: false, prev_have_motion_pass: false, prev_have_ao_pass: false } }
}

impl Film { pub fn new() -> Self { Self::default() } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults_and_pass_values() {
        let f = Film::new();
        assert_eq!(f.exposure, 1.0);
        assert_eq!(PassType::Combined as i32, 1);
        assert_eq!(PassType::Depth as i32, 32);
        assert_eq!(PassType::DenoisingAlbedo as i32, 64);
        assert_eq!(FILM_SOCKETS.len(), 15);
    }
}
