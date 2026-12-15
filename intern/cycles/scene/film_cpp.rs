//! Rust mirror of upstream `intern/cycles/scene/film.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/film.cpp";
pub const ORIGINAL_LINES: u32 = 844;
pub const STATUS: &str = "written-partial: kernel pass-offset assignment and denoiser feature flags as plan records";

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

pub fn filter_func_box(_v: f32, _width: f32) -> f32 { 1.0 }
pub fn filter_func_gaussian(v: f32, width: f32) -> f32 {
    let v = v * 6.0 / width;
    (-2.0 * v * v).exp()
}
pub fn filter_func_blackman_harris(v: f32, width: f32) -> f32 {
    let v = std::f32::consts::TAU * (v / width + 0.5);
    0.35875 - 0.48829 * v.cos() + 0.14128 * (2.0 * v).cos() - 0.01168 * (3.0 * v).cos()
}
/// Inverted-CDF importance table over [0, width/2], mirrored symmetric.
pub fn filter_table(ty: FilterType, width_in: f32) -> Vec<f32> {
    let (func, width): (fn(f32, f32) -> f32, f32) = match ty {
        FilterType::Box => (filter_func_box, width_in),
        FilterType::Gaussian => (filter_func_gaussian, width_in * 3.0),
        FilterType::BlackmanHarris => (filter_func_blackman_harris, width_in * 2.0),
    };
    let n = FILTER_TABLE_SIZE;
    let half = width * 0.5;
    let mut cdf = vec![0.0f32; n + 1];
    for i in 0..n {
        let x = half * (i as f32 + 0.5) / n as f32;
        cdf[i + 1] = cdf[i] + func(x, width).max(0.0);
    }
    let total = cdf[n].max(1e-20);
    (0..n).map(|i| {
        let target = total * (i as f32 + 0.5) / n as f32;
        let mut lo = 0usize;
        while lo < n && cdf[lo + 1] < target { lo += 1; }
        half * lo as f32 / n as f32
    }).collect()
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KernelFilm {
    pub exposure: f32, pub pass_alpha_threshold: f32, pub pass_flag: u32,
    pub denoising_pass_flag: u32, pub light_pass_flag: u32, pub pass_stride: i32,
    pub use_approximate_shadow_catcher: bool, pub mist_start: f32, pub mist_inv_depth: f32,
    pub mist_falloff: f32, pub filter_table_offset: i64,
    pub pass_offsets: Vec<(PassType, i32)>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FilmUpdateContext {
    pub use_denoise: bool, pub denoiser_passes: u32, pub use_baking: bool,
    pub bake_use_seed: bool, pub use_shadow_catcher: bool, pub volume_guiding: bool,
}
pub const DENOISER_PASS_ALBEDO: u32 = 1 << 0;
pub const DENOISER_PASS_SPECULAR_ALBEDO: u32 = 1 << 1;
pub const DENOISER_PASS_NORMAL: u32 = 1 << 2;
pub const DENOISER_PASS_ROUGHNESS: u32 = 1 << 3;
pub const DENOISER_PASS_DEPTH: u32 = 1 << 4;
pub const DENOISER_PASS_BACKWARD_MOTION: u32 = 1 << 5;
pub const DENOISER_PASS_SPECULAR_MOTION: u32 = 1 << 6;
impl Film {
    pub fn new() -> Self { Self::default() }
    pub fn add_default(passes: &mut Vec<Pass>) { passes.push(Pass::new(PassType::Combined)); }
    pub fn device_free(&mut self) { self.filter_table_offset = TABLE_OFFSET_INVALID; }
    pub fn device_update(&mut self, passes: &[Pass]) -> Option<KernelFilm> {
        if !self.modified { return None; }
        self.device_free();
        let mut stride = 0i32;
        let mut offsets = Vec::new();
        let mut flag = 0u32;
        for p in passes {
            offsets.push((p.pass_type, stride));
            stride += p.components;
            flag |= pass_mask(p.pass_type);
        }
        self.modified = false;
        Some(KernelFilm { exposure: self.exposure,
            pass_alpha_threshold: self.pass_alpha_threshold, pass_flag: flag,
            denoising_pass_flag: (self.denoising_pass_follow_reflections as u32)
                | ((self.denoising_pass_use_albedo_roughness_weighting as u32) << 1),
            light_pass_flag: flag & ((1u32 << 31) - 1), pass_stride: stride,
            use_approximate_shadow_catcher: self.use_approximate_shadow_catcher,
            mist_start: self.mist_start,
            mist_inv_depth: if self.mist_depth != 0.0 { 1.0 / self.mist_depth } else { 0.0 },
            mist_falloff: self.mist_falloff, filter_table_offset: self.filter_table_offset,
            pass_offsets: offsets })
    }
    pub fn get_aov_offset(&self, passes: &[Pass], name: &str) -> (i32, bool) {
        let mut offset = 0i32;
        let mut found = (PASS_UNUSED, false);
        for p in passes {
            if p.name == name {
                if p.pass_type == PassType::AovValue { found = (offset, false); }
                else if p.pass_type == PassType::AovColor { found = (offset, true); }
            }
            offset += p.components;
        }
        found
    }
    pub fn update_lightgroups(&self, passes: &[Pass],
                              current: &std::collections::BTreeMap<String, i32>)
        -> Option<std::collections::BTreeMap<String, i32>> {
        let mut groups = std::collections::BTreeMap::new();
        let mut i = 0;
        for p in passes {
            if !p.lightgroup.is_empty() && !groups.contains_key(&p.lightgroup) {
                groups.insert(p.lightgroup.clone(), i);
                i += 1;
            }
        }
        if &groups != current { Some(groups) } else { None }
    }
    fn add_auto_pass(passes: &mut Vec<Pass>, ty: PassType, mode: PassMode, name: Option<&str>) {
        if passes.iter().any(|p| p.pass_type == ty && p.mode == mode && !p.is_auto) { return; }
        let mut p = Pass::new(ty);
        p.mode = mode;
        p.is_auto = true;
        if let Some(n) = name { p.name = n.to_string(); }
        passes.push(p);
    }
    fn remove_auto_passes(passes: &mut Vec<Pass>) { passes.retain(|p| !p.is_auto); }
    pub fn update_passes(&mut self, passes: &mut Vec<Pass>, ctx: FilmUpdateContext)
        -> (bool, bool, bool) {
        Self::remove_auto_passes(passes);
        Self::add_auto_pass(passes, self.display_pass, PassMode::Noisy, None);
        if self.display_pass != PassType::Combined {
            Self::add_auto_pass(passes, PassType::Combined, PassMode::Noisy, None);
            Self::add_auto_pass(passes, PassType::SampleCount, PassMode::Noisy, None);
            Self::add_auto_pass(passes, PassType::AdaptiveAuxBuffer, PassMode::Noisy, None);
        }
        if ctx.use_denoise {
            for (bit, ty) in [(DENOISER_PASS_ALBEDO, PassType::DenoisingAlbedo),
                              (DENOISER_PASS_SPECULAR_ALBEDO, PassType::DenoisingSpecularAlbedo),
                              (DENOISER_PASS_NORMAL, PassType::DenoisingNormal),
                              (DENOISER_PASS_ROUGHNESS, PassType::DenoisingRoughness),
                              (DENOISER_PASS_DEPTH, PassType::DenoisingDepth),
                              (DENOISER_PASS_BACKWARD_MOTION, PassType::DenoisingBackwardMotion),
                              (DENOISER_PASS_SPECULAR_MOTION, PassType::DenoisingSpecularMotion)] {
                if ctx.denoiser_passes & bit != 0 {
                    Self::add_auto_pass(passes, ty, PassMode::Noisy, None);
                }
            }
        }
        if self.use_approximate_shadow_catcher || ctx.use_shadow_catcher {
            Self::add_auto_pass(passes, PassType::ShadowCatcher, PassMode::Noisy, None);
            Self::add_auto_pass(passes, PassType::ShadowCatcherSampleCount, PassMode::Noisy, None);
            if self.use_approximate_shadow_catcher {
                Self::add_auto_pass(passes, PassType::ShadowCatcherMatte, PassMode::Noisy, None);
                Self::add_auto_pass(passes, PassType::Background, PassMode::Noisy, None);
            }
        }
        let snapshot: Vec<Pass> = passes.clone();
        for p in &snapshot {
            for ty in [p.divide_type, p.direct_type, p.indirect_type] {
                if ty != PassType::None {
                    Self::add_auto_pass(passes, ty, PassMode::Noisy, None);
                }
            }
            if p.support_denoise && ctx.use_denoise {
                Self::add_auto_pass(passes, p.pass_type, PassMode::Denoised, None);
            }
        }
        if ctx.use_baking {
            Self::add_auto_pass(passes, PassType::BakePrimitive, PassMode::Noisy, Some("BakePrimitive"));
            Self::add_auto_pass(passes, PassType::BakeDifferential, PassMode::Noisy, Some("BakeDifferential"));
            if ctx.bake_use_seed {
                Self::add_auto_pass(passes, PassType::BakeSeed, PassMode::Noisy, Some("BakeSeed"));
            }
        }
        if self.use_sample_count
            && !passes.iter().any(|p| p.pass_type == PassType::SampleCount) {
            Self::add_auto_pass(passes, PassType::SampleCount, PassMode::Noisy, None);
        }
        if ctx.volume_guiding {
            Self::add_auto_pass(passes, PassType::VolumeScatter, PassMode::Noisy, None);
            Self::add_auto_pass(passes, PassType::VolumeScatter, PassMode::Denoised, Some("Volume Scatter"));
            Self::add_auto_pass(passes, PassType::VolumeTransmit, PassMode::Noisy, None);
            Self::add_auto_pass(passes, PassType::VolumeTransmit, PassMode::Denoised, Some("Volume Transmit"));
            if !passes.iter().any(|p| p.pass_type == PassType::SampleCount) {
                Self::add_auto_pass(passes, PassType::SampleCount, PassMode::Noisy, None);
            }
            if !passes.iter().any(|p| p.pass_type == PassType::VolumeMajorant) {
                Self::add_auto_pass(passes, PassType::VolumeMajorant, PassMode::Noisy, Some("Volume Majorant"));
            }
            Self::add_auto_pass(passes, PassType::VolumeMajorantSampleCount, PassMode::Noisy, None);
        }
        self.finalize_passes(passes, ctx.use_denoise);
        let have_uv = passes.iter().any(|p| p.pass_type == PassType::Uv);
        let have_motion = passes.iter().any(|p| matches!(p.pass_type,
            PassType::Motion | PassType::DenoisingBackwardMotion | PassType::DenoisingSpecularMotion));
        let have_ao = passes.iter().any(|p| p.pass_type == PassType::Ao);
        let changed = (have_uv != self.prev_have_uv_pass,
                       have_motion != self.prev_have_motion_pass,
                       have_ao != self.prev_have_ao_pass);
        self.prev_have_uv_pass = have_uv;
        self.prev_have_motion_pass = have_motion;
        self.prev_have_ao_pass = have_ao;
        changed
    }
    fn finalize_passes(&self, passes: &mut Vec<Pass>, use_denoise: bool) {
        if !use_denoise {
            passes.retain(|p| !(p.mode == PassMode::Denoised
                && !matches!(p.pass_type, PassType::VolumeScatter | PassType::VolumeTransmit)));
        }
        // Non-lightgroup passes first within equal component counts.
        passes.sort_by_key(|p| (p.components, !p.lightgroup.is_empty()));
    }
    pub fn get_kernel_features(&self, ctx: FilmUpdateContext) -> u64 {
        let mut f = 0u64;
        if ctx.use_denoise { f |= 1 << 0; }
        if self.cryptomatte_passes != CryptomatteType::None { f |= 1 << 1; }
        if ctx.volume_guiding { f |= 1 << 2; }
        if self.use_approximate_shadow_catcher { f |= 1 << 3; }
        f
    }
}
pub fn compare_pass_order(a: &Pass, b: &Pass) -> std::cmp::Ordering {
    a.components.cmp(&b.components)
        .then_with(|| (!a.lightgroup.is_empty()).cmp(&(!b.lightgroup.is_empty())))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn filters_and_passes() {
        assert_eq!(filter_func_box(9.0, 1.0), 1.0);
        assert!((filter_func_gaussian(0.0, 1.0) - 1.0).abs() < 1e-6);
        assert_eq!(filter_table(FilterType::Gaussian, 1.5).len(), FILTER_TABLE_SIZE);
        let mut film = Film::new();
        film.display_pass = PassType::Depth;
        let mut passes = vec![Pass::new(PassType::Combined)];
        film.update_passes(&mut passes, FilmUpdateContext { use_denoise: true,
            denoiser_passes: DENOISER_PASS_ALBEDO, ..Default::default() });
        assert!(passes.iter().any(|p| p.pass_type == PassType::Depth));
        assert!(passes.iter().any(|p| p.pass_type == PassType::DenoisingAlbedo));
        let k = film.device_update(&passes).unwrap();
        assert!(k.pass_stride > 0);
    }
}
