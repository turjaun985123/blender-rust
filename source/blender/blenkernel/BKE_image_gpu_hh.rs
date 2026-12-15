//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_image_gpu.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! GPU texture cache bookkeeping for images (acquire/assign/free, UDIM tile mapping).
//! Omissions: gpu::Texture and ImBuf upload; textures are handles with size/format, cache invalidation logic is modelled.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_image_gpu.hh";
pub const ORIGINAL_LINES: u32 = 113;
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct GpuTexture {
    pub handle: u64,
    pub width: i32,
    pub height: i32,
    pub premultiplied_alpha: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageGpuTextures {
    pub texture: Option<GpuTexture>,
    pub tile_mapping: Option<GpuTexture>,
    pub need_tile_mapping: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Image {
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub is_tiled: bool,
    pub has_alpha: bool,
    pub gpu_texture: Option<GpuTexture>,
    pub udim_textures: HashMap<i32, GpuTexture>,
    pub dirty_tiles: Vec<i32>,
    next_handle: u64,
}
impl Image {
    pub fn new(name: impl Into<String>, width: i32, height: i32) -> Self {
        Self { name: name.into(), width, height, next_handle: 1, ..Self::default() }
    }
    fn make_texture(&mut self, premultiplied: bool) -> GpuTexture {
        let texture = GpuTexture { handle: self.next_handle, width: self.width,
            height: self.height, premultiplied_alpha: premultiplied };
        self.next_handle += 1;
        texture
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ImageUser { pub tile: i32, pub frame: i32 }

pub fn bke_image_acquire_gpu_texture(image: &mut Image, _iuser: &ImageUser) -> Option<GpuTexture> {
    if image.gpu_texture.is_none() {
        image.gpu_texture = Some(image.make_texture(image.has_alpha));
    }
    image.gpu_texture.clone()
}
pub fn bke_image_acquire_gpu_viewer_texture(
    image: &mut Image, iuser: &ImageUser, _only_full_resolution: bool,
) -> Option<GpuTexture> {
    bke_image_acquire_gpu_texture(image, iuser)
}
pub fn bke_image_acquire_gpu_material_texture(
    image: &mut Image, iuser: &ImageUser, use_tile_mapping: bool, try_only: bool,
) -> ImageGpuTextures {
    let need_tile_mapping = use_tile_mapping && image.is_tiled;
    if try_only && image.gpu_texture.is_none() {
        return ImageGpuTextures { texture: None, tile_mapping: None, need_tile_mapping };
    }
    let texture = bke_image_acquire_gpu_texture(image, iuser);
    let tile_mapping = if need_tile_mapping {
        Some(GpuTexture { handle: u64::MAX - image.udim_textures.len() as u64,
            width: 10, height: 10, premultiplied_alpha: false })
    } else { None };
    ImageGpuTextures { texture, tile_mapping, need_tile_mapping }
}
pub fn bke_image_has_gpu_material_texture(image: &Image, _iuser: &ImageUser, use_tile_mapping: bool) -> bool {
    image.gpu_texture.is_some() && (!use_tile_mapping || !image.is_tiled
        || !image.udim_textures.is_empty())
}
pub fn bke_image_ensure_gpu_material_texture(image: &mut Image, iuser: &ImageUser, use_tile_mapping: bool) {
    let _ = bke_image_acquire_gpu_material_texture(image, iuser, use_tile_mapping, false);
}
pub fn bke_image_has_gpu_texture_premultiplied_alpha(image: &Image) -> bool {
    image.gpu_texture.as_ref().map(|t| t.premultiplied_alpha).unwrap_or(false)
}
pub fn bke_image_assign_gpu_texture(image: &mut Image, texture: GpuTexture) {
    image.gpu_texture = Some(texture);
}
pub fn bke_image_has_gpu_texture(image: &Image) -> bool { image.gpu_texture.is_some() }
pub fn bke_image_free_gpu_texture_caches(image: &mut Image) {
    image.gpu_texture = None;
    image.udim_textures.clear();
}
pub fn bke_image_free_gpu_udim_textures(image: &mut Image) { image.udim_textures.clear(); }
pub fn bke_image_free_all_gpu_texture_caches(images: &mut [Image]) {
    for image in images { bke_image_free_gpu_texture_caches(image); }
}
pub fn bke_image_free_anim_gpu_texture_caches(images: &mut [Image]) {
    bke_image_free_all_gpu_texture_caches(images);
}
pub fn bke_image_free_gpu_fallback() { /* fallback texture is process state upstream */ }
/// Flush partial updates; returns the number of tiles flushed.
pub fn bke_image_partial_update_flush(image: &mut Image, _iuser: &ImageUser) -> i64 {
    let flushed = image.dirty_tiles.len() as i64;
    image.dirty_tiles.clear();
    flushed
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acquire_and_free() {
        let mut image = Image::new("tex", 64, 64);
        image.has_alpha = true;
        let user = ImageUser::default();
        let texture = bke_image_acquire_gpu_texture(&mut image, &user).unwrap();
        assert!(texture.premultiplied_alpha);
        assert!(bke_image_has_gpu_texture(&image));
        image.dirty_tiles = vec![1001, 1002];
        assert_eq!(bke_image_partial_update_flush(&mut image, &user), 2);
        bke_image_free_gpu_texture_caches(&mut image);
        assert!(!bke_image_has_gpu_texture(&image));
    }
}
