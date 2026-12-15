//! ImagePyramid.h: ImagePyramid/GaussianPyramid declarations over stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/image/ImagePyramid.h";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str = "written";
pub const DEFAULT_SIGMA: f32 = 1.0;
pub const MEM_TAG: &str = "Freestyle:ImagePyramid";
#[derive(Clone, Debug, PartialEq)]
pub struct GrayImage { pub width: u32, pub height: u32, pub lvl: Vec<f32> }
impl GrayImage {
    pub fn new(w: u32, h: u32) -> Self {
        Self { width: w, height: h, lvl: vec![0.0; (w * h) as usize] } }
    pub fn pixel(&self, x: u32, y: u32) -> f32 { self.lvl[(y * self.width + x) as usize] }
    pub fn set_pixel(&mut self, x: u32, y: u32, v: f32) {
        self.lvl[(y * self.width + x) as usize] = v; }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImagePyramid { pub levels: Vec<GrayImage> }
impl ImagePyramid {
    pub fn new() -> Self { Self::default() }
    pub fn get_level(&self, l: usize) -> Option<&GrayImage> { self.levels.get(l) }
    pub fn get_number_of_levels(&self) -> usize { self.levels.len() }
    pub fn width(&self, level: usize) -> u32 { self.levels[level].width }
    pub fn height(&self, level: usize) -> u32 { self.levels[level].height }
    /// Bilinear sample in finest-level coordinates (see ImagePyramid.cpp).
    pub fn pixel(&self, x: i32, y: i32, level: usize) -> f32 {
        let img = &self.levels[level];
        if level == 0 { return img.pixel(x as u32, y as u32); }
        let i = 1i32 << level;
        let sx = ((x >> level) as u32).min(img.width - 1);
        let sy = ((y >> level) as u32).min(img.height - 1);
        let (a, b) = ((i * (sx as i32 + 1) - x) as f32, (x - i * sx as i32) as f32);
        let (c, d) = ((i * (sy as i32 + 1) - y) as f32, (y - i * sy as i32) as f32);
        let mut p1 = a * img.pixel(sx, sy);
        if sx < img.width - 1 { if x % i != 0 { p1 += b * img.pixel(sx + 1, sy); } }
        else { p1 += b * img.pixel(sx, sy); }
        let p2 = if sy < img.height - 1 {
            if y % i != 0 {
                let mut q = a * img.pixel(sx, sy + 1);
                if sx < img.width - 1 { if x % i != 0 { q += b * img.pixel(sx + 1, sy + 1); } }
                else { q += b * img.pixel(sx, sy + 1); }
                q } else { 0.0 } }
            else { p1 };
        (1.0 / (1 << (2 * level)) as f32) * (c * p1 + d * p2) }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GaussianPyramid { pub base: ImagePyramid, pub sigma: f32 }
impl GaussianPyramid {
    pub fn new(sigma: f32) -> Self { Self { base: ImagePyramid::new(), sigma } }
    pub fn get_sigma(&self) -> f32 { self.sigma }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { let mut p = ImagePyramid::new();
        let mut img = GrayImage::new(4, 4);
        for y in 0..4 { for x in 0..4 { img.set_pixel(x, y, 1.0); } }
        p.levels.push(img);
        let mut img1 = GrayImage::new(2, 2);
        for y in 0..2 { for x in 0..2 { img1.set_pixel(x, y, 1.0); } }
        p.levels.push(img1);
        assert_eq!(p.get_number_of_levels(), 2);
        assert_eq!(p.width(1), 2); assert_eq!(p.pixel(1, 1, 0), 1.0);
        assert!((p.pixel(1, 1, 1) - 1.0).abs() < 1e-6);
        assert_eq!(GaussianPyramid::new(DEFAULT_SIGMA).get_sigma(), 1.0); } }
