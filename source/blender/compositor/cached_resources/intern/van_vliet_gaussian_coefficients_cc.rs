//! Van Vliet coefficient design.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/intern/van_vliet_gaussian_coefficients.cc";
pub const ORIGINAL_LINES: u32 = 556;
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
pub struct VanVlietGaussianCoefficientsKey {
    pub sigma: f32,
}
impl VanVlietGaussianCoefficientsKey {
    pub fn new(sigma: f32) -> Self { Self { sigma } }
    pub fn hash(&self) -> u64 {
        let mut h = 0u64;
        h = hash_combine(h, hash_f32(self.sigma));
        h
    }
}
impl Eq for VanVlietGaussianCoefficientsKey {}
impl std::hash::Hash for VanVlietGaussianCoefficientsKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { state.write_u64(VanVlietGaussianCoefficientsKey::hash(self)); }
}

/// Second-order section coefficients for one Van Vliet pole pair.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    pub causal_feedforward: [f64; 2],
    pub non_causal_feedforward: [f64; 2],
    pub feedback: [f64; 2],
    pub causal_boundary: f64,
    pub non_causal_boundary: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coefficients { pub first: Section, pub second: Section }
#[derive(Clone, Copy, Debug, Default)]
struct C64 { re: f64, im: f64 }
impl C64 {
    fn new(re: f64, im: f64) -> Self { Self { re, im } }
    fn polar(r: f64, theta: f64) -> Self { Self::new(r * theta.cos(), r * theta.sin()) }
    fn abs(self) -> f64 { self.re.hypot(self.im) }
    fn arg(self) -> f64 { self.im.atan2(self.re) }
    fn conj(self) -> Self { Self::new(self.re, -self.im) }
    fn norm(self) -> f64 { self.re * self.re + self.im * self.im }
    fn inv(self) -> Self { let n = self.norm(); Self::new(self.re / n, -self.im / n) }
    fn powi(self, n: i32) -> Self {
        let mut r = Self::new(1.0, 0.0);
        for _ in 0..n.abs() { r = r * self; }
        if n < 0 { r.inv() } else { r }
    }
}
impl std::ops::Add for C64 { type Output = Self;
    fn add(self, o: Self) -> Self { Self::new(self.re + o.re, self.im + o.im) } }
impl std::ops::Sub for C64 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self::new(self.re - o.re, self.im - o.im) } }
impl std::ops::Mul for C64 { type Output = Self;
    fn mul(self, o: Self) -> Self { Self::new(self.re*o.re - self.im*o.im, self.re*o.im + self.im*o.re) } }
impl std::ops::Div for C64 { type Output = Self;
    fn div(self, o: Self) -> Self { self * o.inv() } }
impl std::ops::Mul<f64> for C64 { type Output = Self;
    fn mul(self, s: f64) -> Self { Self::new(self.re * s, self.im * s) } }
impl std::ops::Div<f64> for C64 { type Output = Self;
    fn div(self, s: f64) -> Self { Self::new(self.re / s, self.im / s) } }

