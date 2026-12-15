//! Deriche coefficient design.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/intern/deriche_gaussian_coefficients.cc";
pub const ORIGINAL_LINES: u32 = 327;
pub const STATUS: &str = "written";

pub fn hash_combine(seed: u64, value: u64) -> u64 {
    let mut h = seed ^ value.wrapping_add(0x9e37_79b9_7f4a_7c15);
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^ (h >> 31)
}
pub fn hash_f32(v: f32) -> u64 { hash_combine(0, v.to_bits() as u64) }
pub fn hash_str(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Context { pub use_gpu: bool, pub frame_number: i32, pub render_percentage: f32 }
impl Default for Context {
    fn default() -> Self { Self { use_gpu: false, frame_number: 1, render_percentage: 100.0 } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResultPrecision { Half, Full }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Domain { pub data_size: [i32; 2], pub display_size: [i32; 2], pub data_offset: [i32; 2] }
impl Domain {
    pub fn new(size: [i32; 2]) -> Self { Self { data_size: size, display_size: size, data_offset: [0, 0] } }
    pub fn transposed(self) -> Self {
        Self { data_size: [self.data_size[1], self.data_size[0]],
               display_size: [self.display_size[1], self.display_size[0]],
               data_offset: [self.data_offset[1], self.data_offset[0]] }
    }
}
pub trait CachedResourceContainer { fn reset(&mut self); }

#[derive(Clone, Debug, PartialEq)]
pub struct DericheGaussianCoefficientsKey {
    pub sigma: f32,
}
impl DericheGaussianCoefficientsKey {
    pub fn new(sigma: f32) -> Self { Self { sigma } }
    pub fn hash(&self) -> u64 {
        let mut h = 0u64;
        h = hash_combine(h, hash_f32(self.sigma));
        h
    }
}
impl Eq for DericheGaussianCoefficientsKey {}
impl std::hash::Hash for DericheGaussianCoefficientsKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { state.write_u64(DericheGaussianCoefficientsKey::hash(self)); }
}

const A0: f64 = 1.6797292232361107;
const A1: f64 = 3.7348298269103580;
const B0: f64 = 1.7831906544515104;
const B1: f64 = 1.7228297663338028;
const C0: f64 = -0.6802783501806897;
const C1: f64 = -0.2598300478959625;
const W0: f64 = 0.6318113174569493;
const W1: f64 = 1.9969276832487770;
pub fn compute_numerator_0() -> f64 { A0 + C0 }
pub fn compute_numerator_1(sigma: f32) -> f64 {
    let s = sigma as f64;
    (-B1 / s).exp() * (C1 * (W1 / s).sin() - (C0 + 2.0 * A0) * (W1 / s).cos())
        + (-B0 / s).exp() * (A1 * (W0 / s).sin() - (2.0 * C0 + A0) * (W0 / s).cos())
}
pub fn compute_numerator_2(sigma: f32) -> f64 {
    let s = sigma as f64;
    2.0 * (-(B0 / s) - (B1 / s)).exp()
        * ((A0 + C0) * (W1 / s).cos() * (W0 / s).cos()
           - (W1 / s).cos() * A1 * (W0 / s).sin()
           - (W0 / s).cos() * C1 * (W1 / s).sin())
        + C0 * (-2.0 * (B0 / s)).exp() + A0 * (-2.0 * (B1 / s)).exp()
}
pub fn compute_numerator_3(sigma: f32) -> f64 {
    let s = sigma as f64;
    (-(B1 / s) - 2.0 * (B0 / s)).exp() * (C1 * (W1 / s).sin() - (W1 / s).cos() * C0)
        + (-(B0 / s) - 2.0 * (B1 / s)).exp() * (A1 * (W0 / s).sin() - (W0 / s).cos() * A0)
}
pub fn compute_numerator(sigma: f32) -> [f64; 4] {
    [compute_numerator_0(), compute_numerator_1(sigma),
     compute_numerator_2(sigma), compute_numerator_3(sigma)]
}
pub fn compute_denominator_1(sigma: f32) -> f64 {
    let s = sigma as f64;
    -2.0 * (-(B0 / s)).exp() * (W0 / s).cos() - 2.0 * (-(B1 / s)).exp() * (W1 / s).cos()
}
pub fn compute_denominator_2(sigma: f32) -> f64 {
    let s = sigma as f64;
    4.0 * (W1 / s).cos() * (W0 / s).cos() * (-(B0 / s) - (B1 / s)).exp()
        + (-2.0 * (B1 / s)).exp() + (-2.0 * (B0 / s)).exp()
}
pub fn compute_denominator_3(sigma: f32) -> f64 {
    let s = sigma as f64;
    -2.0 * (W0 / s).cos() * (-(B0 / s) - 2.0 * (B1 / s)).exp()
        - 2.0 * (W1 / s).cos() * (-(B1 / s) - 2.0 * (B0 / s)).exp()
}
pub fn compute_denominator_4(sigma: f32) -> f64 {
    let s = sigma as f64;
    (-2.0 * (B0 / s) - 2.0 * (B1 / s)).exp()
}
pub fn compute_denominator(sigma: f32) -> [f64; 4] {
    [compute_denominator_1(sigma), compute_denominator_2(sigma),
     compute_denominator_3(sigma), compute_denominator_4(sigma)]
}
pub fn compute_normalization_scale(causal: &[f64; 4], feedback: &[f64; 4]) -> f64 {
    2.0 * (causal.iter().sum::<f64>() / (1.0 + feedback.iter().sum::<f64>())) - causal[0]
}
pub fn compute_non_causal_feedforward_coefficients(causal: &[f64; 4], feedback: &[f64; 4])
    -> [f64; 4] {
    [causal[1] - feedback[0] * causal[0], causal[2] - feedback[1] * causal[0],
     causal[3] - feedback[2] * causal[0], -feedback[3] * causal[0]]
}
pub fn compute_boundary_coefficient(feedforward: &[f64; 4], feedback: &[f64; 4]) -> f64 {
    feedforward.iter().sum::<f64>() / (1.0 + feedback.iter().sum::<f64>())
}
#[derive(Clone, Debug)]
pub struct DericheGaussianCoefficients {
    pub needed: bool,
    feedback: [f64; 4], causal_feedforward: [f64; 4], non_causal_feedforward: [f64; 4],
    causal_boundary: f64, non_causal_boundary: f64,
}
impl DericheGaussianCoefficients {
    pub fn new(_context: &Context, sigma: f32) -> Self {
        let mut causal = compute_numerator(sigma);
        let feedback = compute_denominator(sigma);
        let scale = compute_normalization_scale(&causal, &feedback);
        for v in &mut causal { *v /= scale; }
        let non_causal = compute_non_causal_feedforward_coefficients(&causal, &feedback);
        Self { needed: true, feedback, causal_feedforward: causal,
               non_causal_feedforward: non_causal,
               causal_boundary: compute_boundary_coefficient(&causal, &feedback),
               non_causal_boundary: compute_boundary_coefficient(&non_causal, &feedback) }
    }
    pub fn feedback_coefficients(&self) -> &[f64; 4] { &self.feedback }
    pub fn causal_feedforward_coefficients(&self) -> &[f64; 4] { &self.causal_feedforward }
    pub fn non_causal_feedforward_coefficients(&self) -> &[f64; 4] { &self.non_causal_feedforward }
    pub fn causal_boundary_coefficient(&self) -> f64 { self.causal_boundary }
    pub fn non_causal_boundary_coefficient(&self) -> f64 { self.non_causal_boundary }
    /// Apply the recursive filter to one line (causal + non-causal passes).
    pub fn filter_line(&self, line: &[f64]) -> Vec<f64> {
        let run = |input: &[f64], ff: &[f64; 4], boundary: f64, reverse: bool| -> Vec<f64> {
            let n = input.len();
            let mut out = vec![0.0; n];
            if n == 0 { return out; }
            let order: Vec<usize> = if reverse { (0..n).rev().collect() } else { (0..n).collect() };
            let first = input[order[0]];
            let mut prev_out = [first * boundary; 4];
            let mut prev_in = [first; 4];
            for (step, &i) in order.iter().enumerate() {
                let x = input[i];
                let mut y = ff[0] * x;
                for k in 1..4 { y += ff[k] * prev_in[k - 1]; }
                for k in 0..4 { y -= self.feedback[k] * prev_out[k]; }
                out[i] = y;
                prev_out = [y, prev_out[0], prev_out[1], prev_out[2]];
                prev_in = [x, prev_in[0], prev_in[1], prev_in[2]];
                let _ = step;
            }
            out
        };
        let causal = run(line, &self.causal_feedforward, self.causal_boundary, false);
        let non_causal = run(line, &self.non_causal_feedforward, self.non_causal_boundary, true);
        causal.iter().zip(non_causal).map(|(a, b)| a + b).collect()
    }
}

#[derive(Default)]
pub struct DericheGaussianCoefficientsContainer { map: std::collections::HashMap<DericheGaussianCoefficientsKey, DericheGaussianCoefficients> }
impl DericheGaussianCoefficientsContainer {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn get(&mut self, context: &Context, sigma: f32) -> &mut DericheGaussianCoefficients {
        let key = DericheGaussianCoefficientsKey::new(sigma);
        let entry = self.map.entry(key).or_insert_with(|| DericheGaussianCoefficients::new(context, sigma));
        entry.needed = true;
        entry
    }
}
impl CachedResourceContainer for DericheGaussianCoefficientsContainer {
    fn reset(&mut self) {
        self.map.retain(|_, v| v.needed);
        for v in self.map.values_mut() { v.needed = false; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn constant_line_preserved() {
        let c = DericheGaussianCoefficients::new(&Context::default(), 2.0);
        let out = c.filter_line(&vec![1.0; 64]);
        assert!((out[32] - 1.0).abs() < 0.02, "got {}", out[32]);
    }
    #[test] fn impulse_decays() {
        let c = DericheGaussianCoefficients::new(&Context::default(), 1.0);
        let mut line = vec![0.0; 33]; line[16] = 1.0;
        let out = c.filter_line(&line);
        assert!(out[16] > out[20] && out[20] > 0.0);
    }
}
