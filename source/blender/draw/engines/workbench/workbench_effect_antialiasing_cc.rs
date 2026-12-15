//! Port of upstream Blender `source/blender/draw/engines/workbench/workbench_effect_antialiasing.cc` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/workbench_effect_antialiasing.cc";
pub const ORIGINAL_LINES: u32 = 333;
pub const STATUS: &str = "written-partial: SMAA LUT upload and GPU TAA/SMAA submissions recorded as plans; jitter seed distribution is Halton stand-in for BLI_jitter_init";

//! Anti-aliasing: TAA accumulation (jittered samples, Blackman-Harris
//! weights) with SMAA on top, fading out as TAA samples accumulate.

pub const TAA_SAMPLE_COUNTS: [usize; 5] = [5, 8, 11, 16, 32];
pub const FILTER_WIDTH: f32 = 2.0;

/// Deterministic low-discrepancy seed points in [-0.5, 0.5)^2.
fn seed_samples(n: usize) -> Vec<[f32; 2]> {
    fn halton(mut i: u32, base: u32) -> f32 {
        let (mut f, mut r) = (1.0f32, 0.0f32);
        while i > 0 { f /= base as f32; r += f * (i % base) as f32; i /= base; }
        r
    }
    (1..=n as u32).map(|i| [halton(i, 2) - 0.5, halton(i, 3) - 0.5]).collect()
}

/// Recenter so the closest sample is the origin, wrap into [-1, 1], move the
/// center sample first, then greedily order by farthest-from-previous.
pub fn init_samples(samples: &mut [[f32; 2]]) {
    if samples.is_empty() { return; }
    let mut closest = 0usize;
    let mut closest_d2 = 1.0f32;
    for (i, s) in samples.iter().enumerate() {
        let d2 = s[0] * s[0] + s[1] * s[1];
        if d2 < closest_d2 { closest_d2 = d2; closest = i; }
    }
    let c = samples[closest];
    for s in samples.iter_mut() {
        *s = [((s[0] - c[0] + 0.5).rem_euclid(1.0)) * 2.0 - 1.0,
              ((s[1] - c[1] + 0.5).rem_euclid(1.0)) * 2.0 - 1.0];
    }
    samples.swap(0, closest);
    for i in 0..samples.len().saturating_sub(2) {
        let (mut best_d2, mut best) = (0.0f32, i);
        for j in i + 1..samples.len() {
            let d = [samples[i][0] - samples[j][0], samples[i][1] - samples[j][1]];
            let d2 = d[0] * d[0] + d[1] * d[1];
            if d2 > best_d2 { best_d2 = d2; best = j; }
        }
        samples.swap(i + 1, best);
    }
}

#[derive(Clone, Debug)]
pub struct TaaSamples { pub sets: [Vec<[f32; 2]>; 5] }
impl TaaSamples {
    pub fn new() -> Self {
        let sets = TAA_SAMPLE_COUNTS.map(|n| { let mut s = seed_samples(n); init_samples(&mut s); s });
        Self { sets }
    }
    /// Unknown counts fall back to the 5-sample set, as upstream.
    pub fn offset(&self, samples_len: i32, sample: i32) -> [f32; 2] {
        let set = match samples_len { 8 => &self.sets[1], 11 => &self.sets[2],
                                      16 => &self.sets[3], 32 => &self.sets[4],
                                      _ => &self.sets[0] };
        set[(sample.max(0) as usize) % set.len()]
    }
}
impl Default for TaaSamples { fn default() -> Self { Self::new() } }

pub fn filter_blackman_harris(x: f32, width: f32) -> f32 {
    if x > width * 0.5 { return 0.0; }
    let x = 2.0 * std::f32::consts::PI * (x / width + 0.5).clamp(0.0, 1.0);
    0.35875 - 0.48829 * x.cos() + 0.14128 * (2.0 * x).cos() - 0.01168 * (3.0 * x).cos()
}