fn scaled_poles_variance(poles: &[C64; 4], scale: f64) -> f64 {
    let mut var = C64::default();
    for &pole in poles {
        let magnitude = pole.abs().powf(1.0 / scale);
        let phase = pole.arg() / scale;
        let m1 = C64::polar(magnitude, phase);
        let m2 = (C64::new(magnitude, 0.0) - C64::polar(1.0, phase)).powi(-2);
        var = var + m1 * m2 * 2.0;
    }
    var.re
}
fn scaled_poles_variance_derivative(poles: &[C64; 4], scale: f64) -> f64 {
    let mut deriv = C64::default();
    for &pole in poles {
        let magnitude = pole.abs().powf(1.0 / scale);
        let phase = pole.arg() / scale;
        let m1 = C64::polar(magnitude, phase);
        let m2 = C64::new(magnitude, 0.0) + C64::polar(1.0, phase);
        let m3 = C64::new(pole.abs().ln(), -pole.arg());
        let d1 = (C64::new(magnitude, 0.0) - C64::polar(1.0, phase)).powi(3);
        deriv = deriv + m1 * m2 * m3 / (d1 * (scale * scale));
    }
    deriv.re
}
fn find_scale_factor(poles: &[C64; 4], sigma: f64) -> f64 {
    let reference_variance = sigma * sigma;
    let mut scale = sigma / 2.0;
    for _ in 0..10 {
        let variance = scaled_poles_variance(poles, scale);
        if (reference_variance - variance).abs() < 1e-7 { return scale; }
        let derivative = scaled_poles_variance_derivative(poles, scale);
        if derivative == 0.0 { break; }
        scale -= (variance - reference_variance) / derivative;
    }
    scale
}
pub fn compute_coefficients(sigma: f32) -> Coefficients {
    let sigma = (sigma as f64).max(1e-4);
    let poles = [C64::new(1.12075, 1.27788), C64::new(1.12075, -1.27788),
                 C64::new(1.76952, 0.46611), C64::new(1.76952, -0.46611)];
    let scale = find_scale_factor(&poles, sigma);
    let mut non_causal = [C64::default(); 4];
    for (dst, &pole) in non_causal.iter_mut().zip(&poles) {
        *dst = C64::polar(pole.abs().powf(1.0 / scale), pole.arg() / scale);
    }
    let causal: [C64; 4] = non_causal.map(|p| p.inv());
    // Feedback coefficients from the non-causal poles.
    let mut gain = C64::new(1.0, 0.0);
    for &p in &non_causal { gain = gain / p; }
    let p = &non_causal;
    let b4 = gain;
    let b3 = gain * (p[0] + p[1] + p[2] + p[3]) * -1.0;
    let b2 = gain * (p[1]*p[0] + p[2]*p[0] + p[2]*p[1] + p[3]*p[0] + p[3]*p[1] + p[3]*p[2]);
    let b1 = gain * (p[2]*p[1]*p[0] + p[3]*p[1]*p[0] + p[3]*p[2]*p[0] + p[3]*p[2]*p[1]) * -1.0;
    let feedforward = 1.0 + b1.re + b2.re + b3.re + b4.re;
    let residue = |target: C64| -> C64 {
        let mut r = C64::new(1.0, 0.0);
        for &pole in &causal {
            if pole != target && pole != target.conj() { r = r * (C64::new(1.0, 0.0) - pole / target); }
        }
        C64::new(feedforward, 0.0) / r
    };
    let transfer = |target: C64| -> C64 {
        let mut r = C64::new(1.0, 0.0);
        for &pole in &causal { r = r * (C64::new(1.0, 0.0) - pole * target); }
        C64::new(feedforward, 0.0) / r
    };
    let section = |pole: C64| -> Section {
        let parallel = residue(pole) * transfer(pole);
        let pole_inv = pole.inv();
        let feedback = [-2.0 * pole.re, pole.norm()];
        let cf1 = parallel.im / pole_inv.im;
        let cf0 = parallel.re - cf1 * pole_inv.re;
        let causal_ff = [cf0, cf1];
        let non_causal_ff = [cf1 - cf0 * feedback[0], -cf0 * feedback[1]];
        let boundary = |ff: [f64; 2]| (ff[0] + ff[1]) / (1.0 + feedback[0] + feedback[1]);
        Section { causal_feedforward: causal_ff, non_causal_feedforward: non_causal_ff,
                  feedback, causal_boundary: boundary(causal_ff),
                  non_causal_boundary: boundary(non_causal_ff) }
    };
    Coefficients { first: section(causal[0]), second: section(causal[2]) }
}
impl PartialEq for C64 {
    fn eq(&self, other: &Self) -> bool { self.re == other.re && self.im == other.im }
}

#[derive(Clone, Debug)]
pub struct VanVlietGaussianCoefficients { pub needed: bool, coefficients: Coefficients }
impl VanVlietGaussianCoefficients {
    pub fn new(_context: &Context, sigma: f32) -> Self {
        Self { needed: true, coefficients: compute_coefficients(sigma) }
    }
    pub fn first_causal_feedforward_coefficients(&self) -> &[f64; 2] {
        &self.coefficients.first.causal_feedforward }
    pub fn first_non_causal_feedforward_coefficients(&self) -> &[f64; 2] {
        &self.coefficients.first.non_causal_feedforward }
    pub fn first_feedback_coefficients(&self) -> &[f64; 2] {
        &self.coefficients.first.feedback }
    pub fn second_causal_feedforward_coefficients(&self) -> &[f64; 2] {
        &self.coefficients.second.causal_feedforward }
    pub fn second_non_causal_feedforward_coefficients(&self) -> &[f64; 2] {
        &self.coefficients.second.non_causal_feedforward }
    pub fn second_feedback_coefficients(&self) -> &[f64; 2] {
        &self.coefficients.second.feedback }
    pub fn first_causal_boundary_coefficient(&self) -> f64 {
        self.coefficients.first.causal_boundary }
    pub fn first_non_causal_boundary_coefficient(&self) -> f64 {
        self.coefficients.first.non_causal_boundary }
    pub fn second_causal_boundary_coefficient(&self) -> f64 {
        self.coefficients.second.causal_boundary }
    pub fn second_non_causal_boundary_coefficient(&self) -> f64 {
        self.coefficients.second.non_causal_boundary }
}

#[derive(Default)]
pub struct VanVlietGaussianCoefficientsContainer { map: std::collections::HashMap<VanVlietGaussianCoefficientsKey, VanVlietGaussianCoefficients> }
impl VanVlietGaussianCoefficientsContainer {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn get(&mut self, context: &Context, sigma: f32) -> &mut VanVlietGaussianCoefficients {
        let key = VanVlietGaussianCoefficientsKey::new(sigma);
        let entry = self.map.entry(key).or_insert_with(|| VanVlietGaussianCoefficients::new(context, sigma));
        entry.needed = true;
        entry
    }
}
impl CachedResourceContainer for VanVlietGaussianCoefficientsContainer {
    fn reset(&mut self) {
        self.map.retain(|_, v| v.needed);
        for v in self.map.values_mut() { v.needed = false; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn coefficients_finite_and_cached() {
        let ctx = Context::default();
        let mut c = VanVlietGaussianCoefficientsContainer::new();
        let coeff = c.get(&ctx, 2.0);
        assert!(coeff.first_feedback_coefficients().iter().all(|v| v.is_finite()));
        assert_eq!(c.len(), 1);
    }
}
