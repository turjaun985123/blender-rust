//! Symmetric 2D blur weights.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/intern/symmetric_blur_weights.cc";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, PartialEq)]
pub struct Image { pub width: i32, pub height: i32, pub pixels: Vec<[f32; 4]> }
impl Image {
    pub fn new(width: i32, height: i32) -> Self {
        let n = (width.max(0) * height.max(0)) as usize;
        Self { width: width.max(0), height: height.max(0), pixels: vec![[0.0; 4]; n] }
    }
    pub fn from_pixels(width: i32, height: i32, pixels: Vec<[f32; 4]>) -> Self {
        let mut img = Self::new(width, height);
        for (dst, src) in img.pixels.iter_mut().zip(pixels) { *dst = src; }
        img
    }
    pub fn size(&self) -> [i32; 2] { [self.width, self.height] }
    fn index(&self, x: i32, y: i32) -> usize { (y * self.width + x) as usize }
    pub fn load(&self, x: i32, y: i32) -> [f32; 4] {
        if x < 0 || y < 0 || x >= self.width || y >= self.height { [0.0; 4] }
        else { self.pixels[self.index(x, y)] }
    }
    pub fn load_extended(&self, x: i32, y: i32) -> [f32; 4] {
        if self.width == 0 || self.height == 0 { return [0.0; 4]; }
        self.load(x.clamp(0, self.width - 1), y.clamp(0, self.height - 1))
    }
    pub fn store(&mut self, x: i32, y: i32, value: [f32; 4]) {
        if x >= 0 && y >= 0 && x < self.width && y < self.height {
            let i = self.index(x, y); self.pixels[i] = value;
        }
    }
    pub fn transposed(&self) -> Image {
        let mut out = Image::new(self.height, self.width);
        for y in 0..self.height { for x in 0..self.width { out.store(y, x, self.load(x, y)); } }
        out
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuDispatch { pub shader: &'static str, pub groups: [u32; 3] }
pub fn dispatch_for(shader: &'static str, size: [i32; 2], group: i32) -> GpuDispatch {
    let g = group.max(1);
    GpuDispatch { shader, groups: [((size[0].max(0) + g - 1) / g) as u32,
        ((size[1].max(0) + g - 1) / g) as u32, 1] }
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FilterKernel { Box, Tent, Quadratic, Cubic, Gaussian, Catrom, Mitch }
pub fn filter_kernel_value(kernel: FilterKernel, x: f32) -> f32 {
    let x = x.abs();
    match kernel {
        FilterKernel::Box => if x < 0.5 { 1.0 } else { 0.0 },
        FilterKernel::Tent => (1.0 - x).max(0.0),
        FilterKernel::Gaussian => (-2.0 * x * x).exp(),
        FilterKernel::Quadratic => if x < 0.5 { 0.75 - x*x }
            else if x < 1.5 { 0.5 * (x - 1.5).powi(2) } else { 0.0 },
        FilterKernel::Cubic => if x < 1.0 { (7.0/6.0)*x.powi(3) - 2.0*x*x + 8.0/9.0 }
            else if x < 2.0 { -(7.0/18.0)*x.powi(3) + 2.0*x*x - (10.0/3.0)*x + 16.0/9.0 }
            else { 0.0 },
        FilterKernel::Catrom => if x < 1.0 { 1.5*x.powi(3) - 2.5*x*x + 1.0 }
            else if x < 2.0 { -0.5*x.powi(3) + 2.5*x*x - 4.0*x + 2.0 } else { 0.0 },
        FilterKernel::Mitch => {
            let (b, c) = (1.0/3.0, 1.0/3.0);
            if x < 1.0 { ((12.0-9.0*b-6.0*c)*x.powi(3) + (-18.0+12.0*b+6.0*c)*x*x + (6.0-2.0*b)) / 6.0 }
            else if x < 2.0 { ((-b-6.0*c)*x.powi(3) + (6.0*b+30.0*c)*x*x
                               + (-12.0*b-48.0*c)*x + (8.0*b+24.0*c)) / 6.0 }
            else { 0.0 }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SymmetricBlurWeightsKey {
    pub kind: FilterKernel,
    pub radius: [f32; 2],
}
impl SymmetricBlurWeightsKey {
    pub fn new(kind: FilterKernel, radius: [f32; 2]) -> Self { Self { kind, radius } }
    pub fn hash(&self) -> u64 {
        let mut h = 0u64;
        h = hash_combine(h, self.kind as u64);
        h = hash_combine(h, hash_f32(self.radius[0]));
        h = hash_combine(h, hash_f32(self.radius[1]));
        h
    }
}
impl Eq for SymmetricBlurWeightsKey {}
impl std::hash::Hash for SymmetricBlurWeightsKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { state.write_u64(SymmetricBlurWeightsKey::hash(self)); }
}

#[derive(Clone, Debug)]
pub struct SymmetricBlurWeights { pub needed: bool, pub weights: Image }
impl SymmetricBlurWeights {
    pub fn new(context: &Context, kind: FilterKernel, radius: [f32; 2]) -> Self {
        let _ = context;
        let scale = [if radius[0] != 0.0 { 1.0 / radius[0] } else { 0.0 },
                     if radius[1] != 0.0 { 1.0 / radius[1] } else { 0.0 }];
        let size = [radius[0].ceil() as i32 + 1, radius[1].ceil() as i32 + 1];
        let mut weights = Image::new(size[0].max(1), size[1].max(1));
        let mut sum = 0.0f32;
        for y in 0..size[1] { for x in 0..size[0] {
            let w = if x == 0 && y == 0 { filter_kernel_value(kind, 0.0) }
                else if y == 0 { filter_kernel_value(kind, x as f32 * scale[0]) }
                else if x == 0 { filter_kernel_value(kind, y as f32 * scale[1]) }
                else { filter_kernel_value(kind,
                    (x as f32 * scale[0]).hypot(y as f32 * scale[1])) };
            let mult = match (x == 0, y == 0) { (true, true) => 1.0,
                (true, false) | (false, true) => 2.0, (false, false) => 4.0 };
            sum += w * mult;
            weights.store(x, y, [w, 0.0, 0.0, 1.0]);
        } }
        if sum > 0.0 { for p in &mut weights.pixels { p[0] /= sum; } }
        Self { needed: true, weights }
    }
}

#[derive(Default)]
pub struct SymmetricBlurWeightsContainer { map: std::collections::HashMap<SymmetricBlurWeightsKey, SymmetricBlurWeights> }
impl SymmetricBlurWeightsContainer {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn get(&mut self, context: &Context, kind: FilterKernel, radius: [f32; 2]) -> &mut Image {
        let key = SymmetricBlurWeightsKey::new(kind, radius);
        let entry = self.map.entry(key).or_insert_with(|| SymmetricBlurWeights::new(context, kind, radius));
        entry.needed = true;
        &mut entry.weights
    }
}
impl CachedResourceContainer for SymmetricBlurWeightsContainer {
    fn reset(&mut self) {
        self.map.retain(|_, v| v.needed);
        for v in self.map.values_mut() { v.needed = false; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn quadrant_weights_normalized() {
        let w = SymmetricBlurWeights::new(&Context::default(), FilterKernel::Gaussian, [3.0, 2.0]);
        let mut total = 0.0;
        for y in 0..w.weights.height { for x in 0..w.weights.width {
            let mult = match (x == 0, y == 0) { (true, true) => 1.0,
                (true, false) | (false, true) => 2.0, _ => 4.0 };
            total += w.weights.load(x, y)[0] * mult;
        } }
        assert!((total - 1.0).abs() < 1e-5);
    }
}
