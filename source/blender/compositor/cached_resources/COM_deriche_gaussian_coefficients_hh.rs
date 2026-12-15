//! Deriche Gaussian coefficient resource declaration.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/COM_deriche_gaussian_coefficients.hh";
pub const ORIGINAL_LINES: u32 = 87;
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

#[derive(Clone, Debug)]
pub struct DericheGaussianCoefficients {
    pub needed: bool,
    feedback: [f64; 4], causal_feedforward: [f64; 4], non_causal_feedforward: [f64; 4],
    causal_boundary: f64, non_causal_boundary: f64,
}
impl DericheGaussianCoefficients {
    pub fn new(_context: &Context, sigma: f32) -> Self {
        // Full design equations live in the intern implementation; the
        // declaration module carries the coefficient storage and a direct
        // evaluation of the same closed forms.
        let s = sigma.max(1e-4) as f64;
        let (a0, a1) = (1.6797292232361107, 3.7348298269103580);
        let (b0, b1) = (1.7831906544515104, 1.7228297663338028);
        let (c0, c1) = (-0.6802783501806897, -0.2598300478959625);
        let (w0, w1) = (0.6318113174569493, 1.9969276832487770);
        let n0 = a0 + c0;
        let n1 = (-b1/s).exp() * (c1*(w1/s).sin() - (c0 + 2.0*a0)*(w1/s).cos())
               + (-b0/s).exp() * (a1*(w0/s).sin() - (2.0*c0 + a0)*(w0/s).cos());
        let n2 = 2.0*(-(b0+b1)/s).exp() * ((a0+c0)*(w1/s).cos()*(w0/s).cos()
                 - (w1/s).cos()*a1*(w0/s).sin() - (w0/s).cos()*c1*(w1/s).sin())
               + c0*(-2.0*b0/s).exp() + a0*(-2.0*b1/s).exp();
        let n3 = (-(b1+2.0*b0)/s).exp() * (c1*(w1/s).sin() - (w1/s).cos()*c0)
               + (-(b0+2.0*b1)/s).exp() * (a1*(w0/s).sin() - (w0/s).cos()*a0);
        let d1 = -2.0*(-b0/s).exp()*(w0/s).cos() - 2.0*(-b1/s).exp()*(w1/s).cos();
        let d2 = 4.0*(w1/s).cos()*(w0/s).cos()*(-(b0+b1)/s).exp()
               + (-2.0*b1/s).exp() + (-2.0*b0/s).exp();
        let d3 = -2.0*(w0/s).cos()*(-(b0+2.0*b1)/s).exp()
               - 2.0*(w1/s).cos()*(-(b1+2.0*b0)/s).exp();
        let d4 = (-2.0*(b0+b1)/s).exp();
        let feedback = [d1, d2, d3, d4];
        let mut causal = [n0, n1, n2, n3];
        let scale = 2.0 * (causal.iter().sum::<f64>() / (1.0 + feedback.iter().sum::<f64>()))
            - causal[0];
        for v in &mut causal { *v /= scale; }
        let non_causal = [causal[1] - feedback[0]*causal[0], causal[2] - feedback[1]*causal[0],
                          causal[3] - feedback[2]*causal[0], -feedback[3]*causal[0]];
        let boundary = |ff: [f64; 4]| ff.iter().sum::<f64>() / (1.0 + feedback.iter().sum::<f64>());
        Self { needed: true, feedback, causal_feedforward: causal,
               non_causal_feedforward: non_causal, causal_boundary: boundary(causal),
               non_causal_boundary: boundary(non_causal) }
    }
    pub fn feedback_coefficients(&self) -> &[f64; 4] { &self.feedback }
    pub fn causal_feedforward_coefficients(&self) -> &[f64; 4] { &self.causal_feedforward }
    pub fn non_causal_feedforward_coefficients(&self) -> &[f64; 4] { &self.non_causal_feedforward }
    pub fn causal_boundary_coefficient(&self) -> f64 { self.causal_boundary }
    pub fn non_causal_boundary_coefficient(&self) -> f64 { self.non_causal_boundary }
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
    #[test] fn coefficients_finite() {
        let c = DericheGaussianCoefficients::new(&Context::default(), 2.0);
        assert!(c.feedback_coefficients().iter().all(|v| v.is_finite()));
    }
}
