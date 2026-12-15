//! Fog glow kernel resource declaration.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/COM_fog_glow_kernel.hh";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written-partial: declarations with CPU stand-in compute; GPU/external data sources omitted";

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
pub struct FogGlowKernelKey {
    pub kernel_size: i32,
    pub spatial_size: [i32; 2],
    pub field_of_view: f32,
}
impl FogGlowKernelKey {
    pub fn new(kernel_size: i32, spatial_size: [i32; 2], field_of_view: f32) -> Self { Self { kernel_size, spatial_size, field_of_view } }
    pub fn hash(&self) -> u64 {
        let mut h = 0u64;
        h = hash_combine(h, self.kernel_size as u64);
        h = hash_combine(h, (self.spatial_size[0] as u64) << 32 | self.spatial_size[1] as u32 as u64);
        h = hash_combine(h, hash_f32(self.field_of_view));
        h
    }
}
impl Eq for FogGlowKernelKey {}
impl std::hash::Hash for FogGlowKernelKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { state.write_u64(FogGlowKernelKey::hash(self)); }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex32 { pub re: f32, pub im: f32 }
#[derive(Clone, Debug)]
pub struct FogGlowKernel {
    pub needed: bool, frequencies: Vec<Complex32>, normalization_factor: f32,
    pub kernel_size: i32, pub spatial_size: [i32; 2],
}
impl FogGlowKernel {
    pub fn new(kernel_size: i32, spatial_size: [i32; 2], field_of_view: f32) -> Self {
        // Frequency-domain kernel evaluated in the intern implementation;
        // storage is sized for the padded spatial extent here.
        let n = (spatial_size[0].max(0) * spatial_size[1].max(0)) as usize;
        let _ = field_of_view;
        Self { needed: true, frequencies: vec![Complex32::default(); n],
               normalization_factor: 1.0, kernel_size, spatial_size }
    }
    pub fn frequencies(&self) -> &[Complex32] { &self.frequencies }
    pub fn frequencies_mut(&mut self) -> &mut [Complex32] { &mut self.frequencies }
    pub fn normalization_factor(&self) -> f32 { self.normalization_factor }
    pub fn set_normalization_factor(&mut self, v: f32) { self.normalization_factor = v; }
}

#[derive(Default)]
pub struct FogGlowKernelContainer { map: std::collections::HashMap<FogGlowKernelKey, FogGlowKernel> }
impl FogGlowKernelContainer {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn get(&mut self, kernel_size: i32, spatial_size: [i32; 2], field_of_view: f32) -> &mut FogGlowKernel {
        let key = FogGlowKernelKey::new(kernel_size, spatial_size, field_of_view);
        let entry = self.map.entry(key).or_insert_with(|| FogGlowKernel::new(kernel_size, spatial_size, field_of_view));
        entry.needed = true;
        entry
    }
}
impl CachedResourceContainer for FogGlowKernelContainer {
    fn reset(&mut self) {
        self.map.retain(|_, v| v.needed);
        for v in self.map.values_mut() { v.needed = false; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn storage_sized() {
        let k = FogGlowKernel::new(16, [32, 32], 0.5);
        assert_eq!(k.frequencies().len(), 1024);
    }
}
