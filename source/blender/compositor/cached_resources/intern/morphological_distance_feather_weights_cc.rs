//! Morphological distance feather weights.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/intern/morphological_distance_feather_weights.cc";
pub const ORIGINAL_LINES: u32 = 189;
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

pub const PROP_SMOOTH: i32 = 0;
pub const PROP_SPHERE: i32 = 1;
pub const PROP_ROOT: i32 = 2;
pub const PROP_SHARP: i32 = 3;
pub const PROP_INVSQUARE: i32 = 4;
pub const PROP_LIN: i32 = 5;
pub fn gauss_kernel_value(x: f32) -> f32 { (-2.0 * x * x).exp() }
pub fn compute_distance_falloff(kind: i32, x: f32) -> f32 {
    let x = 1.0 - x;
    match kind {
        PROP_SMOOTH => 3.0 * x * x - 2.0 * x * x * x,
        PROP_SPHERE => (2.0 * x - x * x).max(0.0).sqrt(),
        PROP_ROOT => x.max(0.0).sqrt(),
        PROP_SHARP => x * x,
        PROP_INVSQUARE => x * (2.0 - x),
        _ => x,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MorphologicalDistanceFeatherWeightsKey {
    pub kind: i32,
    pub radius: f32,
}
impl MorphologicalDistanceFeatherWeightsKey {
    pub fn new(kind: i32, radius: f32) -> Self { Self { kind, radius } }
    pub fn hash(&self) -> u64 {
        let mut h = 0u64;
        h = hash_combine(h, self.kind as u64);
        h = hash_combine(h, hash_f32(self.radius));
        h
    }
}
impl Eq for MorphologicalDistanceFeatherWeightsKey {}
impl std::hash::Hash for MorphologicalDistanceFeatherWeightsKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { state.write_u64(MorphologicalDistanceFeatherWeightsKey::hash(self)); }
}

#[derive(Clone, Debug)]
pub struct MorphologicalDistanceFeatherWeights {
    pub needed: bool, pub weights: Image, pub falloffs: Image,
}
impl MorphologicalDistanceFeatherWeights {
    pub fn new(context: &Context, kind: i32, radius: i32) -> Self {
        let _ = context;
        Self { needed: true, weights: Self::compute_weights(radius),
               falloffs: Self::compute_distance_falloffs(kind, radius) }
    }
    pub fn compute_weights(radius: i32) -> Image {
        let size = radius.max(0) + 1;
        let mut weights = Image::new(size, 1);
        let scale = if radius > 0 { 1.0 / radius as f32 } else { 0.0 };
        let mut sum = 0.0f32;
        for i in 0..size {
            let w = gauss_kernel_value(i as f32 * scale);
            weights.store(i, 0, [w, 0.0, 0.0, 1.0]);
            sum += if i == 0 { w } else { w * 2.0 };
        }
        if sum > 0.0 { for p in &mut weights.pixels { p[0] /= sum; } }
        weights
    }
    pub fn compute_distance_falloffs(kind: i32, radius: i32) -> Image {
        let size = radius.max(0) + 1;
        let mut falloffs = Image::new(size, 1);
        let scale = if radius > 0 { 1.0 / radius as f32 } else { 0.0 };
        for i in 0..size {
            let f = compute_distance_falloff(kind, i as f32 * scale);
            falloffs.store(i, 0, [f, 0.0, 0.0, 1.0]);
        }
        falloffs
    }
}

#[derive(Default)]
pub struct MorphologicalDistanceFeatherWeightsContainer { map: std::collections::HashMap<MorphologicalDistanceFeatherWeightsKey, MorphologicalDistanceFeatherWeights> }
impl MorphologicalDistanceFeatherWeightsContainer {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn get(&mut self, context: &Context, kind: i32, radius: i32) -> &mut MorphologicalDistanceFeatherWeights {
        let key = MorphologicalDistanceFeatherWeightsKey::new(kind, radius as f32);
        let entry = self.map.entry(key).or_insert_with(|| MorphologicalDistanceFeatherWeights::new(context, kind, radius));
        entry.needed = true;
        entry
    }
}
impl CachedResourceContainer for MorphologicalDistanceFeatherWeightsContainer {
    fn reset(&mut self) {
        self.map.retain(|_, v| v.needed);
        for v in self.map.values_mut() { v.needed = false; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn weights_and_falloffs() {
        let w = MorphologicalDistanceFeatherWeights::new(&Context::default(), PROP_SMOOTH, 4);
        let total = w.weights.load(0, 0)[0]
            + 2.0 * (1..5).map(|i| w.weights.load(i, 0)[0]).sum::<f32>();
        assert!((total - 1.0).abs() < 1e-5);
        assert_eq!(w.falloffs.load(0, 0)[0], 1.0);
        assert_eq!(w.falloffs.load(4, 0)[0], 0.0);
    }
}
