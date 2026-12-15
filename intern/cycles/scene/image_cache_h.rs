//! Rust mirror of upstream `intern/cycles/scene/image_cache.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/image_cache.h";
pub const ORIGINAL_LINES: u32 = 220;
pub const STATUS: &str = "written-partial: device images are occupancy records, no device allocation";

//! Image cache declaration: eviction stats and tiled device images.
use std::collections::{HashMap, HashSet};
pub const TILE_IMAGE_MAX_TILES: i32 = 64;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum ImageDataType {
    #[default] Float4 = 0, Byte4 = 1, Half4 = 2, Float = 3, Byte = 4,
    Half = 5, Ushort4 = 6, Ushort = 7, NanovdbFloat = 8,
    NanovdbFloat3 = 9, NanovdbFloat4 = 10, NanovdbFpn = 11,
    NanovdbFp16 = 12, NanovdbEmpty = 13 }
impl ImageDataType {
    pub fn is_nanovdb(&self) -> bool {
        (*self as i32) >= 8 && (*self as i32) <= 13 }
    pub fn channels(&self) -> i32 {
        match self {
            Self::Float4 | Self::Byte4 | Self::Half4 | Self::Ushort4
            | Self::NanovdbFloat4 => 4,
            Self::NanovdbFloat3 => 3,
            Self::NanovdbEmpty => 0,
            _ => 1,
        }
    }
}
/// Eviction statistics (`ImageCacheStats`); upstream mutex omitted,
/// callers here hold `&mut`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImageCacheStats {
    pub evicted_mask: Vec<u8>,
    pub current_loaded: i64, pub current_tiled_bytes: i64,
    pub total_loaded: i64, pub total_evicted: i64, pub total_reloaded: i64,
    pub peak_loaded: i64, pub peak_tiled_bytes: i64,
}
/// Key grouping tiles into one device image (`DeviceImageKey`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DeviceImageKey {
    pub data_type: i32, pub interpolation: i32, pub tile_size: i32 }
impl DeviceImageKey {
    pub fn hash(&self) -> u64 {
        // FNV-style mix standing in for hash_uint3.
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for v in [self.data_type, self.interpolation, self.tile_size] {
            h ^= v as u32 as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        h
    }
}
/// Device image record with tile occupancy bitmask.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeviceImage {
    pub data_type: i32, pub interpolation: i32, pub extension: i32,
    pub width: i64, pub height: i64, pub depth: i64,
    pub tile_size: i32, pub occupancy: u64, pub is_tiled: bool,
    pub image_info_id: u32, pub modified: bool,
}
impl DeviceImage {
    pub fn key(&self) -> DeviceImageKey {
        DeviceImageKey { data_type: self.data_type,
            interpolation: self.interpolation, tile_size: self.tile_size } }
    pub fn memory_bytes(&self) -> i64 {
        let ch = 4i64;
        let elem = match self.data_type { 0 => 4, 2 | 6 | 7 => 2, _ => 1 };
        self.width.max(0) * self.height.max(0) * self.depth.max(1) * ch * elem
    }
}
/// Kernel tile descriptor record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KernelTileDescriptor {
    pub image_index: i32, pub tile_index: i32, pub loaded: bool }
pub const KERNEL_TILE_LOAD_NONE: u32 = u32::MAX;
/// `ImageCache` record.
#[derive(Clone, Debug, Default)]
pub struct ImageCache {
    pub images: Vec<Option<DeviceImage>>,
    pub images_first_free: HashMap<DeviceImageKey, usize>,
    pub deferred_updates: HashSet<usize>,
    pub stats: ImageCacheStats,
}
impl ImageCache {
    pub fn new() -> Self { Self::default() }
    pub fn get_stats(&self) -> &ImageCacheStats { &self.stats }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn key_and_types() {
        assert_eq!(TILE_IMAGE_MAX_TILES, 64);
        assert!(ImageDataType::NanovdbFloat.is_nanovdb());
        assert_eq!(ImageDataType::Float4.channels(), 4);
        let img = DeviceImage { width: 2, height: 2, ..Default::default() };
        assert_eq!(img.memory_bytes(), 2*2*4*4);
        assert_ne!(DeviceImageKey::default().hash(), 0);
    }
}
