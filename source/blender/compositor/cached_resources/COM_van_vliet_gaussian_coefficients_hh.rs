//! Van Vliet Gaussian coefficient resource declaration.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/COM_van_vliet_gaussian_coefficients.hh";
pub const ORIGINAL_LINES: u32 = 106;
pub const STATUS: &str = "written-partial: declaration/storage only; design equations in intern file";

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

#[derive(Clone, Debug, Default)]
pub struct VanVlietGaussianCoefficients {
    pub needed: bool,
    first_causal_feedforward: [f64; 2], first_non_causal_feedforward: [f64; 2],
    first_feedback: [f64; 2],
    second_causal_feedforward: [f64; 2], second_non_causal_feedforward: [f64; 2],
    second_feedback: [f64; 2],
    first_causal_boundary: f64, first_non_causal_boundary: f64,
    second_causal_boundary: f64, second_non_causal_boundary: f64,
}
impl VanVlietGaussianCoefficients {
    /// Storage constructor; coefficient design equations are evaluated in
    /// the intern implementation module.
    pub fn from_sections(first_causal: [f64; 2], first_non_causal: [f64; 2],
                         first_feedback: [f64; 2], second_causal: [f64; 2],
                         second_non_causal: [f64; 2], second_feedback: [f64; 2]) -> Self {
        let boundary = |ff: [f64; 2], fb: [f64; 2]| (ff[0] + ff[1]) / (1.0 + fb[0] + fb[1]);
        Self { needed: true,
            first_causal_feedforward: first_causal,
            first_non_causal_feedforward: first_non_causal, first_feedback,
            second_causal_feedforward: second_causal,
            second_non_causal_feedforward: second_non_causal, second_feedback,
            first_causal_boundary: boundary(first_causal, first_feedback),
            first_non_causal_boundary: boundary(first_non_causal, first_feedback),
            second_causal_boundary: boundary(second_causal, second_feedback),
            second_non_causal_boundary: boundary(second_non_causal, second_feedback) }
    }
    pub fn first_causal_feedforward_coefficients(&self) -> &[f64; 2] { &self.first_causal_feedforward }
    pub fn first_non_causal_feedforward_coefficients(&self) -> &[f64; 2] { &self.first_non_causal_feedforward }
    pub fn first_feedback_coefficients(&self) -> &[f64; 2] { &self.first_feedback }
    pub fn second_causal_feedforward_coefficients(&self) -> &[f64; 2] { &self.second_causal_feedforward }
    pub fn second_non_causal_feedforward_coefficients(&self) -> &[f64; 2] { &self.second_non_causal_feedforward }
    pub fn second_feedback_coefficients(&self) -> &[f64; 2] { &self.second_feedback }
    pub fn first_causal_boundary_coefficient(&self) -> f64 { self.first_causal_boundary }
    pub fn first_non_causal_boundary_coefficient(&self) -> f64 { self.first_non_causal_boundary }
    pub fn second_causal_boundary_coefficient(&self) -> f64 { self.second_causal_boundary }
    pub fn second_non_causal_boundary_coefficient(&self) -> f64 { self.second_non_causal_boundary }
}

#[derive(Default)]
pub struct VanVlietGaussianCoefficientsContainer { map: std::collections::HashMap<VanVlietGaussianCoefficientsKey, VanVlietGaussianCoefficients> }
impl VanVlietGaussianCoefficientsContainer {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn get(&mut self, sigma: f32, coefficients: VanVlietGaussianCoefficients) -> &mut VanVlietGaussianCoefficients {
        let key = VanVlietGaussianCoefficientsKey::new(sigma);
        let entry = self.map.entry(key).or_insert_with(|| coefficients);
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
    #[test] fn boundary_from_sections() {
        let c = VanVlietGaussianCoefficients::from_sections(
            [0.5, 0.0], [0.5, 0.0], [0.0, 0.0], [0.5, 0.0], [0.5, 0.0], [0.0, 0.0]);
        assert_eq!(c.first_causal_boundary_coefficient(), 0.5);
    }
}
