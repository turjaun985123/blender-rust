//! Rust mirror of upstream `intern/cycles/scene/integrator.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/integrator.cpp";
pub const ORIGINAL_LINES: u32 = 574;
pub const STATUS: &str = "written-partial: device/scene are stand-in records; tabulated Sobol LUT is a size plan, not generated samples";

//! Integrator implementation: Halton jitter, kernel packing plan,
//! adaptive sampling, denoise and guiding parameter derivation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HaltonSequence { pub a2: i32, pub b2: i32, pub a3: i32, pub b3: i32 }
impl HaltonSequence {
    pub fn new() -> Self { Self { a2: 0, b2: 1, a3: 0, b3: 1 } }
    pub fn reset(&mut self) { *self = Self::new(); }
    pub fn next(&mut self) -> (f32, f32) {
        (halton(&mut self.a2, &mut self.b2, 2) - 0.5,
         halton(&mut self.a3, &mut self.b3, 3) - 0.5)
    }
}
fn halton(a: &mut i32, b: &mut i32, base: i32) -> f32 {
    let x = *b - *a;
    if x == 1 { *a = 1; *b *= base; } else {
        let mut y = *b / base;
        while x <= y { y /= base; }
        *a = (1 + base) * y - x;
    }
    *a as f32 / *b as f32
}
pub const MAX_SAMPLES: i32 = 1 << 24;
pub const MIN_TAB_SOBOL_SAMPLES: i32 = 256;
pub const MAX_TAB_SOBOL_SAMPLES: i32 = 8192;
pub const NUM_TAB_SOBOL_DIMENSIONS: i32 = 4;
pub const NUM_TAB_SOBOL_PATTERNS: i32 = 256;
pub const FILTER_CLOSURE_EMISSION: u32 = 1 << 0;
pub const FILTER_CLOSURE_DIFFUSE: u32 = 1 << 1;
pub const FILTER_CLOSURE_GLOSSY: u32 = 1 << 2;
pub const FILTER_CLOSURE_TRANSMISSION: u32 = 1 << 3;
pub const FILTER_CLOSURE_TRANSPARENT: u32 = 1 << 4;
pub const FILTER_CLOSURE_DIRECT_LIGHT: u32 = 1 << 5;
pub const AO_PASS_MODIFIED: u32 = 1 << 0;
pub const OBJECT_MANAGER: u32 = 1 << 1;
pub const UPDATE_ALL: u32 = u32::MAX;
/// Scene facts the packing logic reads (stand-in).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SceneFacts {
    pub has_transparent_shadow_shader: bool,
    pub baking: bool,
    pub film_exposure: f32,
    pub has_shadow_catcher: bool,
    pub device_has_guiding: bool,
    pub use_light_tree_effective: bool,
}
/// Integrator inputs relevant to packing (subset record).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IntegratorParams {
    pub min_bounce: i32, pub max_bounce: i32,
    pub max_diffuse_bounce: i32, pub max_glossy_bounce: i32,
    pub max_transmission_bounce: i32, pub max_volume_bounce: i32,
    pub transparent_min_bounce: i32, pub transparent_max_bounce: i32,
    pub ao_bounces: i32, pub ao_factor: f32, pub ao_distance: f32,
    pub ao_additive_factor: f32, pub filter_glossy: f32,
    pub use_direct_light: bool, pub use_indirect_light: bool,
    pub use_diffuse: bool, pub use_glossy: bool,
    pub use_transmission: bool, pub use_emission: bool,
    pub sample_clamp_direct: f32, pub sample_clamp_indirect: f32,
    pub aa_samples: i32, pub sampling_pattern: i32,
    pub use_pixel_jitter: bool, pub use_custom_pixel_jitter_sample: bool,
    pub custom_pixel_jitter: (f32, f32), pub seed: i32,
    pub light_sampling_threshold: f32, pub use_denoise: bool,
    pub denoiser_is_dlss: bool,
}
impl Default for IntegratorParams {
    fn default() -> Self {
        Self { min_bounce: 0, max_bounce: 7, max_diffuse_bounce: 7,
            max_glossy_bounce: 7, max_transmission_bounce: 7,
            max_volume_bounce: 7, transparent_min_bounce: 0,
            transparent_max_bounce: 7, ao_bounces: 0, ao_factor: 0.0,
            ao_distance: f32::MAX, ao_additive_factor: 0.0,
            filter_glossy: 1.0, use_direct_light: true,
            use_indirect_light: true, use_diffuse: true, use_glossy: true,
            use_transmission: true, use_emission: true,
            sample_clamp_direct: 0.0, sample_clamp_indirect: 10.0,
            aa_samples: 0, sampling_pattern: 0, use_pixel_jitter: false,
            use_custom_pixel_jitter_sample: false,
            custom_pixel_jitter: (0.0, 0.0), seed: 0,
            light_sampling_threshold: 0.0, use_denoise: false,
            denoiser_is_dlss: false }
    }
}
/// Packed kernel integrator plan (`KernelIntegrator` subset).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelIntegratorPlan {
    pub min_bounce: i32, pub max_bounce: i32,
    pub max_diffuse_bounce: i32, pub max_glossy_bounce: i32,
    pub max_transmission_bounce: i32, pub max_volume_bounce: i32,
    pub transparent_min_bounce: i32, pub transparent_max_bounce: i32,
    pub ao_bounces: i32, pub transparent_shadows: bool,
    pub filter_glossy: f32, pub differential_widen_scale: f32,
    pub filter_closures: u32, pub sample_clamp_direct: f32,
    pub sample_clamp_indirect: f32, pub sampling_pattern: i32,
    pub blue_noise_sequence_length: i32, pub sobol_index_mask: u32,
    pub seed: i32, pub light_inv_rr_threshold: f32,
    pub tabulated_sobol_sequence_size: i32, pub sobol_lut_size: i32,
    pub has_shadow_catcher: bool, pub pixel_jitter: (f32, f32),
    pub use_pixel_jitter: bool,
}
fn next_power_of_two(mut v: i32) -> i32 {
    if v <= 1 { return 1; }
    v -= 1; v |= v >> 1; v |= v >> 2; v |= v >> 4; v |= v >> 8; v |= v >> 16; v + 1
}
fn is_power_of_two(v: i32) -> bool { v > 0 && (v & (v - 1)) == 0 }
fn hash_uint(mut x: u32) -> u32 {
    x ^= x >> 16; x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15; x = x.wrapping_mul(0x846c_a68b); x ^ (x >> 16)
}
/// `device_update` packing over stand-in records.
pub fn device_update(p: &IntegratorParams, scene: &SceneFacts,
                     jitter: &mut HaltonSequence, jitter_frame: &mut i32)
    -> KernelIntegratorPlan {
    let mut k = KernelIntegratorPlan::default();
    k.use_pixel_jitter = p.use_pixel_jitter
        || (p.use_denoise && p.denoiser_is_dlss);
    // +1 so bounce 0 means direct light only.
    k.min_bounce = p.min_bounce + 1; k.max_bounce = p.max_bounce + 1;
    k.max_diffuse_bounce = p.max_diffuse_bounce + 1;
    k.max_glossy_bounce = p.max_glossy_bounce + 1;
    k.max_transmission_bounce = p.max_transmission_bounce + 1;
    k.max_volume_bounce = p.max_volume_bounce + 1;
    k.transparent_min_bounce = p.transparent_min_bounce + 1;
    k.transparent_max_bounce = p.transparent_max_bounce;
    k.ao_bounces = if p.ao_factor != 0.0 { p.ao_bounces } else { 0 };
    k.transparent_shadows = scene.has_transparent_shadow_shader;
    k.filter_glossy = if p.filter_glossy == 0.0 { f32::MAX } else { 1.0 / p.filter_glossy };
    k.differential_widen_scale = 1.0f32.min(p.filter_glossy);
    if !p.use_direct_light { k.filter_closures |= FILTER_CLOSURE_DIRECT_LIGHT; }
    if !p.use_indirect_light { k.min_bounce = 1; k.max_bounce = 1; }
    if !p.use_diffuse { k.filter_closures |= FILTER_CLOSURE_DIFFUSE; }
    if !p.use_glossy { k.filter_closures |= FILTER_CLOSURE_GLOSSY; }
    if !p.use_transmission { k.filter_closures |= FILTER_CLOSURE_TRANSMISSION; }
    if !p.use_emission { k.filter_closures |= FILTER_CLOSURE_EMISSION; }
    if scene.baking { k.filter_closures |= FILTER_CLOSURE_TRANSPARENT; }
    k.sample_clamp_direct = if p.sample_clamp_direct == 0.0 { f32::MAX }
        else { p.sample_clamp_direct * 3.0 };
    k.sample_clamp_indirect = if p.sample_clamp_indirect == 0.0 { f32::MAX }
        else { p.sample_clamp_indirect * 3.0 };
    let clamped = p.aa_samples.min(MAX_SAMPLES);
    k.sampling_pattern = p.sampling_pattern;
    k.sobol_index_mask = (next_power_of_two(clamped - 1) - 1) as u32;
    k.sobol_index_mask = k.sobol_index_mask.reverse_bits();
    k.blue_noise_sequence_length = clamped;
    if k.sampling_pattern == 4 { // blue_noise_round -> pure
        if !is_power_of_two(clamped) {
            k.blue_noise_sequence_length = next_power_of_two(clamped);
        }
        k.sampling_pattern = 2;
    }
    if k.sampling_pattern == 3 { k.blue_noise_sequence_length -= 1; }
    k.seed = if k.use_pixel_jitter {
        if p.use_custom_pixel_jitter_sample {
            hash_uint(hash_uint(p.seed as u32) ^ *jitter_frame as u32) as i32
        } else {
            hash_uint(hash_uint(p.seed as u32) ^ jitter.a2 as u32
                      ^ (jitter.a3 as u32).rotate_left(16)) as i32
        }
    } else if k.sampling_pattern == 3 || k.sampling_pattern == 2 {
        hash_uint(p.seed as u32) as i32
    } else { p.seed };
    k.light_inv_rr_threshold = if p.light_sampling_threshold > 0.0
        && !scene.use_light_tree_effective {
        scene.film_exposure / p.light_sampling_threshold
    } else { 0.0 };
    let seq = next_power_of_two(clamped - 1)
        .clamp(MIN_TAB_SOBOL_SAMPLES, MAX_TAB_SOBOL_SAMPLES);
    if k.sampling_pattern == 1 {
        k.tabulated_sobol_sequence_size = seq;
        k.sobol_lut_size = seq * NUM_TAB_SOBOL_PATTERNS * NUM_TAB_SOBOL_DIMENSIONS;
    }
    k.has_shadow_catcher = scene.has_shadow_catcher;
    if k.use_pixel_jitter {
        if p.use_custom_pixel_jitter_sample {
            k.pixel_jitter = p.custom_pixel_jitter; *jitter_frame += 1;
        } else { k.pixel_jitter = jitter.next(); }
    } else {
        k.pixel_jitter = (f32::MAX, f32::MAX); jitter.reset();
    }
    k
}
/// `tag_update` effects as flags for the caller.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TagUpdateEffects {
    pub tag_modified: bool, pub ao_bounces_modified: bool,
    pub shadow_catcher_recalc: bool,
}
pub fn tag_update(flag: u32) -> TagUpdateEffects {
    TagUpdateEffects { tag_modified: flag == UPDATE_ALL,
        ao_bounces_modified: flag & AO_PASS_MODIFIED != 0,
        shadow_catcher_recalc: flag & OBJECT_MANAGER != 0 }
}
pub const KERNEL_FEATURE_AO_ADDITIVE: u64 = 1 << 23;
pub const KERNEL_FEATURE_LIGHT_TREE: u64 = 1 << 31;
pub fn get_kernel_features(ao_additive_factor: f32, use_light_tree: bool) -> u64 {
    let mut f = 0;
    if ao_additive_factor != 0.0 { f |= KERNEL_FEATURE_AO_ADDITIVE; }
    if use_light_tree { f |= KERNEL_FEATURE_LIGHT_TREE; }
    f
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AdaptiveSampling {
    pub use_adaptive: bool, pub threshold: f32,
    pub min_samples: i32, pub adaptive_step: i32,
}
#[allow(clippy::too_many_arguments)]
pub fn get_adaptive_sampling(use_adaptive: bool, use_denoise: bool,
    upscale_factor: f32, denoiser_is_dlss: bool, aa_samples: i32,
    adaptive_threshold: f32, adaptive_min_samples: i32,
    use_sample_subset: bool, subset_offset: i32, subset_length: i32)
    -> AdaptiveSampling {
    let mut a = AdaptiveSampling { use_adaptive, ..Default::default() };
    if use_denoise && (upscale_factor != 1.0 || denoiser_is_dlss) {
        a.use_adaptive = false;
    }
    if !a.use_adaptive { return a; }
    let clamped = aa_samples.min(MAX_SAMPLES);
    a.threshold = if clamped > 0 && adaptive_threshold == 0.0 {
        0.001f32.max(1.0 / aa_samples as f32)
    } else { adaptive_threshold };
    if use_sample_subset && clamped > 0 {
        let subset = ((subset_offset + subset_length).min(clamped)
            - subset_offset).max(0);
        a.threshold *= (subset as f32 / clamped as f32).sqrt();
    }
    a.min_samples = if a.threshold > 0.0 && adaptive_min_samples == 0 {
        let m = (16.0 / a.threshold.powf(0.3)).ceil() as i32;
        4.max(m)
    } else { 4.max(adaptive_min_samples) };
    a.threshold *= 5.0;
    a.adaptive_step = 16;
    a
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DenoiseParams {
    pub use_denoise: bool, pub denoiser_type: i32, pub use_gpu: bool,
    pub start_sample: i32, pub passes: i32, pub prefilter: i32,
    pub quality: i32, pub upscale_factor: f32,
}
pub fn get_denoise_params(mut d: DenoiseParams, has_shadow_catcher: bool)
    -> DenoiseParams {
    if has_shadow_catcher { d.upscale_factor = 1.0; }
    d
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GuidingParams {
    pub use_guiding: bool, pub use_surface_guiding: bool,
    pub use_volume_guiding: bool, pub distribution_type: i32,
    pub training_samples: i32, pub deterministic: bool,
    pub sampling_type: i32, pub roughness_threshold: f32,
}
#[allow(clippy::too_many_arguments)]
pub fn get_guiding_params(use_guiding: bool, device_has_guiding: bool,
    use_surface: bool, surface_prob: f32, use_volume: bool,
    volume_prob: f32, distribution_type: i32, training_samples: i32,
    deterministic: bool, sampling_type: i32, roughness_threshold: f32)
    -> GuidingParams {
    let use_ = use_guiding && device_has_guiding;
    let surf = use_ && use_surface && surface_prob > 0.0;
    let vol = use_ && use_volume && volume_prob > 0.0;
    GuidingParams { use_guiding: surf || vol, use_surface_guiding: surf,
        use_volume_guiding: vol, distribution_type, training_samples,
        deterministic, sampling_type,
        roughness_threshold: roughness_threshold * roughness_threshold }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn halton_sequence() {
        let mut h = HaltonSequence::new();
        let (x, y) = h.next();
        assert!((x - 0.0).abs() < 1e-6); // 1/2 - 0.5
        assert!((y - (1.0/3.0 - 0.5)).abs() < 1e-6);
        let (x2, _) = h.next();
        assert!((x2 - (0.25 - 0.5)).abs() < 1e-6);
    }
    #[test] fn packing() {
        let p = IntegratorParams { aa_samples: 128, ..Default::default() };
        let s = SceneFacts { film_exposure: 1.0, ..Default::default() };
        let mut j = HaltonSequence::new(); let mut f = 0;
        let k = device_update(&p, &s, &mut j, &mut f);
        assert_eq!(k.max_bounce, 8);
        assert_eq!(k.transparent_max_bounce, 7);
        assert_eq!(k.sample_clamp_indirect, 30.0);
        assert_eq!(k.pixel_jitter.0, f32::MAX);
    }
    #[test] fn adaptive_auto() {
        let a = get_adaptive_sampling(true, false, 1.0, false, 128, 0.01, 0,
                                      false, 0, MAX_SAMPLES);
        assert!((a.threshold - 0.05).abs() < 1e-6);
        assert_eq!(a.adaptive_step, 16);
        assert!(a.min_samples >= 4);
    }
}
