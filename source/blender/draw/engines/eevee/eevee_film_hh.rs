//! Rust mirror of `source/blender/draw/engines/eevee/eevee_film.hh` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_film.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 422;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU textures/framebuffers and pass shader binding omitted; extent, pass-table and state logic mirrored";

pub const USE_BOX_FILTER: bool = false;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepthTest { LessEqual, GreaterEqual, Always }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DepthState { pub test_state: DepthTest, pub write: bool }
impl Default for DepthState {
    fn default() -> Self { Self { test_state: DepthTest::LessEqual, write: true } }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassStorageType { Color, Value, Cryptomatte, DenoisingDepth }

/// One render pass known to the film. Table mirrors the pass ids in
/// the shared FilmData block plus AOV / cryptomatte expansion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassInfo {
    pub name: &'static str,
    pub storage: PassStorageType,
    pub category_bit: u32,
    pub is_float3: bool,
}
pub const PASS_TABLE: &[PassInfo] = &[
    PassInfo { name: "Combined", storage: PassStorageType::Color, category_bit: 1<<1, is_float3: false },
    PassInfo { name: "Depth", storage: PassStorageType::Value, category_bit: 1<<0, is_float3: false },
    PassInfo { name: "Mist", storage: PassStorageType::Value, category_bit: 1<<0, is_float3: false },
    PassInfo { name: "Normal", storage: PassStorageType::Value, category_bit: 1<<0, is_float3: true },
    PassInfo { name: "Position", storage: PassStorageType::Value, category_bit: 1<<0, is_float3: true },
    PassInfo { name: "Vector", storage: PassStorageType::Value, category_bit: 1<<0, is_float3: false },
    PassInfo { name: "Diffuse Light", storage: PassStorageType::Color, category_bit: 1<<1, is_float3: true },
    PassInfo { name: "Diffuse Color", storage: PassStorageType::Color, category_bit: 1<<1, is_float3: true },
    PassInfo { name: "Specular Light", storage: PassStorageType::Color, category_bit: 1<<2, is_float3: true },
    PassInfo { name: "Specular Color", storage: PassStorageType::Color, category_bit: 1<<2, is_float3: true },
    PassInfo { name: "Transmission Light", storage: PassStorageType::Color, category_bit: 1<<2, is_float3: true },
    PassInfo { name: "Transmission Color", storage: PassStorageType::Color, category_bit: 1<<2, is_float3: true },
    PassInfo { name: "Volume Light", storage: PassStorageType::Color, category_bit: 1<<3, is_float3: true },
    PassInfo { name: "Emission", storage: PassStorageType::Color, category_bit: 1<<3, is_float3: true },
    PassInfo { name: "Environment", storage: PassStorageType::Color, category_bit: 1<<3, is_float3: true },
    PassInfo { name: "Shadow", storage: PassStorageType::Color, category_bit: 1<<3, is_float3: true },
    PassInfo { name: "Ambient Occlusion", storage: PassStorageType::Value, category_bit: 1<<0, is_float3: false },
    PassInfo { name: "Transparent", storage: PassStorageType::Color, category_bit: 1<<3, is_float3: false },
    PassInfo { name: "Denoising Depth", storage: PassStorageType::DenoisingDepth, category_bit: 1<<6, is_float3: false },
    PassInfo { name: "Denoising Normal", storage: PassStorageType::Value, category_bit: 1<<6, is_float3: true },
    PassInfo { name: "Denoising Roughness", storage: PassStorageType::Value, category_bit: 1<<6, is_float3: false },
    PassInfo { name: "Denoising Diffuse Albedo", storage: PassStorageType::Color, category_bit: 1<<6, is_float3: true },
    PassInfo { name: "Denoising Specular Albedo", storage: PassStorageType::Color, category_bit: 1<<6, is_float3: true },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureDesc { pub name: &'static str, pub layers: u32, pub allocated: bool }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassDesc { pub name: &'static str }

/// Mirror of `Film`: owns accumulation targets and pass bookkeeping.
#[derive(Debug, Clone)]
pub struct Film {
    pub color_accum_tx: TextureDesc,
    pub value_accum_tx: TextureDesc,
    pub depth_tx: TextureDesc,
    pub cryptomatte_tx: TextureDesc,
    pub denoising_depth_tx: TextureDesc,
    pub accumulate_ps: PassDesc,
    pub copy_ps: PassDesc,
    pub cryptomatte_post_ps: PassDesc,
    pub enabled_categories: u32,
    pub extent: [i32; 2],
    pub render_extent: [i32; 2],
    pub offset: [i32; 2],
    pub overscan: i32,
    pub scaling_factor: i32,
    pub background_opacity: f32,
    pub sample_count: u32,
    pub cryptomatte_layers: u32,
    pub aov_color_len: u32,
    pub aov_value_len: u32,
    enabled: Vec<bool>,
}
impl Default for Film {
    fn default() -> Self {
        let tx = |name| TextureDesc { name, layers: 0, allocated: false };
        Self {
            color_accum_tx: tx("color_accum_tx"), value_accum_tx: tx("value_accum_tx"),
            depth_tx: tx("depth_tx"), cryptomatte_tx: tx("cryptomatte_tx"),
            denoising_depth_tx: tx("denoising_depth_tx"),
            accumulate_ps: PassDesc { name: "Film.Accumulate" },
            copy_ps: PassDesc { name: "Film.Copy" },
            cryptomatte_post_ps: PassDesc { name: "Film.Cryptomatte.Post" },
            enabled_categories: 0, extent: [0; 2], render_extent: [0; 2],
            offset: [0; 2], overscan: 0, scaling_factor: 1,
            background_opacity: 1.0, sample_count: 0, cryptomatte_layers: 0,
            aov_color_len: 0, aov_value_len: 0,
            enabled: vec![false; PASS_TABLE.len()],
        }
    }
}
impl Film {
    pub fn init(&mut self, extent: [i32; 2], overscan: i32, scaling_factor: i32) {
        self.extent = extent;
        self.overscan = overscan.max(0);
        self.scaling_factor = scaling_factor.max(1);
        self.render_extent = self.film_extent_get();
        self.sample_count = 0;
    }
    pub fn is_valid_render_extent(&self) -> bool {
        self.render_extent[0] > 0 && self.render_extent[1] > 0
    }
    /// Film extent includes overscan border on every side.
    pub fn film_extent_get(&self) -> [i32; 2] {
        [self.extent[0] + 2 * self.overscan, self.extent[1] + 2 * self.overscan]
    }
    pub fn film_offset_get(&self) -> [i32; 2] { [self.overscan, self.overscan] }
    pub fn display_extent_get(&self) -> [i32; 2] { self.extent }
    pub fn render_extent_get(&self) -> [i32; 2] { self.render_extent }
    pub fn render_extent_original_get(&self) -> [i32; 2] {
        [self.render_extent[0] * self.scaling_factor,
         self.render_extent[1] * self.scaling_factor]
    }
    pub fn render_overscan_get(&self) -> i32 { self.overscan }
    pub fn overscan_pixels_get(&self, percent: f32) -> i32 {
        let max_dim = self.extent[0].max(self.extent[1]) as f32;
        (max_dim * percent / 100.0).ceil() as i32
    }
    pub fn scaling_factor_get(&self) -> i32 { self.scaling_factor }
    pub fn background_opacity_get(&self) -> f32 { self.background_opacity }
    pub fn enable_pass(&mut self, name: &str) -> Option<usize> {
        let idx = PASS_TABLE.iter().position(|p| p.name == name)?;
        self.enabled[idx] = true;
        self.enabled_categories |= PASS_TABLE[idx].category_bit;
        Some(idx)
    }
    pub fn pass_id_get(&self, name: &str) -> i32 {
        // Id is the rank among enabled passes of the same storage type.
        let Some(idx) = PASS_TABLE.iter().position(|p| p.name == name) else { return -1 };
        if !self.enabled[idx] { return -1; }
        let storage = PASS_TABLE[idx].storage;
        PASS_TABLE[..idx].iter().zip(&self.enabled[..idx])
            .filter(|(p, e)| **e && p.storage == storage).count() as i32
    }
    pub fn pass_storage_type(name: &str) -> Option<PassStorageType> {
        PASS_TABLE.iter().find(|p| p.name == name).map(|p| p.storage)
    }
    pub fn pass_is_float3(name: &str) -> bool {
        PASS_TABLE.iter().find(|p| p.name == name).map(|p| p.is_float3).unwrap_or(false)
    }
    pub fn color_len(&self) -> u32 {
        PASS_TABLE.iter().zip(&self.enabled)
            .filter(|(p, e)| **e && p.storage == PassStorageType::Color).count() as u32
            + self.aov_color_len
    }
    pub fn value_len(&self) -> u32 {
        PASS_TABLE.iter().zip(&self.enabled)
            .filter(|(p, e)| **e && p.storage == PassStorageType::Value).count() as u32
            + self.aov_value_len
    }
    pub fn cryptomatte_layer_len_get(&self, samples_per_layer: u32) -> u32 {
        // Each layer stores pairs; sample count is rounded to even.
        let even = samples_per_layer + (samples_per_layer % 2);
        self.cryptomatte_layers * (even / 2)
    }
    /// Sub-pixel jitter for sample `i` (Halton-like low-discrepancy).
    pub fn pixel_jitter_get(&self, sample_index: u32) -> [f32; 2] {
        fn radical_inverse(mut i: u32, base: u32) -> f32 {
            let mut f = 1.0f32; let mut r = 0.0f32;
            while i > 0 { f /= base as f32; r += f * (i % base) as f32; i /= base; }
            r
        }
        let i = sample_index + 1;
        [radical_inverse(i, 2) - 0.5, radical_inverse(i, 3) - 0.5]
    }
    pub fn accumulate_sample(&mut self) { self.sample_count += 1; }
    pub fn reset_accumulation(&mut self) { self.sample_count = 0; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extents_and_ids() {
        let mut f = Film::default();
        f.init([1920, 1080], 8, 1);
        assert_eq!(f.film_extent_get(), [1936, 1096]);
        assert!(f.is_valid_render_extent());
        f.enable_pass("Combined"); f.enable_pass("Emission");
        assert_eq!(f.pass_id_get("Emission"), 1);
        assert_eq!(f.pass_id_get("Mist"), -1);
        assert_eq!(f.color_len(), 2);
    }
    #[test]
    fn jitter_in_range() {
        let f = Film::default();
        for i in 0..64 {
            let j = f.pixel_jitter_get(i);
            assert!(j[0].abs() <= 0.5 && j[1].abs() <= 0.5);
        }
    }
}
