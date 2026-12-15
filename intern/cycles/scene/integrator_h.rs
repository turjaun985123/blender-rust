//! Rust mirror of upstream `intern/cycles/scene/integrator.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/integrator.h";
pub const ORIGINAL_LINES: u32 = 161;
pub const STATUS: &str = "written";

//! Integrator node declaration: socket fields and Halton state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum DirectLightSamplingType { #[default] Mis = 0, Forward = 1, Nee = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum GuidingDistributionType {
    #[default] ParallaxAwareVmm = 0, DirectionalQuadTree = 1, Vmm = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum GuidingDirectionalSamplingType {
    ProductMis = 0, #[default] Ris = 1, Roughness = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum SamplingPattern {
    #[default] SobolBurley = 0, TabulatedSobol = 1, BlueNoisePure = 2,
    BlueNoiseFirst = 3, BlueNoiseRound = 4, Automatic = 5 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum DenoiserType { None = 0, Optix = 2, #[default] OpenImageDenoise = 4, Dlss = 8 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum DenoiserPrefilter { None = 1, #[default] Fast = 2, Accurate = 3 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum DenoiserQuality { #[default] High = 1, Balanced = 2, Fast = 3 }
pub const DENOISER_PASS_ALBEDO: i32 = 1 << 0;
pub const DENOISER_PASS_NORMAL: i32 = 1 << 2;
/// Integer Halton sequence state (bases 2 and 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HaltonSequence { pub a2: i32, pub b2: i32, pub a3: i32, pub b3: i32 }
impl Default for HaltonSequence { fn default() -> Self { Self::new() } }
impl HaltonSequence {
    pub fn new() -> Self { let mut s = Self { a2: 0, b2: 1, a3: 0, b3: 1 }; s.reset(); s }
    pub fn reset(&mut self) { self.a2 = 0; self.b2 = 1; self.a3 = 0; self.b3 = 1; }
}
pub const INTEGRATOR_NODE_TYPE: &str = "integrator";
pub const MAX_SAMPLES: i32 = 1 << 24;
pub const AO_PASS_MODIFIED: u32 = 1 << 0;
pub const OBJECT_MANAGER: u32 = 1 << 1;
pub const UPDATE_ALL: u32 = u32::MAX;
pub const UPDATE_NONE: u32 = 0;
/// `Integrator` node record; defaults are the socket defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct Integrator {
    pub min_bounce: i32, pub max_bounce: i32,
    pub max_diffuse_bounce: i32, pub max_glossy_bounce: i32,
    pub max_transmission_bounce: i32, pub max_volume_bounce: i32,
    pub direct_light_sampling_type: DirectLightSamplingType,
    pub transparent_min_bounce: i32, pub transparent_max_bounce: i32,
    pub ao_bounces: i32, pub ao_factor: f32, pub ao_distance: f32,
    pub ao_additive_factor: f32,
    pub volume_ray_marching: bool, pub volume_max_steps: i32,
    pub volume_step_rate: f32,
    pub use_guiding: bool, pub deterministic_guiding: bool,
    pub use_surface_guiding: bool, pub surface_guiding_probability: f32,
    pub use_volume_guiding: bool, pub volume_guiding_probability: f32,
    pub guiding_training_samples: i32, pub use_guiding_direct_light: bool,
    pub use_guiding_mis_weights: bool,
    pub guiding_distribution_type: GuidingDistributionType,
    pub guiding_directional_sampling_type: GuidingDirectionalSamplingType,
    pub guiding_roughness_threshold: f32,
    pub caustics_reflective: bool, pub caustics_refractive: bool,
    pub filter_glossy: f32,
    pub use_direct_light: bool, pub use_indirect_light: bool,
    pub use_diffuse: bool, pub use_glossy: bool,
    pub use_transmission: bool, pub use_emission: bool,
    pub seed: i32, pub sample_clamp_direct: f32,
    pub sample_clamp_indirect: f32, pub motion_blur: bool,
    pub aa_samples: i32, pub use_sample_subset: bool,
    pub sample_subset_offset: i32, pub sample_subset_length: i32,
    pub use_light_tree: bool, pub light_sampling_threshold: f32,
    pub use_adaptive_sampling: bool, pub adaptive_min_samples: i32,
    pub adaptive_threshold: f32,
    pub sampling_pattern: SamplingPattern, pub scrambling_distance: f32,
    pub use_pixel_jitter: bool, pub use_custom_pixel_jitter_sample: bool,
    pub custom_pixel_jitter_sample: Vec<f32>,
    pub pixel_jitter_state: HaltonSequence, pub pixel_jitter_frame: i32,
    pub use_denoise: bool, pub denoiser_type: DenoiserType,
    pub denoise_start_sample: i32, pub denoiser_passes: i32,
    pub denoiser_prefilter: DenoiserPrefilter, pub denoise_use_gpu: bool,
    pub denoiser_quality: DenoiserQuality, pub denoiser_upscale_factor: f32,
    pub shadow_catcher_needs_recalc: bool,
    pub scene_has_shadow_catcher: bool,
    pub modified: bool,
}
impl Default for Integrator {
    fn default() -> Self {
        Self {
            min_bounce: 0, max_bounce: 7, max_diffuse_bounce: 7,
            max_glossy_bounce: 7, max_transmission_bounce: 7,
            max_volume_bounce: 7,
            direct_light_sampling_type: DirectLightSamplingType::Mis,
            transparent_min_bounce: 0, transparent_max_bounce: 7,
            ao_bounces: 0, ao_factor: 0.0, ao_distance: f32::MAX,
            ao_additive_factor: 0.0, volume_ray_marching: false,
            volume_max_steps: 1024, volume_step_rate: 1.0,
            use_guiding: false, deterministic_guiding: true,
            use_surface_guiding: true, surface_guiding_probability: 0.5,
            use_volume_guiding: true, volume_guiding_probability: 0.5,
            guiding_training_samples: 128, use_guiding_direct_light: true,
            use_guiding_mis_weights: true,
            guiding_distribution_type: GuidingDistributionType::ParallaxAwareVmm,
            guiding_directional_sampling_type: GuidingDirectionalSamplingType::Ris,
            guiding_roughness_threshold: 0.05,
            caustics_reflective: true, caustics_refractive: true,
            filter_glossy: 1.0, use_direct_light: true,
            use_indirect_light: true, use_diffuse: true, use_glossy: true,
            use_transmission: true, use_emission: true, seed: 0,
            sample_clamp_direct: 0.0, sample_clamp_indirect: 10.0,
            motion_blur: false, aa_samples: 0, use_sample_subset: false,
            sample_subset_offset: 0, sample_subset_length: MAX_SAMPLES,
            use_light_tree: true, light_sampling_threshold: 0.0,
            use_adaptive_sampling: true, adaptive_min_samples: 0,
            adaptive_threshold: 0.01,
            sampling_pattern: SamplingPattern::SobolBurley,
            scrambling_distance: 1.0, use_pixel_jitter: false,
            use_custom_pixel_jitter_sample: false,
            custom_pixel_jitter_sample: Vec::new(),
            pixel_jitter_state: HaltonSequence::new(), pixel_jitter_frame: 0,
            use_denoise: false, denoiser_type: DenoiserType::OpenImageDenoise,
            denoise_start_sample: 0,
            denoiser_passes: DENOISER_PASS_ALBEDO | DENOISER_PASS_NORMAL,
            denoiser_prefilter: DenoiserPrefilter::Fast, denoise_use_gpu: true,
            denoiser_quality: DenoiserQuality::High,
            denoiser_upscale_factor: 1.0,
            shadow_catcher_needs_recalc: true,
            scene_has_shadow_catcher: false, modified: true,
        }
    }
}
impl Integrator {
    pub fn new() -> Self { Self::default() }
    pub fn node_type_name(&self) -> &'static str { INTEGRATOR_NODE_TYPE }
    pub fn is_modified(&self) -> bool {
        self.modified || self.shadow_catcher_needs_recalc
    }
    pub fn clear_modified(&mut self) {
        self.modified = false; self.shadow_catcher_needs_recalc = false;
    }
}
/// Enum socket tables: (socket, [(name, value)]).
pub const INTEGRATOR_ENUM_SOCKETS: &[(&str, &[(&str, i32)])] = &[
    ("direct_light_sampling_type", &[("multiple_importance_sampling", 0),
        ("forward_path_tracing", 1), ("next_event_estimation", 2)]),
    ("guiding_distribution_type", &[("PARALLAX_AWARE_VMM", 0),
        ("DIRECTIONAL_QUAD_TREE", 1), ("VMM", 2)]),
    ("guiding_directional_sampling_type", &[("MIS", 0), ("RIS", 1),
        ("ROUGHNESS", 2)]),
    ("sampling_pattern", &[("sobol_burley", 0), ("tabulated_sobol", 1),
        ("blue_noise_pure", 2), ("blue_noise_round", 4),
        ("blue_noise_first", 3)]),
    ("denoiser_type", &[("none", 0), ("optix", 2),
        ("openimagedenoise", 4), ("dlss", 8)]),
    ("denoiser_prefilter", &[("none", 1), ("fast", 2), ("accurate", 3)]),
    ("denoiser_quality", &[("high", 1), ("balanced", 2), ("fast", 3)]),
];
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults() {
        let i = Integrator::new();
        assert_eq!(i.max_bounce, 7);
        assert_eq!(i.volume_max_steps, 1024);
        assert_eq!(i.sample_clamp_indirect, 10.0);
        assert_eq!(i.denoiser_passes, 5);
        assert_eq!(MAX_SAMPLES, 16_777_216);
        assert!(i.is_modified());
    }
}
