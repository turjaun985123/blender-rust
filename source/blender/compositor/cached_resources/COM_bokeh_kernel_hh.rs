//! Bokeh kernel cached resource declaration.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/COM_bokeh_kernel.hh";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written-partial: declarations with CPU stand-in compute; GPU/external data sources omitted";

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

#[derive(Clone, Debug, PartialEq)]
pub struct BokehKernelKey {
    pub size: [i32; 2],
    pub sides: i32,
    pub rotation: f32,
    pub roundness: f32,
    pub catadioptric: f32,
    pub lens_shift: f32,
}
impl BokehKernelKey {
    pub fn new(size: [i32; 2], sides: i32, rotation: f32, roundness: f32, catadioptric: f32, lens_shift: f32) -> Self { Self { size, sides, rotation, roundness, catadioptric, lens_shift } }
    pub fn hash(&self) -> u64 {
        let mut h = 0u64;
        h = hash_combine(h, (self.size[0] as u64) << 32 | self.size[1] as u32 as u64);
        h = hash_combine(h, self.sides as u64);
        h = hash_combine(h, hash_f32(self.rotation));
        h = hash_combine(h, hash_f32(self.roundness));
        h = hash_combine(h, hash_f32(self.catadioptric));
        h = hash_combine(h, hash_f32(self.lens_shift));
        h
    }
}
impl Eq for BokehKernelKey {}
impl std::hash::Hash for BokehKernelKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { state.write_u64(BokehKernelKey::hash(self)); }
}

#[derive(Clone, Debug)]
pub struct BokehKernel { pub needed: bool, pub result: Image }
impl BokehKernel {
    pub fn new(_context: &Context, size: [i32; 2], sides: i32, rotation: f32,
               roundness: f32, catadioptric: f32, lens_shift: f32) -> Self {
        let mut result = Image::new(size[0], size[1]);
        let center = [(size[0] as f32 - 1.0) / 2.0, (size[1] as f32 - 1.0) / 2.0];
        let radius = (size[0].min(size[1]) as f32) / 2.0;
        for y in 0..size[1] { for x in 0..size[0] {
            let mut p = [(x as f32 - center[0]) / radius.max(1.0),
                         (y as f32 - center[1]) / radius.max(1.0)];
            let (s, c) = rotation.sin_cos();
            p = [p[0] * c - p[1] * s, p[0] * s + p[1] * c];
            let dist = if sides >= 3 {
                let sector = std::f32::consts::TAU / sides as f32;
                let angle = p[1].atan2(p[0]);
                let local = (angle % sector) - sector / 2.0;
                let poly = (sector / 2.0).cos() / local.cos().max(1e-4);
                let circle = (p[0]*p[0] + p[1]*p[1]).sqrt();
                circle / (poly + (1.0 - poly) * roundness.clamp(0.0, 1.0))
            } else { (p[0]*p[0] + p[1]*p[1]).sqrt() };
            let shifted = dist + lens_shift * p[0];
            let mut v = if shifted <= 1.0 { 1.0 } else { 0.0 };
            if catadioptric > 0.0 && dist < catadioptric { v = 0.0; }
            result.store(x, y, [v, v, v, 1.0]);
        } }
        Self { needed: true, result }
    }
}

#[derive(Default)]
pub struct BokehKernelContainer { map: std::collections::HashMap<BokehKernelKey, BokehKernel> }
impl BokehKernelContainer {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn get(&mut self, context: &Context, size: [i32; 2], sides: i32, rotation: f32, roundness: f32, catadioptric: f32, lens_shift: f32) -> &mut Image {
        let key = BokehKernelKey::new(size, sides, rotation, roundness, catadioptric, lens_shift);
        let entry = self.map.entry(key).or_insert_with(|| BokehKernel::new(context, size, sides, rotation, roundness, catadioptric, lens_shift));
        entry.needed = true;
        &mut entry.result
    }
}
impl CachedResourceContainer for BokehKernelContainer {
    fn reset(&mut self) {
        self.map.retain(|_, v| v.needed);
        for v in self.map.values_mut() { v.needed = false; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn kernel_center_lit_and_cached() {
        let ctx = Context::default();
        let mut c = BokehKernelContainer::new();
        let img = c.get(&ctx, [9, 9], 6, 0.0, 0.0, 0.0, 0.0);
        assert_eq!(img.load(4, 4)[0], 1.0);
        c.reset(); assert_eq!(c.len(), 1);
        c.reset(); assert_eq!(c.len(), 0);
    }
}
