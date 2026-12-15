//! Rust mirror of upstream `intern/cycles/scene/image_loader.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/image_loader.h";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written";

//! Image loader base declaration: parameters and loader trait.
use std::sync::atomic::AtomicI32;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum ImageAlphaType {
    Unassociated = 0, Associated = 1, ChannelPacked = 2, Ignore = 3,
    #[default] Auto = 4,
}
pub const IMAGE_ALPHA_NUM_TYPES: i32 = 5;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum ExtensionType { Repeat = 0, Extend = 1, #[default] Clip = 2, Mirror = 3 }
pub const EXTENSION_NUM_TYPES: i32 = 4;
/// Metadata record filled by `load_metadata` (stand-in).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageMetaData {
    pub width: i32, pub height: i32, pub depth: i32, pub channels: i32,
    pub data_type: i32, pub tile_size: i32, pub is_tiled: bool,
    pub is_compressible_as_srgb: bool, pub colorspace: String,
    pub alpha_type: ImageAlphaType, pub use_alpha: bool,
}
impl ImageMetaData {
    pub fn num_pixels(&self) -> i64 {
        (self.width.max(0) as i64) * (self.height.max(0) as i64)
            * (self.depth.max(1) as i64)
    }
}
/// Parameters for image loading (`ImageLoaderParams`); upstream holds
/// references to shared failure counters, mirrored with atomics.
#[derive(Debug)]
pub struct ImageLoaderParams {
    pub use_texture_cache: bool,
    pub auto_texture_cache: bool,
    pub texture_cache_path: String,
    pub colorspace: String,
    pub alpha_type: ImageAlphaType,
    pub load_failure_num: AtomicI32,
    pub tx_failure_num: AtomicI32,
    pub metadata_incomplete: bool,
}
impl Default for ImageLoaderParams {
    fn default() -> Self {
        Self { use_texture_cache: true, auto_texture_cache: true,
               texture_cache_path: String::new(), colorspace: String::new(),
               alpha_type: ImageAlphaType::Auto,
               load_failure_num: AtomicI32::new(0),
               tx_failure_num: AtomicI32::new(0), metadata_incomplete: false }
    }
}
/// Tile request passed to `load_pixels_tile`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TileRequest {
    pub miplevel: i32, pub x: i64, pub y: i64, pub w: i64, pub h: i64,
    pub x_stride: i64, pub y_stride: i64, pub padding: i64,
    pub extension: ExtensionType,
}
/// Loader trait (`ImageLoader`): subclassed per image source.
pub trait ImageLoader {
    fn load_metadata(&mut self, metadata: &mut ImageMetaData,
                     params: &ImageLoaderParams) -> bool;
    fn load_pixels(&mut self, metadata: &ImageMetaData, pixels: &mut [u8]) -> bool;
    fn load_pixels_tile(&mut self, _metadata: &ImageMetaData,
                        _tile: &TileRequest, _pixels: &mut [u8]) -> bool { false }
    fn name(&self) -> String;
    fn get_tile_number(&self) -> i32 { 0 }
    fn cleanup(&mut self) {}
    fn equals(&self, other: &dyn ImageLoader) -> bool;
    fn is_vdb_loader(&self) -> bool { false }
    /// Discriminant used by the static equality check (upstream `typeid`).
    fn loader_kind(&self) -> &'static str;
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults() {
        let p = ImageLoaderParams::default();
        assert!(p.use_texture_cache && p.auto_texture_cache);
        assert_eq!(p.alpha_type, ImageAlphaType::Auto);
        let m = ImageMetaData { width: 4, height: 2, ..Default::default() };
        assert_eq!(m.num_pixels(), 8);
    }
}
