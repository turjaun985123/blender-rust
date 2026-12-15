//! Cached mask resource declaration.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/COM_cached_mask.hh";
pub const ORIGINAL_LINES: u32 = 102;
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
pub struct CachedMaskKey {
    pub data_size: [i32; 2],
    pub display_size: [i32; 2],
    pub data_offset: [i32; 2],
    pub aspect_ratio: f32,
    pub use_feather: bool,
    pub srgb_to_linear: bool,
    pub frame: i32,
    pub motion_blur_samples: i32,
    pub motion_blur_shutter: f32,
}
impl CachedMaskKey {
    pub fn new(data_size: [i32; 2], display_size: [i32; 2], data_offset: [i32; 2], aspect_ratio: f32, use_feather: bool, srgb_to_linear: bool, frame: i32, motion_blur_samples: i32, motion_blur_shutter: f32) -> Self { Self { data_size, display_size, data_offset, aspect_ratio, use_feather, srgb_to_linear, frame, motion_blur_samples, motion_blur_shutter } }
    pub fn hash(&self) -> u64 {
        let mut h = 0u64;
        h = hash_combine(h, (self.data_size[0] as u64) << 32 | self.data_size[1] as u32 as u64);
        h = hash_combine(h, (self.display_size[0] as u64) << 32 | self.display_size[1] as u32 as u64);
        h = hash_combine(h, (self.data_offset[0] as u64) << 32 | self.data_offset[1] as u32 as u64);
        h = hash_combine(h, hash_f32(self.aspect_ratio));
        h = hash_combine(h, self.use_feather as u64);
        h = hash_combine(h, self.srgb_to_linear as u64);
        h = hash_combine(h, self.frame as u64);
        h = hash_combine(h, self.motion_blur_samples as u64);
        h = hash_combine(h, hash_f32(self.motion_blur_shutter));
        h
    }
}
impl Eq for CachedMaskKey {}
impl std::hash::Hash for CachedMaskKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { state.write_u64(CachedMaskKey::hash(self)); }
}

impl CachedMaskKey {
    pub fn from_domain(domain: &Domain, aspect_ratio: f32, use_feather: bool,
                       srgb_to_linear: bool, frame: i32, samples: i32, shutter: f32) -> Self {
        Self::new(domain.data_size, domain.display_size, domain.data_offset, aspect_ratio,
                  use_feather, srgb_to_linear, frame, samples, shutter)
    }
}
#[derive(Clone, Debug)]
pub struct CachedMask { pub needed: bool, pub result: Image }
impl CachedMask {
    /// Raster stand-in: coverage from a signed-distance callback supplied by
    /// the caller, averaged over motion-blur sample times.
    pub fn new(domain: &Domain, frame: i32, samples: i32, shutter: f32,
               srgb_to_linear: bool, distance: impl Fn(f32, f32, f32) -> f32) -> Self {
        let mut result = Image::new(domain.data_size[0], domain.data_size[1]);
        let n = samples.max(1);
        for y in 0..domain.data_size[1] { for x in 0..domain.data_size[0] {
            let mut acc = 0.0;
            for s in 0..n {
                let t = frame as f32 + if n > 1 {
                    (s as f32 / (n - 1) as f32 - 0.5) * shutter } else { 0.0 };
                let d = distance((x + domain.data_offset[0]) as f32,
                                 (y + domain.data_offset[1]) as f32, t);
                acc += (0.5 - d).clamp(0.0, 1.0);
            }
            let mut v = acc / n as f32;
            if srgb_to_linear { v = v.powf(2.2); }
            result.store(x, y, [v, v, v, 1.0]);
        } }
        Self { needed: true, result }
    }
}

#[derive(Default)]
pub struct CachedMaskContainer {
    map: std::collections::HashMap<String, std::collections::HashMap<CachedMaskKey, CachedMask>>,
    update_counts: std::collections::HashMap<String, u64>,
}
impl CachedMaskContainer {
    pub fn new() -> Self { Self::default() }
    pub fn note_update(&mut self, name: &str) {
        *self.update_counts.entry(name.to_string()).or_insert(0) += 1;
        self.map.remove(name);
    }
    pub fn update_count(&self, name: &str) -> u64 {
        self.update_counts.get(name).copied().unwrap_or(0)
    }
    pub fn get(&mut self, mask_name: &str, domain: &Domain, aspect_ratio: f32, use_feather: bool, frame: i32, samples: i32, shutter: f32, srgb_to_linear: bool, distance: impl Fn(f32, f32, f32) -> f32) -> &mut CachedMask {
        let name = mask_name.to_string();
        let key = CachedMaskKey::from_domain(domain, aspect_ratio, use_feather, srgb_to_linear, frame, samples, shutter);
        let entry = self.map.entry(name).or_default().entry(key)
            .or_insert_with(|| CachedMask::new(domain, frame, samples, shutter, srgb_to_linear, distance));
        entry.needed = true;
        entry
    }
}
impl CachedResourceContainer for CachedMaskContainer {
    fn reset(&mut self) {
        for inner in self.map.values_mut() {
            inner.retain(|_, v| v.needed);
            for v in inner.values_mut() { v.needed = false; }
        }
        self.map.retain(|_, inner| !inner.is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn half_plane_mask() {
        let domain = Domain::new([4, 2]);
        let mut c = CachedMaskContainer::new();
        let m = c.get("m", &domain, 1.0, true, 1, 1, 0.5, false, |x, _y, _t| x - 1.5);
        assert!(m.result.load(0, 0)[0] > 0.9 && m.result.load(3, 0)[0] < 0.1);
    }
}
