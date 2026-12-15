//! Rust mirror of upstream `intern/cycles/scene/image.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/image.cpp";
pub const ORIGINAL_LINES: u32 = 943;
pub const STATUS: &str = "written-partial: device/scene are stand-in records; loader decode via closures";

//! Image manager implementation: handles, UDIM, device update plan.
use std::collections::HashSet;
pub const KERNEL_IMAGE_NONE: i32 = i32::MAX;
#[derive(Clone, Debug, PartialEq)]
pub struct ImageParams {
    pub animated: bool, pub interpolation: i32, pub extension: i32,
    pub alpha_type: i32, pub colorspace: String, pub frame: f32 }
impl Default for ImageParams {
    fn default() -> Self {
        Self { animated: false, interpolation: 0, extension: 2,
            alpha_type: 4, colorspace: "scene_linear".into(), frame: 0.0 } } }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageMetaData {
    pub width: i32, pub height: i32, pub channels: i32,
    pub data_type: i32, pub tile_size: i32, pub is_tiled: bool,
    pub is_vdb: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct ImageSingle {
    pub users: i32, pub need_load: bool, pub image_texture_id: i32,
    pub params: ImageParams, pub metadata: ImageMetaData,
    pub loader_name: String, pub loader_kind: String,
    pub need_metadata: bool, pub builtin: bool, pub miplevel_offset: i32,
    pub has_vdb_memory: bool }
impl Default for ImageSingle {
    fn default() -> Self {
        Self { users: 0, need_load: true,
            image_texture_id: KERNEL_IMAGE_NONE,
            params: ImageParams::default(),
            metadata: ImageMetaData::default(), loader_name: String::new(),
            loader_kind: String::new(), need_metadata: true,
            builtin: false, miplevel_offset: 0, has_vdb_memory: false } } }
#[derive(Clone, Debug, PartialEq)]
pub struct ImageUdim {
    pub users: i32, pub need_load: bool, pub id: i32,
    pub tiles: Vec<(i32, usize)> }
impl Default for ImageUdim {
    fn default() -> Self {
        Self { users: 0, need_load: true, id: KERNEL_IMAGE_NONE,
               tiles: Vec::new() } } }
/// Handle into the manager (single or UDIM index).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageHandle {
    pub single: Option<usize>, pub udim: Option<usize> }
impl ImageHandle {
    pub fn empty(&self) -> bool {
        self.single.is_none() && self.udim.is_none() }
    pub fn clear(&mut self, manager: &mut ImageManager) {
        if let Some(i) = self.single.take() {
            manager.images[i].users -= 1; }
        if let Some(i) = self.udim.take() {
            let tiles = manager.image_udims[i].tiles.clone();
            manager.image_udims[i].users -= 1;
            for (_, single) in tiles { manager.images[single].users -= 1; }
        }
    }
    pub fn num_tiles(&self, manager: &ImageManager) -> i32 {
        if self.empty() { 0 }
        else if let Some(u) = self.udim {
            manager.image_udims[u].tiles.len() as i32
        } else { 1 }
    }
    pub fn kernel_id(&self, manager: &ImageManager) -> i32 {
        if let Some(s) = self.single {
            manager.images[s].image_texture_id
        } else if let Some(u) = self.udim {
            manager.image_udims[u].id
        } else { KERNEL_IMAGE_NONE }
    }
    pub fn add_to_set(&self, manager: &ImageManager,
                      set: &mut HashSet<usize>) {
        if let Some(s) = self.single { set.insert(s); }
        if let Some(u) = self.udim {
            for (_, single) in &manager.image_udims[u].tiles {
                set.insert(*single); } }
    }
}
/// UDIM tiles encoded in a filename (`<UDIM>` or 4-digit tile).
pub fn image_udim_tiles(filename: &str) -> Vec<i32> {
    // Upstream scans for existing files; here the pattern itself is
    // reported as the canonical 1001 tile when present.
    if filename.contains("<UDIM>") || filename.contains("<udim>") {
        return vec![1001]; }
    Vec::new()
}
pub fn udim_tile_uv(tile: i32) -> (i32, i32) {
    ((tile - 1001) % 10, (tile - 1001) / 10) }
