//! Image coordinates computation.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/intern/image_coordinates.cc";
pub const ORIGINAL_LINES: u32 = 167;
pub const STATUS: &str = "written-partial: GPU dispatch as plan; external Blender data via stand-in inputs";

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
pub enum CoordinatesType { Uniform, Normalized, Pixel }
pub fn get_shader_name(kind: CoordinatesType) -> &'static str {
    match kind { CoordinatesType::Uniform => "compositor_image_coordinates_uniform",
                 CoordinatesType::Normalized => "compositor_image_coordinates_normalized",
                 CoordinatesType::Pixel => "compositor_image_coordinates_pixel" }
}
pub fn coordinate_value(domain: &Domain, kind: CoordinatesType, x: i32, y: i32) -> [f32; 4] {
    let px = (x + domain.data_offset[0]) as f32 + 0.5;
    let py = (y + domain.data_offset[1]) as f32 + 0.5;
    match kind {
        CoordinatesType::Pixel => [px, py, 0.0, 1.0],
        CoordinatesType::Normalized => [px / domain.display_size[0].max(1) as f32,
            py / domain.display_size[1].max(1) as f32, 0.0, 1.0],
        CoordinatesType::Uniform => {
            let m = domain.display_size[0].max(domain.display_size[1]).max(1) as f32;
            [(px - domain.display_size[0] as f32 / 2.0) / m + 0.5,
             (py - domain.display_size[1] as f32 / 2.0) / m + 0.5, 0.0, 1.0]
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImageCoordinatesKey {
    pub data_size: [i32; 2],
    pub display_size: [i32; 2],
    pub data_offset: [i32; 2],
    pub kind: CoordinatesType,
}
impl ImageCoordinatesKey {
    pub fn new(data_size: [i32; 2], display_size: [i32; 2], data_offset: [i32; 2], kind: CoordinatesType) -> Self { Self { data_size, display_size, data_offset, kind } }
    pub fn hash(&self) -> u64 {
        let mut h = 0u64;
        h = hash_combine(h, (self.data_size[0] as u64) << 32 | self.data_size[1] as u32 as u64);
        h = hash_combine(h, (self.display_size[0] as u64) << 32 | self.display_size[1] as u32 as u64);
        h = hash_combine(h, (self.data_offset[0] as u64) << 32 | self.data_offset[1] as u32 as u64);
        h = hash_combine(h, self.kind as u64);
        h
    }
}
impl Eq for ImageCoordinatesKey {}
impl std::hash::Hash for ImageCoordinatesKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { state.write_u64(ImageCoordinatesKey::hash(self)); }
}

impl ImageCoordinatesKey {
    pub fn from_domain(domain: &Domain, kind: CoordinatesType) -> Self {
        Self::new(domain.data_size, domain.display_size, domain.data_offset, kind)
    }
}
#[derive(Clone, Debug)]
pub struct ImageCoordinates { pub needed: bool, pub result: Image }
impl ImageCoordinates {
    pub fn new(context: &Context, domain: &Domain, kind: CoordinatesType) -> Self {
        let mut coords = Self { needed: true,
            result: Image::new(domain.data_size[0], domain.data_size[1]) };
        if context.use_gpu { let _plan = coords.compute_gpu(domain, kind); }
        coords.compute_cpu(domain, kind);
        coords
    }
    pub fn compute_gpu(&self, domain: &Domain, kind: CoordinatesType) -> GpuDispatch {
        dispatch_for(get_shader_name(kind), domain.data_size, 16)
    }
    pub fn compute_cpu(&mut self, domain: &Domain, kind: CoordinatesType) {
        for y in 0..domain.data_size[1] { for x in 0..domain.data_size[0] {
            self.result.store(x, y, coordinate_value(domain, kind, x, y));
        } }
    }
}

#[derive(Default)]
pub struct ImageCoordinatesContainer { map: std::collections::HashMap<ImageCoordinatesKey, ImageCoordinates> }
impl ImageCoordinatesContainer {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn get(&mut self, context: &Context, domain: &Domain, kind: CoordinatesType) -> &mut Image {
        let key = ImageCoordinatesKey::from_domain(domain, kind);
        let entry = self.map.entry(key).or_insert_with(|| ImageCoordinates::new(context, domain, kind));
        entry.needed = true;
        &mut entry.result
    }
}
impl CachedResourceContainer for ImageCoordinatesContainer {
    fn reset(&mut self) {
        self.map.retain(|_, v| v.needed);
        for v in self.map.values_mut() { v.needed = false; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn pixel_and_uniform() {
        let domain = Domain::new([4, 2]);
        assert_eq!(coordinate_value(&domain, CoordinatesType::Pixel, 1, 1)[0], 1.5);
        let u = coordinate_value(&domain, CoordinatesType::Uniform, 3, 1);
        assert!(u[0] > 0.5 && u[1] > 0.5);
    }
}
