//! GaussianFilter.h: quarter-mask Gaussian blur over image stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/image/GaussianFilter.h";
pub const ORIGINAL_LINES: u32 = 132;
pub const STATUS: &str = "written";
pub const DEFAULT_SIGMA: f32 = 1.0;
pub const MEM_TAG: &str = "Freestyle:GaussianFilter";
pub trait Map { fn pixel(&self, x: u32, y: u32) -> f32;
    fn width(&self) -> u32; fn height(&self) -> u32; }
#[derive(Clone, Debug, PartialEq)]
pub struct GaussianFilter { pub sigma: f32, pub mask: Vec<f32>,
    pub bound: i32, pub mask_size: i32, pub stored_mask_size: i32 }
impl GaussianFilter {
    pub fn new(sigma: f32) -> Self { let mut f = Self { sigma, mask: Vec::new(),
        bound: 0, mask_size: 0, stored_mask_size: 0 }; f.compute_mask(); f }
    pub fn compute_mask_size(sigma: f32) -> i32 {
        let mut s = (4.0 * sigma).floor() as i32 + 1;
        if s % 2 == 0 { s += 1; } s }
    pub fn sigma(&self) -> f32 { self.sigma }
    pub fn mask_size(&self) -> i32 { self.mask_size }
    pub fn get_bound(&self) -> i32 { self.bound }
    pub fn set_sigma(&mut self, sigma: f32) { self.sigma = sigma; self.compute_mask(); }
    pub fn compute_mask(&mut self) {
        self.mask_size = Self::compute_mask_size(self.sigma);
        self.stored_mask_size = (self.mask_size + 1) >> 1;
        self.bound = self.stored_mask_size - 1;
        let inv_norm = 1.0 / (self.sigma * self.sigma * 2.0 * std::f32::consts::PI);
        let n = self.stored_mask_size as usize;
        self.mask = vec![0.0; n * n];
        for i in 0..n { for j in 0..n {
            self.mask[i * n + j] = inv_norm
                * (-((i * i + j * j) as f32) / (2.0 * self.sigma * self.sigma)).exp(); } } }
    /// No renormalization for out-of-bounds taps upstream.
    pub fn get_smoothed_pixel<M: Map>(&self, map: &M, x: i32, y: i32) -> f32 {
        let (w, h) = (map.width() as i32, map.height() as i32);
        let mut l = 0.0f32;
        for i in -self.bound..=self.bound {
            if y + i < 0 || y + i >= h { continue; }
            for j in -self.bound..=self.bound {
                if x + j < 0 || x + j >= w { continue; }
                let m = self.mask[(i.abs() * self.stored_mask_size + j.abs()) as usize];
                l += m * map.pixel((x + j) as u32, (y + i) as u32); } }
        l }
}
#[cfg(test)]
mod tests { use super::*;
    struct Flat;
    impl Map for Flat { fn pixel(&self, _x: u32, _y: u32) -> f32 { 1.0 }
        fn width(&self) -> u32 { 9 } fn height(&self) -> u32 { 9 } }
    #[test] fn logic() { assert_eq!(GaussianFilter::compute_mask_size(1.0), 5);
        assert_eq!(GaussianFilter::compute_mask_size(0.5), 3);
        let f = GaussianFilter::new(1.0);
        assert_eq!(f.stored_mask_size, 3); assert_eq!(f.bound, 2);
        assert!((f.mask[0] - 1.0 / (2.0 * std::f32::consts::PI)).abs() < 1e-7);
        assert!(f.mask[0] > f.mask[1] && f.mask[1] > f.mask[8]);
        assert!(f.get_smoothed_pixel(&Flat, 4, 4) > 0.9); } }
