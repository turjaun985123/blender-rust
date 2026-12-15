//! Rust mirror of upstream `intern/cycles/scene/image.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/image.h";
pub const ORIGINAL_LINES: u32 = 240;
pub const STATUS: &str = "written-partial: loaders/device held as stand-in records";

//! Image parameters, handle, texture entries and manager declaration.
use std::sync::atomic::AtomicI32;
pub const KERNEL_IMAGE_NONE: i32 = i32::MAX;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum InterpolationType {
    #[default] Linear = 0, Closest = 1, Cubic = 2, Smart = 3, None = 255 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum ExtensionType { Repeat = 0, Extend = 1, #[default] Clip = 2, Mirror = 3 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum ImageAlphaType {
    Unassociated = 0, Associated = 1, ChannelPacked = 2, Ignore = 3,
    #[default] Auto = 4 }
pub const COLORSPACE_SCENE_LINEAR: &str = "scene_linear";
/// `ImageParams` with upstream defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageParams {
    pub animated: bool, pub interpolation: InterpolationType,
    pub extension: ExtensionType, pub alpha_type: ImageAlphaType,
    pub colorspace: String, pub frame: f32,
}
impl Default for ImageParams {
    fn default() -> Self {
        Self { animated: false, interpolation: InterpolationType::Linear,
            extension: ExtensionType::Clip, alpha_type: ImageAlphaType::Auto,
            colorspace: COLORSPACE_SCENE_LINEAR.into(), frame: 0.0 } }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageMetaData {
    pub width: i32, pub height: i32, pub depth: i32, pub channels: i32,
    pub data_type: i32, pub tile_size: i32, pub is_tiled: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageTextureKind { #[default] Single, Udim }
/// Base entry fields (`ImageTexture`).
#[derive(Debug)]
pub struct ImageTexture {
    pub users: AtomicI32, pub kind: ImageTextureKind, pub need_load: bool,
}
impl Default for ImageTexture {
    fn default() -> Self {
        Self { users: AtomicI32::new(0), kind: ImageTextureKind::Single,
               need_load: true } }
}
/// Single image entry (`ImageSingle`); loader is a name/kind record.
#[derive(Debug)]
pub struct ImageSingle {
    pub base: ImageTexture,
    pub image_texture_id: i32, pub params: ImageParams,
    pub metadata: ImageMetaData, pub loader_name: String,
    pub loader_kind: String, pub need_metadata: bool, pub builtin: bool,
    pub miplevel_offset: i32, pub has_vdb_memory: bool,
}
impl Default for ImageSingle {
    fn default() -> Self {
        Self { base: ImageTexture::default(),
            image_texture_id: KERNEL_IMAGE_NONE,
            params: ImageParams::default(), metadata: ImageMetaData::default(),
            loader_name: String::new(), loader_kind: String::new(),
            need_metadata: true, builtin: false, miplevel_offset: 0,
            has_vdb_memory: false } }
}
/// UDIM entry (`ImageUDIM`): tile number to single-image index.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageUdim {
    pub id: i32, pub tiles: Vec<(i32, usize)>, pub users: i32,
    pub need_load: bool,
}
impl Default for ImageUdim {
    fn default() -> Self {
        Self { id: KERNEL_IMAGE_NONE, tiles: Vec::new(), users: 0,
               need_load: true } }
}
/// Reference-counted handle (`ImageHandle`) as an index record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageHandle {
    pub single: Option<usize>, pub udim: Option<usize>,
}
impl ImageHandle {
    pub fn empty(&self) -> bool { self.single.is_none() && self.udim.is_none() }
    pub fn clear(&mut self) { *self = Self::default(); }
}
/// `ImageManager` record; behaviour in the `.cpp` mirror.
#[derive(Debug)]
pub struct ImageManager {
    pub need_update: bool, pub animation_frame: i32,
    pub images: Vec<ImageSingle>, pub image_udims: Vec<ImageUdim>,
    pub num_udim_tiles: i32, pub use_texture_cache: bool,
    pub auto_texture_cache: bool, pub texture_cache_path: String,
    pub load_failure_num: AtomicI32, pub tx_failure_num: AtomicI32,
}
impl Default for ImageManager {
    fn default() -> Self {
        Self { need_update: true, animation_frame: 0, images: Vec::new(),
            image_udims: Vec::new(), num_udim_tiles: 0,
            use_texture_cache: true, auto_texture_cache: false,
            texture_cache_path: String::new(),
            load_failure_num: AtomicI32::new(0),
            tx_failure_num: AtomicI32::new(0) } }
}
impl ImageManager {
    pub fn new() -> Self { Self::default() }
    pub fn tag_update(&mut self) { self.need_update = true; }
    pub fn need_update(&self) -> bool { self.need_update }
    pub fn get_use_texture_cache(&self) -> bool { self.use_texture_cache }
    pub fn get_auto_texture_cache(&self) -> bool { self.auto_texture_cache }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults() {
        let p = ImageParams::default();
        assert_eq!(p.interpolation, InterpolationType::Linear);
        assert_eq!(p.extension, ExtensionType::Clip);
        assert_eq!(ImageSingle::default().image_texture_id, i32::MAX);
        let m = ImageManager::new();
        assert!(m.get_use_texture_cache() && !m.get_auto_texture_cache());
        assert!(ImageHandle::default().empty());
    }
}
