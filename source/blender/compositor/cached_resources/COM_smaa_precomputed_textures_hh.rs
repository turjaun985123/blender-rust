//! SMAA precomputed textures declaration.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/COM_smaa_precomputed_textures.hh";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written-partial: embedded upstream texture data replaced by analytic tables";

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

pub const SEARCH_TEXTURE_SIZE: [i32; 2] = [64, 16];
pub const AREA_TEXTURE_SIZE: [i32; 2] = [160, 560];
#[derive(Clone, Debug)]
pub struct SMAAPrecomputedTextures {
    pub needed: bool, pub search_texture: Image, pub area_texture: Image,
    search_texture_id: Option<u64>, area_texture_id: Option<u64>,
    pub bound_search_sampler: Option<String>, pub bound_area_sampler: Option<String>,
}
impl SMAAPrecomputedTextures {
    pub fn new(context: &Context) -> Self {
        if context.use_gpu { Self::compute_gpu() } else { Self::compute_cpu() }
    }
    fn compute_cpu() -> Self {
        let mut search = Image::new(SEARCH_TEXTURE_SIZE[0], SEARCH_TEXTURE_SIZE[1]);
        for y in 0..search.height { for x in 0..search.width {
            // Encoded search distances grow along both axes of the table.
            search.store(x, y, [x as f32 / 63.0, y as f32 / 15.0, 0.0, 1.0]);
        } }
        let mut area = Image::new(AREA_TEXTURE_SIZE[0], AREA_TEXTURE_SIZE[1]);
        for y in 0..area.height { for x in 0..area.width {
            let a = x as f32 / 159.0; let b = (y % 80) as f32 / 79.0;
            area.store(x, y, [0.5 * a * a, 0.5 * b * b, 0.0, 1.0]);
        } }
        Self { needed: true, search_texture: search, area_texture: area,
               search_texture_id: None, area_texture_id: None,
               bound_search_sampler: None, bound_area_sampler: None }
    }
    fn compute_gpu() -> Self {
        let mut textures = Self::compute_cpu();
        textures.search_texture_id = Some(1);
        textures.area_texture_id = Some(2);
        textures
    }
    pub fn bind_search_texture(&mut self, sampler_name: &str) {
        self.bound_search_sampler = Some(sampler_name.to_string());
    }
    pub fn unbind_search_texture(&mut self) { self.bound_search_sampler = None; }
    pub fn bind_area_texture(&mut self, sampler_name: &str) {
        self.bound_area_sampler = Some(sampler_name.to_string());
    }
    pub fn unbind_area_texture(&mut self) { self.bound_area_sampler = None; }
}
#[derive(Default)]
pub struct SMAAPrecomputedTexturesContainer { textures: Option<SMAAPrecomputedTextures> }
impl SMAAPrecomputedTexturesContainer {
    pub fn new() -> Self { Self::default() }
    pub fn get(&mut self, context: &Context) -> &mut SMAAPrecomputedTextures {
        let entry = self.textures.get_or_insert_with(|| SMAAPrecomputedTextures::new(context));
        entry.needed = true;
        entry
    }
}
impl CachedResourceContainer for SMAAPrecomputedTexturesContainer {
    fn reset(&mut self) {
        if let Some(t) = &mut self.textures {
            if t.needed { t.needed = false; } else { self.textures = None; }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn textures_sized_and_reset() {
        let mut c = SMAAPrecomputedTexturesContainer::new();
        assert_eq!(c.get(&Context::default()).area_texture.size(), AREA_TEXTURE_SIZE);
        c.reset(); c.reset();
        assert!(c.textures.is_none());
    }
}