#[derive(Clone, Debug, PartialEq)]
pub struct ImageManager {
    pub need_update: bool, pub animation_frame: i32,
    pub images: Vec<ImageSingle>, pub image_udims: Vec<ImageUdim>,
    pub num_udim_tiles: i32, pub use_texture_cache: bool,
    pub auto_texture_cache: bool, pub texture_cache_path: String,
    pub load_failure_num: i32, pub tx_failure_num: i32,
    pub texture_limit: i32,
}
impl Default for ImageManager {
    fn default() -> Self {
        Self { need_update: true, animation_frame: 0, images: Vec::new(),
            image_udims: Vec::new(), num_udim_tiles: 0,
            use_texture_cache: true, auto_texture_cache: false,
            texture_cache_path: String::new(), load_failure_num: 0,
            tx_failure_num: 0, texture_limit: 0 } } }
impl ImageManager {
    pub fn new(use_texture_cache: bool, auto_texture_cache: bool,
               texture_cache_path: String) -> Self {
        Self { use_texture_cache, auto_texture_cache, texture_cache_path,
               ..Default::default() } }
    pub fn set_animation_frame_update(&mut self, frame: i32) -> bool {
        if frame == self.animation_frame { return false; }
        self.animation_frame = frame;
        let mut any = false;
        for img in self.images.iter_mut() {
            if img.params.animated {
                img.need_metadata = true;
                img.need_load = true;
                any = true;
            }
        }
        if any { self.need_update = true; }
        any
    }
    pub fn load_image_metadata<F: FnMut(&ImageSingle) -> Option<ImageMetaData>>(
        &mut self, index: usize, mut load: F) {
        if !self.images[index].need_metadata { return; }
        match load(&self.images[index]) {
            Some(md) => {
                self.images[index].metadata = md;
                self.images[index].need_metadata = false;
            }
            None => { self.load_failure_num += 1; }
        }
    }
    fn add_image_texture(&mut self, loader_name: String,
        loader_kind: String, params: &ImageParams, builtin: bool) -> usize {
        // Dedupe on loader identity + params, like upstream equals().
        for (i, img) in self.images.iter().enumerate() {
            if img.loader_name == loader_name
                && img.loader_kind == loader_kind
                && &img.params == params && img.builtin == builtin {
                return i;
            }
        }
        let index = self.images.len();
        self.images.push(ImageSingle {
            image_texture_id: index as i32, params: params.clone(),
            loader_name, loader_kind, builtin, ..Default::default() });
        self.need_update = true;
        index
    }
    pub fn add_image(&mut self, filename: &str, params: &ImageParams)
        -> ImageHandle {
        let tiles = image_udim_tiles(filename);
        if tiles.is_empty() {
            let i = self.add_image_texture(filename.into(), "oiio".into(),
                                           params, false);
            self.images[i].users += 1;
            ImageHandle { single: Some(i), udim: None }
        } else {
            self.add_image_tiles(filename, params, &tiles)
        }
    }
    pub fn add_image_tiles(&mut self, filename: &str,
        params: &ImageParams, tiles: &[i32]) -> ImageHandle {
        let mut entries = Vec::new();
        for tile in tiles {
            let name = filename.replace("<UDIM>", &tile.to_string())
                .replace("<udim>", &tile.to_string());
            let i = self.add_image_texture(name, "oiio".into(), params,
                                           false);
            self.images[i].users += 1;
            entries.push((*tile, i));
        }
        self.num_udim_tiles += entries.len() as i32;
        let index = self.image_udims.len();
        self.image_udims.push(ImageUdim {
            users: 1, id: -(index as i32) - 1, tiles: entries,
            ..Default::default() });
        ImageHandle { single: None, udim: Some(index) }
    }
    pub fn add_image_loader(&mut self, loader_name: &str,
        loader_kind: &str, params: &ImageParams, builtin: bool)
        -> ImageHandle {
        let i = self.add_image_texture(loader_name.into(),
                                       loader_kind.into(), params, builtin);
        self.images[i].users += 1;
        ImageHandle { single: Some(i), udim: None }
    }
    /// Device update plan: indices needing load, UDIM refresh flag.
    pub fn device_update(&mut self) -> (Vec<usize>, bool) {
        let mut load = Vec::new();
        for (i, img) in self.images.iter_mut().enumerate() {
            if img.users > 0 && img.need_load {
                load.push(i);
                img.need_load = false;
            }
        }
        let udims = !self.image_udims.is_empty();
        self.need_update = false;
        (load, udims)
    }
    pub fn device_load_images(&mut self, images: &HashSet<usize>)
        -> Vec<usize> {
        let mut loaded: Vec<usize> = images.iter().copied()
            .filter(|i| self.images[*i].need_load).collect();
        loaded.sort_unstable();
        for i in &loaded { self.images[*i].need_load = false; }
        loaded
    }
    pub fn device_load_builtin(&mut self) -> Vec<usize> {
        let mut out = Vec::new();
        for (i, img) in self.images.iter_mut().enumerate() {
            if img.builtin && img.need_load {
                img.need_load = false; out.push(i); } }
        out
    }
    pub fn device_free_builtin(&mut self) {
        for img in self.images.iter_mut() {
            if img.builtin { img.need_load = true; } } }
    pub fn device_free(&mut self) {
        for img in self.images.iter_mut() { img.need_load = true; }
        self.need_update = true;
    }
    pub fn evict_unused(&mut self) -> usize {
        let mut evicted = 0;
        for img in self.images.iter_mut() {
            if img.users <= 0 && !img.need_load {
                img.need_load = true; evicted += 1; } }
        evicted
    }
    /// (num images, num udim tiles, loaded bytes estimate).
    pub fn collect_statistics(&self) -> (usize, i32, i64) {
        let bytes: i64 = self.images.iter()
            .filter(|i| !i.need_load)
            .map(|i| i.metadata.width as i64 * i.metadata.height as i64
                 * i.metadata.channels.max(1) as i64 * 4)
            .sum();
        (self.images.len(), self.num_udim_tiles, bytes)
    }
    pub fn tag_update(&mut self) { self.need_update = true; }
    pub fn need_update(&self) -> bool { self.need_update }
    pub fn get_use_texture_cache(&self) -> bool { self.use_texture_cache }
    pub fn get_auto_texture_cache(&self) -> bool { self.auto_texture_cache }
    /// Drain failure counters for reporting.
    pub fn report_failures(&mut self) -> (i32, i32) {
        let out = (self.load_failure_num, self.tx_failure_num);
        self.load_failure_num = 0;
        self.tx_failure_num = 0;
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn add_dedupe_udim() {
        let mut m = ImageManager::default();
        let p = ImageParams::default();
        let a = m.add_image("/a/b.exr", &p);
        let b = m.add_image("/a/b.exr", &p);
        assert_eq!(a, b);
        assert_eq!(m.images.len(), 1);
        assert_eq!(m.images[0].users, 2);
        let u = m.add_image_tiles("/a/<UDIM>.exr", &p, &[1001, 1002]);
        assert_eq!(u.num_tiles(&m), 2);
        assert_eq!(udim_tile_uv(1011), (0, 1));
        let (load, udims) = m.device_update();
        assert_eq!(load.len(), 3); assert!(udims);
        assert!(!m.need_update());
    }
    #[test] fn animation_frame() {
        let mut m = ImageManager::default();
        let mut p = ImageParams::default(); p.animated = true;
        m.add_image("/a/b.exr", &p);
        m.device_update();
        assert!(m.set_animation_frame_update(3));
        assert!(!m.set_animation_frame_update(3));
    }
}
