//! Distortion grid resource declaration.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/COM_distortion_grid.hh";
pub const ORIGINAL_LINES: u32 = 89;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DistortionType { Undistort = 0, Distort = 1 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovieTrackingCamera {
    pub focal: f32, pub principal: [f32; 2], pub k1: f32, pub k2: f32, pub k3: f32,
    pub division_k1: f32, pub division_k2: f32,
}
impl Default for MovieTrackingCamera {
    fn default() -> Self { Self { focal: 1.0, principal: [0.5, 0.5], k1: 0.0, k2: 0.0,
        k3: 0.0, division_k1: 0.0, division_k2: 0.0 } }
}
impl MovieTrackingCamera {
    pub fn hash(&self) -> u64 {
        [self.focal, self.principal[0], self.principal[1], self.k1, self.k2, self.k3,
         self.division_k1, self.division_k2].iter().fold(0u64, |h, v| hash_combine(h, hash_f32(*v)))
    }
    pub fn distort(&self, p: [f32; 2]) -> [f32; 2] {
        let d = [p[0] - self.principal[0], p[1] - self.principal[1]];
        let r2 = d[0]*d[0] + d[1]*d[1];
        let factor = 1.0 + self.k1*r2 + self.k2*r2*r2 + self.k3*r2*r2*r2;
        [self.principal[0] + d[0]*factor, self.principal[1] + d[1]*factor]
    }
    pub fn undistort(&self, p: [f32; 2]) -> [f32; 2] {
        let mut guess = p;
        for _ in 0..8 {
            let projected = self.distort(guess);
            guess = [guess[0] + (p[0] - projected[0]), guess[1] + (p[1] - projected[1])];
        }
        guess
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DistortionGridKey {
    pub camera: MovieTrackingCamera,
    pub domain: Domain,
    pub kind: DistortionType,
    pub calibration_size: [i32; 2],
}
impl DistortionGridKey {
    pub fn new(camera: MovieTrackingCamera, domain: Domain, kind: DistortionType, calibration_size: [i32; 2]) -> Self { Self { camera, domain, kind, calibration_size } }
    pub fn hash(&self) -> u64 {
        let mut h = 0u64;
        h = hash_combine(h, self.camera.hash());
        h = hash_combine(h, (self.domain.data_size[0] as u64) << 32 | self.domain.data_size[1] as u32 as u64);
        h = hash_combine(h, self.kind as u64);
        h = hash_combine(h, (self.calibration_size[0] as u64) << 32 | self.calibration_size[1] as u32 as u64);
        h
    }
}
impl Eq for DistortionGridKey {}
impl std::hash::Hash for DistortionGridKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { state.write_u64(DistortionGridKey::hash(self)); }
}

#[derive(Clone, Debug)]
pub struct DistortionGrid { pub needed: bool, pub result: Image, pub output_domain: Domain }
impl DistortionGrid {
    pub fn new(_context: &Context, camera: MovieTrackingCamera, domain: Domain,
               kind: DistortionType, _calibration_size: [i32; 2]) -> Self {
        let mut result = Image::new(domain.data_size[0], domain.data_size[1]);
        for y in 0..domain.data_size[1] { for x in 0..domain.data_size[0] {
            let uv = [(x as f32 + 0.5) / domain.display_size[0].max(1) as f32,
                      (y as f32 + 0.5) / domain.display_size[1].max(1) as f32];
            let mapped = match kind { DistortionType::Distort => camera.distort(uv),
                                      DistortionType::Undistort => camera.undistort(uv) };
            result.store(x, y, [mapped[0] * domain.display_size[0] as f32,
                                mapped[1] * domain.display_size[1] as f32, 0.0, 1.0]);
        } }
        Self { needed: true, result, output_domain: domain }
    }
}

#[derive(Default)]
pub struct DistortionGridContainer { map: std::collections::HashMap<DistortionGridKey, DistortionGrid> }
impl DistortionGridContainer {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn get(&mut self, context: &Context, camera: MovieTrackingCamera, domain: Domain, kind: DistortionType, calibration_size: [i32; 2]) -> &mut Image {
        let key = DistortionGridKey::new(camera, domain, kind, calibration_size);
        let entry = self.map.entry(key).or_insert_with(|| DistortionGrid::new(context, camera, domain, kind, calibration_size));
        entry.needed = true;
        &mut entry.result
    }
}
impl CachedResourceContainer for DistortionGridContainer {
    fn reset(&mut self) {
        self.map.retain(|_, v| v.needed);
        for v in self.map.values_mut() { v.needed = false; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn identity_camera_grid() {
        let g = DistortionGrid::new(&Context::default(), MovieTrackingCamera::default(),
            Domain::new([4, 4]), DistortionType::Undistort, [4, 4]);
        assert!((g.result.load(1, 1)[0] - 1.5).abs() < 1e-4);
    }
}