/// 3x3 neighborhood weights for a jitter offset; returns (weights, sum).
pub fn setup_taa_weights(offset: [f32; 2]) -> ([f32; 9], f32) {
    let (mut weights, mut sum, mut i) = ([0.0f32; 9], 0.0f32, 0usize);
    for x in -1..=1 { for y in -1..=1 {
        let co = [x as f32 - offset[0], y as f32 - offset[1]];
        let w = filter_blackman_harris((co[0] * co[0] + co[1] * co[1]).sqrt(), FILTER_WIDTH);
        weights[i] = w; sum += w; i += 1;
    } }
    (weights, sum)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AaSyncPlan {
    pub overlay_depth: bool,       // always synced, stencil-equal in-front
    pub free_accumulation: bool,   // when disabled
    pub smaa_viewport_metrics: [f32; 4],
    pub smaa_mix_factor: f32,
    pub taa_blend_add: bool,       // sample > 0
    pub passes: Vec<&'static str>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AaDrawPlan {
    pub overlay_depth_submit: bool,
    pub save_sample0_depth: bool,
    pub restore_sample0_depth: bool,
    pub accumulate: bool,
    pub smaa_edge_and_weight: bool,
    pub smaa_resolve: bool,
}

#[derive(Clone, Debug)]
pub struct AntiAliasingPass {
    pub enabled: bool,
    pub weight_accum: f32,
    pub weights: [f32; 9],
    pub weights_sum: f32,
    pub smaa_mix_factor: f32,
    pub smaa_search_uploaded: bool, // ctor uploads search/area LUTs
    pub smaa_area_uploaded: bool,
}
impl Default for AntiAliasingPass {
    fn default() -> Self { Self { enabled: false, weight_accum: 0.0, weights: [0.0; 9],
        weights_sum: 0.0, smaa_mix_factor: 0.0,
        smaa_search_uploaded: true, smaa_area_uploaded: true } }
}

impl AntiAliasingPass {
    pub fn init(&mut self, draw_aa: bool) { self.enabled = draw_aa; }

    pub fn sync(&mut self, resolution: [i32; 2], sample: i32) -> AaSyncPlan {
        let mut plan = AaSyncPlan { overlay_depth: true, ..Default::default() };
        if !self.enabled { plan.free_accumulation = true; return plan; }
        plan.smaa_viewport_metrics = [1.0 / resolution[0] as f32, 1.0 / resolution[1] as f32,
                                      resolution[0] as f32, resolution[1] as f32];
        self.smaa_mix_factor = 1.0 - (sample as f32 / 4.0).clamp(0.0, 1.0);
        plan.smaa_mix_factor = self.smaa_mix_factor;
        plan.taa_blend_add = sample != 0;
        plan.passes = vec!["TAA.Accumulation", "SMAA.EdgeDetect",
                           "SMAA.BlendWeights", "SMAA.Resolve"];
        plan
    }

    /// Jitter offset in NDC-ish units (offset / resolution per axis);
    /// `None` when disabled (view synced unjittered).
    pub fn setup_view(&mut self, samples: &TaaSamples, samples_len: i32, sample: i32,
                      resolution: [i32; 2]) -> Option<[f32; 2]> {
        if !self.enabled { return None; }
        let offset = samples.offset(samples_len, sample);
        let (w, sum) = setup_taa_weights(offset);
        self.weights = w; self.weights_sum = sum;
        Some([offset[0] / resolution[0] as f32, offset[1] / resolution[1] as f32])
    }

    pub fn draw(&mut self, sample: i32, samples_len: i32, depth_in_front_valid: bool,
                is_scene_render: bool, is_image_render: bool) -> AaDrawPlan {
        let mut plan = AaDrawPlan {
            overlay_depth_submit: depth_in_front_valid && sample == 0,
            ..Default::default() };
        if !self.enabled { return plan; }
        let last = sample + 1 == samples_len;
        if samples_len > 1 {
            if sample == 0 { plan.save_sample0_depth = true; }
            else if !is_scene_render || last { plan.restore_sample0_depth = true; }
        }
        let taa_finished = sample >= samples_len;
        if !taa_finished {
            if sample == 0 { self.weight_accum = 0.0; }
            plan.accumulate = true;
            self.weight_accum += self.weights_sum;
        }
        if !is_image_render || last || taa_finished {
            plan.smaa_edge_and_weight = self.smaa_mix_factor > 0.0;
            plan.smaa_resolve = true;
        }
        plan
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn samples_centered_first() {
        let s = TaaSamples::new();
        for set in &s.sets {
            assert!(set.iter().all(|p| p[0] >= -1.0 && p[0] <= 1.0));
        }
        assert_eq!(s.offset(7, 0), s.sets[0][0]); // fallback to x5
    }
    #[test] fn weights_and_mix() {
        let (w, sum) = setup_taa_weights([0.0, 0.0]);
        assert!(sum > 0.0 && w.iter().all(|v| *v >= 0.0));
        assert_eq!(filter_blackman_harris(2.0, 2.0), 0.0);
        let mut aa = AntiAliasingPass::default();
        aa.init(true);
        assert_eq!(aa.sync([100, 50], 2).smaa_mix_factor, 0.5);
        assert_eq!(aa.sync([100, 50], 9).smaa_mix_factor, 0.0);
    }
    #[test] fn draw_flow() {
        let mut aa = AntiAliasingPass::default();
        aa.init(true); aa.weights_sum = 2.0; aa.smaa_mix_factor = 1.0;
        let p = aa.draw(0, 8, true, false, false);
        assert!(p.overlay_depth_submit && p.save_sample0_depth && p.accumulate);
        assert_eq!(aa.weight_accum, 2.0);
        let p = aa.draw(8, 8, false, false, true);
        assert!(!p.accumulate && p.smaa_resolve);
    }
}
