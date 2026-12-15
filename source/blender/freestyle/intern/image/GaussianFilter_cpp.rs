//! GaussianFilter.cpp: mask sizing/construction, sigma handling.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/image/GaussianFilter.cpp";
pub const ORIGINAL_LINES: u32 = 89;
pub const STATUS: &str = "written";
pub fn compute_mask_size(sigma: f32) -> i32 {
    let mut s = (4.0 * sigma).floor() as i32 + 1;
    if s % 2 == 0 { s += 1; } s }
#[derive(Clone, Debug, PartialEq)]
pub struct GaussianFilter { pub sigma: f32, pub mask: Vec<f32>,
    pub bound: i32, pub mask_size: i32, pub stored_mask_size: i32 }
impl GaussianFilter {
    pub fn new(sigma: f32) -> Self { let mut f = Self { sigma, mask: Vec::new(),
        bound: 0, mask_size: 0, stored_mask_size: 0 }; f.compute_mask(); f }
    pub fn set_sigma(&mut self, sigma: f32) { self.sigma = sigma; self.compute_mask(); }
    pub fn compute_mask(&mut self) {
        self.mask_size = compute_mask_size(self.sigma);
        self.stored_mask_size = (self.mask_size + 1) >> 1;
        self.bound = self.stored_mask_size - 1;
        let norm = self.sigma * self.sigma * 2.0 * std::f32::consts::PI;
        let inv_norm = 1.0 / norm;
        let n = self.stored_mask_size as usize;
        self.mask = vec![0.0; n * n];
        for i in 0..n { for j in 0..n {
            self.mask[i * n + j] = inv_norm
                * (-((i * i + j * j) as f32) / (2.0 * self.sigma * self.sigma)).exp(); } } }
    pub fn mask_at(&self, i: i32, j: i32) -> f32 {
        self.mask[(i.abs() * self.stored_mask_size + j.abs()) as usize] }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { assert_eq!(compute_mask_size(1.0), 5);
        assert_eq!(compute_mask_size(2.0), 9);
        assert_eq!(compute_mask_size(0.1), 1);
        let mut f = GaussianFilter::new(1.0);
        assert_eq!(f.mask.len(), 9);
        assert_eq!(f.mask_at(-1, 0), f.mask_at(1, 0));
        f.set_sigma(2.0); assert_eq!(f.mask_size, 9); assert_eq!(f.bound, 4); } }
