//! ImagePyramid.cpp: bilinear level sampling + Gaussian downsampling.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/image/ImagePyramid.cpp";
pub const ORIGINAL_LINES: u32 = 181;
pub const STATUS: &str = "written";
#[derive(Clone, Debug, PartialEq)]
pub struct GrayImage { pub width: u32, pub height: u32, pub lvl: Vec<f32> }
impl GrayImage {
    pub fn new(w: u32, h: u32) -> Self {
        Self { width: w, height: h, lvl: vec![0.0; (w * h) as usize] } }
    pub fn pixel(&self, x: u32, y: u32) -> f32 { self.lvl[(y * self.width + x) as usize] }
    pub fn set_pixel(&mut self, x: u32, y: u32, v: f32) {
        self.lvl[(y * self.width + x) as usize] = v; }
}
fn smoothed(img: &GrayImage, sigma: f32, x: i32, y: i32) -> f32 {
    let mut mask_size = (4.0 * sigma).floor() as i32 + 1;
    if mask_size % 2 == 0 { mask_size += 1; }
    let stored = (mask_size + 1) >> 1;
    let bound = stored - 1;
    let inv_norm = 1.0 / (sigma * sigma * 2.0 * std::f32::consts::PI);
    let mut l = 0.0f32;
    for i in -bound..=bound { if y + i < 0 || y + i >= img.height as i32 { continue; }
        for j in -bound..=bound { if x + j < 0 || x + j >= img.width as i32 { continue; }
            let m = inv_norm * (-((i * i + j * j) as f32)
                / (2.0 * sigma * sigma)).exp();
            l += m * img.pixel((x + j) as u32, (y + i) as u32); } }
    l }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImagePyramid { pub levels: Vec<GrayImage> }
impl ImagePyramid {
    pub fn get_level(&self, l: usize) -> Option<&GrayImage> { self.levels.get(l) }
    pub fn width(&self, level: usize) -> u32 { self.levels[level].width }
    pub fn height(&self, level: usize) -> u32 { self.levels[level].height }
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
    pub fn new(level0: GrayImage, nb_levels: u32, sigma: f32) -> Self {
        let mut p = Self { base: ImagePyramid::default(), sigma };
        p.build_pyramid(level0, nb_levels); p }
    /// nb_levels==0 builds the complete pyramid (while w>1 && h>1).
    pub fn build_pyramid(&mut self, level0: GrayImage, nb_levels: u32) {
        self.base.levels.push(level0);
        let mut count = 0u32;
        loop {
            let (w0, h0) = { let p = self.base.levels.last().unwrap();
                (p.width, p.height) };
            if nb_levels != 0 { if count >= nb_levels { break; } }
            else if !(w0 > 1 && h0 > 1) { break; }
            let (w, h) = (w0 >> 1, h0 >> 1);
            let mut img = GrayImage::new(w, h);
            { let prev = self.base.levels.last().unwrap();
              for y in 0..h { for x in 0..w {
                  let v = smoothed(prev, self.sigma, (2 * x) as i32, (2 * y) as i32);
                  img.set_pixel(x, y, v); } } }
            self.base.levels.push(img);
            count += 1; } }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { let mut img = GrayImage::new(8, 8);
        for y in 0..8 { for x in 0..8 { img.set_pixel(x, y, 1.0); } }
        let p = GaussianPyramid::new(img.clone(), 0, 1.0);
        assert_eq!(p.base.levels.len(), 4);
        assert_eq!((p.base.width(1), p.base.height(3)), (4, 1));
        assert_eq!(p.base.pixel(2, 2, 0), 1.0);
        let p2 = GaussianPyramid::new(img, 2, 1.0);
        assert_eq!(p2.base.levels.len(), 3); } }
