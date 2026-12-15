//! Image.h: FrsImage/RGBImage/GrayImage partial-storage stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/image/Image.h";
pub const ORIGINAL_LINES: u32 = 401;
pub const STATUS: &str = "written";
pub const MEM_TAG: &str = "Freestyle:FrsImage";
/// Gray weights 11/16/5 over 32 in RGBImage::pixel.
pub const GRAY_WEIGHTS: [f32; 3] = [11.0, 16.0, 5.0];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrsImage { pub width: u32, pub height: u32,
    pub stored_width: u32, pub stored_height: u32, pub ox: u32, pub oy: u32 }
impl FrsImage {
    pub fn new(w: u32, h: u32) -> Self { Self { width: w, height: h,
        stored_width: w, stored_height: h, ox: 0, oy: 0 } }
    pub fn partial(w: u32, h: u32, sw: u32, sh: u32, ox: u32, oy: u32) -> Self {
        Self { width: w, height: h, stored_width: sw, stored_height: sh, ox, oy } }
    pub fn width(&self) -> u32 { self.width }
    pub fn height(&self) -> u32 { self.height }
    pub fn stored_index(&self, x: u32, y: u32) -> usize {
        ((y - self.oy) * self.stored_width + (x - self.ox)) as usize }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GrayImage { pub base: FrsImage, pub lvl: Vec<f32> }
impl GrayImage {
    pub fn new(w: u32, h: u32) -> Self {
        Self { base: FrsImage::new(w, h), lvl: vec![0.0; (w * h) as usize] } }
    pub fn from_array(lvl: &[f32], w: u32, h: u32) -> Self {
        Self { base: FrsImage::new(w, h), lvl: lvl.to_vec() } }
    pub fn partial(lvl: &[f32], w: u32, h: u32, sw: u32, sh: u32, ox: u32, oy: u32) -> Self {
        Self { base: FrsImage::partial(w, h, sw, sh, ox, oy), lvl: lvl.to_vec() } }
    pub fn width(&self) -> u32 { self.base.width }
    pub fn height(&self) -> u32 { self.base.height }
    pub fn set_pixel(&mut self, x: u32, y: u32, v: f32) {
        let i = self.base.stored_index(x, y); self.lvl[i] = v; }
    pub fn pixel(&self, x: u32, y: u32) -> f32 { self.lvl[self.base.stored_index(x, y)] }
    pub fn set_array(&mut self, lvl: &[f32], w: u32, h: u32,
                     sw: u32, sh: u32, x: u32, y: u32) {
        self.base = FrsImage::partial(w, h, sw, sh, x, y);
        self.lvl = lvl.to_vec(); }
    pub fn get_array(&self) -> &[f32] { &self.lvl }
}
#[derive(Clone, Debug, PartialEq)]
pub struct RgbImage { pub base: FrsImage, pub rgb: Vec<f32> }
impl RgbImage {
    pub fn new(w: u32, h: u32) -> Self {
        Self { base: FrsImage::new(w, h), rgb: vec![0.0; (3 * w * h) as usize] } }
    pub fn from_array(rgb: &[f32], w: u32, h: u32) -> Self {
        Self { base: FrsImage::new(w, h), rgb: rgb.to_vec() } }
    pub fn partial(rgb: &[f32], w: u32, h: u32, sw: u32, sh: u32, ox: u32, oy: u32) -> Self {
        Self { base: FrsImage::partial(w, h, sw, sh, ox, oy), rgb: rgb.to_vec() } }
    fn idx(&self, x: u32, y: u32) -> usize {
        (3 * (y - self.base.oy) * self.base.stored_width + (x - self.base.ox) * 3) as usize }
    pub fn get_r(&self, x: u32, y: u32) -> f32 { self.rgb[self.idx(x, y)] }
    pub fn get_g(&self, x: u32, y: u32) -> f32 { self.rgb[self.idx(x, y) + 1] }
    pub fn get_b(&self, x: u32, y: u32) -> f32 { self.rgb[self.idx(x, y) + 2] }
    pub fn set_pixel(&mut self, x: u32, y: u32, r: f32, g: f32, b: f32) {
        let i = self.idx(x, y);
        self.rgb[i] = r; self.rgb[i + 1] = g; self.rgb[i + 2] = b; }
    pub fn pixel(&self, x: u32, y: u32) -> f32 {
        (GRAY_WEIGHTS[0] * self.get_r(x, y) + GRAY_WEIGHTS[1] * self.get_g(x, y)
            + GRAY_WEIGHTS[2] * self.get_b(x, y)) / 32.0 }
    pub fn set_array(&mut self, rgb: &[f32], w: u32, h: u32,
                     sw: u32, sh: u32, x: u32, y: u32) {
        self.base = FrsImage::partial(w, h, sw, sh, x, y);
        self.rgb = rgb.to_vec(); }
    pub fn get_array(&self) -> &[f32] { &self.rgb }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { let mut g = GrayImage::partial(&[1.0,2.0,3.0,4.0], 10, 10, 2, 2, 3, 4);
        assert_eq!(g.width(), 10); assert_eq!(g.pixel(3, 4), 1.0);
        assert_eq!(g.pixel(4, 5), 4.0);
        g.set_pixel(4, 4, 9.0); assert_eq!(g.pixel(4, 4), 9.0);
        let mut rgb = RgbImage::new(1, 1);
        rgb.set_pixel(0, 0, 32.0, 0.0, 0.0);
        assert_eq!(rgb.pixel(0, 0), 11.0);
        rgb.set_pixel(0, 0, 1.0, 1.0, 1.0); assert_eq!(rgb.pixel(0, 0), 1.0); } }
