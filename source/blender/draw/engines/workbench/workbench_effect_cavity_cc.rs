//! Port of upstream Blender `source/blender/draw/engines/workbench/workbench_effect_cavity.cc` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/workbench_effect_cavity.cc";
pub const ORIGINAL_LINES: u32 = 96;
pub const STATUS: &str = "written-partial: GPU resolve-pass binding recorded as plan; jitter texture upload omitted";

//! Cavity effect: SSAO + curvature parameters for the opaque resolve pass.
//! Only opaque surfaces are affected. Sample-disk generation is real math;
//! buffer/texture uploads are recorded in the returned plan.

pub const MAX_SAMPLES: usize = 512;
pub const CAVITY_JITTER_SCALE: f32 = 1.0 / 64.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CavityWorldParams {
    pub sample_start: i32,
    pub sample_end: i32,
    pub sample_count_inv: f32,
    pub jitter_scale: f32,
    pub valley_factor: f32,
    pub ridge_factor: f32,
    pub attenuation: f32,
    pub distance: f32,
    pub curvature_ridge: f32,
    pub curvature_valley: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CavitySceneInput {
    pub draw_cavity: bool,
    pub draw_curvature: bool,
    pub ssao_samples: i32,
    pub samples_len: i32,
    pub sample: i32,
    pub cavity_valley_factor: f32,
    pub cavity_ridge_factor: f32,
    pub ssao_attenuation: f32,
    pub ssao_distance: f32,
    pub curvature_ridge_factor: f32,
    pub curvature_valley_factor: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CavityPlan {
    pub reload_samples: bool,
    pub reload_jitter: bool,
    pub bind_samples_ubo: bool,
    pub bind_jitter_texture: bool, // repeat/repeat, default filtering
    pub bind_object_id_texture: bool,
}

#[derive(Clone, Debug)]
pub struct CavityEffect {
    pub cavity_enabled: bool,
    pub curvature_enabled: bool,
    pub sample: i32,
    pub sample_count: i32,
    pub samples: Vec<[f32; 4]>, // xyz used, w padding (float4 UBO entries)
}
impl Default for CavityEffect {
    fn default() -> Self { Self { cavity_enabled: false, curvature_enabled: false,
                                  sample: 0, sample_count: 0, samples: Vec::new() } }
}

/// Radical-inverse (Hammersley 1D) sequence value for index `i`.
pub fn hammersley_1d(i: u32) -> f64 {
    let mut bits = i.reverse_bits();
    let mut v = 0.0f64;
    let mut denom = 0.5f64;
    while bits != 0 {
        if bits & 1 != 0 { v += denom; }
        bits >>= 1;
        denom *= 0.5;
    }
    v
}

impl CavityEffect {
    pub fn init(&mut self, input: &CavitySceneInput) -> (CavityWorldParams, CavityPlan) {
        self.cavity_enabled = input.draw_cavity;
        self.curvature_enabled = input.draw_curvature;
        let ssao = input.ssao_samples.max(1);
        let sample_count = (input.samples_len * ssao).min(MAX_SAMPLES as i32);
        let max_iter = (sample_count / ssao).max(1);
        self.sample = input.sample.rem_euclid(max_iter);
        let start = ssao * self.sample;
        let end = ssao * (self.sample + 1);
        let params = CavityWorldParams {
            sample_start: start, sample_end: end,
            sample_count_inv: 1.0 / (end - start) as f32,
            jitter_scale: CAVITY_JITTER_SCALE,
            valley_factor: input.cavity_valley_factor,
            ridge_factor: input.cavity_ridge_factor,
            attenuation: input.ssao_attenuation,
            distance: input.ssao_distance,
            curvature_ridge: 0.5 / (input.curvature_ridge_factor.powi(2)).max(1e-4),
            curvature_valley: 0.7 / (input.curvature_valley_factor.powi(2)).max(1e-4),
        };
        let mut plan = CavityPlan::default();
        if self.cavity_enabled && self.sample_count != sample_count {
            self.sample_count = sample_count;
            self.load_samples_buf(ssao);
            plan.reload_samples = true;
            plan.reload_jitter = true;
        }
        (params, plan)
    }

    /// Hammersley disk samples; radius biased toward the disk center.
    pub fn load_samples_buf(&mut self, ssao_samples: i32) {
        let inv = 1.0 / ssao_samples as f32;
        self.samples = (0..self.sample_count).map(|i| {
            let it_add = (i / ssao_samples) as f32 * 0.499;
            let r = ((i as f32 + 0.5 + it_add) * inv).rem_euclid(1.0);
            let phi = hammersley_1d(i as u32) as f32 * 2.0 * std::f32::consts::PI + it_add;
            [phi.cos(), phi.sin(), r, 0.0]
        }).collect();
    }

    pub fn setup_resolve_pass(&self) -> CavityPlan {
        CavityPlan { bind_samples_ubo: self.cavity_enabled,
                     bind_jitter_texture: self.cavity_enabled,
                     bind_object_id_texture: self.curvature_enabled,
                     ..Default::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn params_and_samples() {
        let input = CavitySceneInput { draw_cavity: true, draw_curvature: true,
            ssao_samples: 16, samples_len: 8, sample: 3,
            curvature_ridge_factor: 1.0, curvature_valley_factor: 1.0, ..Default::default() };
        let mut fx = CavityEffect::default();
        let (p, plan) = fx.init(&input);
        assert_eq!((p.sample_start, p.sample_end), (48, 64));
        assert!((p.sample_count_inv - 1.0 / 16.0).abs() < 1e-6);
        assert_eq!(p.curvature_ridge, 0.5);
        assert!(plan.reload_samples && fx.samples.len() == 128);
        assert!(fx.samples.iter().all(|s| s[2] >= 0.0 && s[2] < 1.0));
    }
    #[test] fn sample_count_capped() {
        let input = CavitySceneInput { draw_cavity: true, ssao_samples: 64,
            samples_len: 32, ..Default::default() };
        let mut fx = CavityEffect::default();
        fx.init(&input);
        assert_eq!(fx.sample_count, MAX_SAMPLES as i32);
    }
}
