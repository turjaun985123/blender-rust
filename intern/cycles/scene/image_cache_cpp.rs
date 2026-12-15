//! Rust mirror of upstream `intern/cycles/scene/image_cache.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/image_cache.cpp";
pub const ORIGINAL_LINES: u32 = 1020;
pub const STATUS: &str = "written-partial: device allocation/copy are records; pixel decode via caller loader closure; parallel tile loads sequential";

//! Image cache implementation: stats, tile allocation, eviction.
use std::collections::{HashMap, HashSet};
pub const TILE_IMAGE_MAX_TILES: usize = 64;
pub const KERNEL_IMAGE_NONE: i32 = i32::MAX;
pub const KERNEL_TILE_LOAD_NONE: u32 = u32::MAX;
pub const INTERPOLATION_CLOSEST: i32 = 1;
/// Eviction statistics (`ImageCacheStats`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImageCacheStats {
    pub evicted_mask: Vec<u8>, pub current_loaded: i64,
    pub current_tiled_bytes: i64, pub total_loaded: i64,
    pub total_evicted: i64, pub total_reloaded: i64,
    pub peak_loaded: i64, pub peak_tiled_bytes: i64 }
impl ImageCacheStats {
    pub fn reset(&mut self) { *self = Self::default(); }
    pub fn resize(&mut self, size: usize) {
        if size > self.evicted_mask.len() {
            self.evicted_mask.resize(size, 0); } }
    pub fn clear_range(&mut self, begin: usize, end: usize) {
        let end = end.min(self.evicted_mask.len());
        for i in begin..end { self.evicted_mask[i] = 0; } }
    pub fn load_tile(&mut self, bit_index: usize) {
        self.total_loaded += 1;
        self.current_loaded += 1;
        self.peak_loaded = self.peak_loaded.max(self.current_loaded);
        if bit_index < self.evicted_mask.len()
            && self.evicted_mask[bit_index] != 0 {
            self.evicted_mask[bit_index] = 0;
            self.total_reloaded += 1;
        }
    }
    pub fn evict_tile(&mut self, bit_index: usize) {
        if bit_index >= self.evicted_mask.len() {
            self.evicted_mask.resize(bit_index + 1, 0); }
        self.evicted_mask[bit_index] = 1;
        self.total_evicted += 1;
        self.current_loaded -= 1;
    }
    pub fn add_tiled_bytes(&mut self, bytes: usize) {
        self.current_tiled_bytes += bytes as i64;
        self.peak_tiled_bytes =
            self.peak_tiled_bytes.max(self.current_tiled_bytes); }
    pub fn remove_tiled_bytes(&mut self, bytes: usize) {
        self.current_tiled_bytes -= bytes as i64; }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DeviceImageKey {
    pub data_type: i32, pub interpolation: i32, pub tile_size: i32 }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeviceImage {
    pub data_type: i32, pub interpolation: i32, pub extension: i32,
    pub width: i64, pub height: i64, pub occupancy: u64,
    pub host_mapped: bool, pub pixels: Vec<u8> }
impl DeviceImage {
    pub fn key(&self) -> DeviceImageKey {
        DeviceImageKey { data_type: self.data_type,
            interpolation: self.interpolation,
            tile_size: self.height as i32 } }
    pub fn pixel_bytes(&self) -> usize {
        match self.data_type { 0 => 16, 2 | 6 => 8, 3 => 4, 5 | 7 => 2,
                               _ => 4 } }
    pub fn memory_bytes(&self) -> usize {
        (self.width.max(0) * self.height.max(0)) as usize
            * self.pixel_bytes() }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageMetaData {
    pub width: i32, pub height: i32, pub channels: i32,
    pub data_type: i32, pub tile_size: i32, pub is_tiled: bool }
impl ImageMetaData {
    pub fn pixel_memory_size(&self) -> usize {
        match self.data_type { 0 => 16, 2 | 6 => 8, 3 => 4, 5 | 7 => 2,
                               _ => 4 } }
}
/// Kernel image texture record (tile fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KernelImageTexture {
    pub width: i32, pub height: i32, pub interpolation: i32,
    pub image_info_id: i32, pub tile_size_shift: i32,
    pub tile_descriptor_offset: u32, pub tile_levels: i32,
    pub tile_num: i32 }
impl Default for KernelImageTexture {
    fn default() -> Self {
        Self { width: 0, height: 0, interpolation: 0,
            image_info_id: KERNEL_IMAGE_NONE, tile_size_shift: 0,
            tile_descriptor_offset: KERNEL_TILE_LOAD_NONE,
            tile_levels: 0, tile_num: 0 } } }
pub fn image_dimension_at_mip_level(dim: i32, miplevel: i32) -> i32 {
    (dim >> miplevel).max(1) }
fn divide_up(a: i32, b: i32) -> i32 { (a + b - 1) / b }
/// Tile descriptor: packed (image_info_id, tile slot) or NONE.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TileDescriptor(pub u32);
impl TileDescriptor {
    pub fn loaded(&self) -> bool { self.0 != KERNEL_TILE_LOAD_NONE }
    pub fn image_info_id(&self) -> usize { (self.0 >> 6) as usize }
    pub fn slot(&self) -> usize { (self.0 & 63) as usize }
    pub fn pack(image_info_id: usize, slot: usize) -> Self {
        Self(((image_info_id as u32) << 6) | slot as u32) }
}
#[derive(Clone, Debug, Default)]
pub struct ImageCache {
    pub images: Vec<Option<DeviceImage>>,
    pub images_first_free: HashMap<DeviceImageKey, usize>,
    pub deferred_updates: HashSet<usize>,
    pub tile_descriptors: Vec<TileDescriptor>,
    pub tile_access_state: Vec<u8>,
    pub stats: ImageCacheStats,
}
pub const KERNEL_TILE_ACCESS_NONE: u8 = 0;
pub const KERNEL_TILE_ACCESS_USED: u8 = 1;
impl ImageCache {
    pub fn new() -> Self { Self::default() }
    pub fn device_free(&mut self) {
        self.images.clear(); self.images_first_free.clear();
        self.tile_descriptors.clear(); self.tile_access_state.clear();
        self.deferred_updates.clear(); self.stats.reset();
    }
    pub fn alloc_full(&mut self, data_type: i32, interpolation: i32,
        extension: i32, width: i64, height: i64) -> usize {
        let id = self.images.len();
        self.images.push(Some(DeviceImage { data_type, interpolation,
            extension, width, height, occupancy: u64::MAX,
            host_mapped: false, pixels: Vec::new() }));
        self.deferred_updates.insert(id);
        id
    }
    pub fn free_full(&mut self, image_info_id: usize) {
        self.deferred_updates.remove(&image_info_id);
        if image_info_id < self.images.len() {
            self.images[image_info_id] = None; } }
    pub fn free_image(&mut self, tex: &KernelImageTexture) {
        if tex.tile_descriptor_offset != KERNEL_TILE_LOAD_NONE {
            self.free_tiled_image(tex);
        } else if tex.image_info_id != KERNEL_IMAGE_NONE {
            self.free_full(tex.image_info_id as usize);
        }
    }
    pub fn free_tiled_image(&mut self, tex: &KernelImageTexture) {
        let base = tex.tile_descriptor_offset as usize
            + tex.tile_levels as usize;
        for i in 0..tex.tile_num as usize {
            let d = self.tile_descriptors[base + i];
            if d.loaded() { self.free_tile(d, true); }
            self.tile_descriptors[base + i] =
                TileDescriptor(KERNEL_TILE_LOAD_NONE);
        }
        self.stats.clear_range(base, base + tex.tile_num as usize);
    }
    /// Full-image load plan: resolution scaling and loader fill.
    pub fn load_image_full<F: FnMut(&mut Vec<u8>) -> bool>(
        &mut self, metadata: &ImageMetaData, interpolation: i32,
        extension: i32, texture_resolution: f32, mut load: F)
        -> Option<usize> {
        let mut width = metadata.width as i64;
        let mut height = metadata.height as i64;
        if texture_resolution > 0.0 {
            let max_size = width.max(height) as f32;
            if max_size > texture_resolution {
                let scale = texture_resolution / max_size;
                width = ((width as f32 * scale) as i64).max(1);
                height = ((height as f32 * scale) as i64).max(1);
            }
        }
        let id = self.alloc_full(metadata.data_type, interpolation,
                                 extension, width, height);
        let mut pixels = Vec::new();
        if !load(&mut pixels) {
            self.free_full(id);
            return None;
        }
        if let Some(img) = &mut self.images[id] { img.pixels = pixels; }
        Some(id)
    }
    pub fn alloc_tile(&mut self, data_type: i32, interpolation: i32,
                      tile_size_padded: i32) -> TileDescriptor {
        let key = DeviceImageKey { data_type, interpolation,
                                   tile_size: tile_size_padded };
        let start = self.images_first_free.get(&key).copied().unwrap_or(0);
        for id in start..self.images.len() {
            if let Some(img) = &mut self.images[id] {
                if img.key() == key && img.occupancy != u64::MAX {
                    let slot = img.occupancy.trailing_ones() as usize;
                    img.occupancy |= 1u64 << slot;
                    self.deferred_updates.insert(id);
                    return TileDescriptor::pack(id, slot);
                }
            }
        }
        // New tiled device image: 8x8 grid of padded tiles.
        let id = self.images.len();
        let side = tile_size_padded as i64 * 8;
        self.images.push(Some(DeviceImage { data_type, interpolation,
            extension: 0, width: side, height: tile_size_padded as i64,
            occupancy: 1, host_mapped: false, pixels: Vec::new() }));
        self.images_first_free.insert(key, id);
        self.deferred_updates.insert(id);
        self.stats.add_tiled_bytes(
            (side * tile_size_padded as i64) as usize * 4);
        TileDescriptor::pack(id, 0)
    }
    pub fn free_tile(&mut self, tile: TileDescriptor, free_empty: bool) {
        let id = tile.image_info_id();
        if id >= self.images.len() { return; }
        let mut empty = false;
        if let Some(img) = &mut self.images[id] {
            img.occupancy &= !(1u64 << tile.slot());
            empty = img.occupancy == 0;
        }
        if empty && free_empty {
            if let Some(img) = self.images[id].take() {
                self.stats.remove_tiled_bytes(img.memory_bytes());
            }
            self.deferred_updates.remove(&id);
        }
    }
    pub fn load_image_tiled(&self, metadata: &ImageMetaData,
                            tex: &mut KernelImageTexture) {
        debug_assert!(metadata.tile_size > 0
            && (metadata.tile_size & (metadata.tile_size - 1)) == 0);
        tex.image_info_id = KERNEL_IMAGE_NONE;
        tex.tile_size_shift = metadata.tile_size.trailing_zeros() as i32;
        let tile_size = metadata.tile_size;
        let max_levels = if tex.interpolation != INTERPOLATION_CLOSEST {
            1 } else { i32::MAX };
        let (mut levels, mut tiles) = (0, 0);
        let mut miplevel = 0;
        loop {
            let mw = image_dimension_at_mip_level(tex.width, miplevel);
            let mh = image_dimension_at_mip_level(tex.height, miplevel);
            levels += 1;
            tiles += divide_up(mw, tile_size) * divide_up(mh, tile_size);
            if (mw <= tile_size && mh <= tile_size)
                || levels >= max_levels { break; }
            miplevel += 1;
        }
        tex.tile_descriptor_offset = KERNEL_TILE_LOAD_NONE;
        tex.tile_levels = levels;
        tex.tile_num = tiles;
    }
    pub fn load_image_tiled_descriptors(
        &mut self, textures: &mut [KernelImageTexture]) {
        let num: usize = textures.iter()
            .filter(|t| t.tile_num > 0
                && t.tile_descriptor_offset == KERNEL_TILE_LOAD_NONE)
            .map(|t| (t.tile_levels + t.tile_num) as usize).sum();
        if num == 0 { return; }
        let mut offset = self.tile_descriptors.len();
        self.tile_descriptors.resize(offset + num,
            TileDescriptor(KERNEL_TILE_LOAD_NONE));
        if self.tile_descriptors.len() > self.tile_access_state.len() {
            self.tile_access_state.resize(self.tile_descriptors.len(),
                                          KERNEL_TILE_ACCESS_NONE);
        }
        self.stats.resize(self.tile_descriptors.len());
        for tex in textures.iter_mut() {
            if !(tex.tile_num > 0
                && tex.tile_descriptor_offset == KERNEL_TILE_LOAD_NONE) {
                continue; }
            tex.tile_descriptor_offset = offset as u32;
            let tile_size = 1 << tex.tile_size_shift;
            let mut num_tiles = 0;
            for miplevel in 0..tex.tile_levels {
                self.tile_descriptors[offset + miplevel as usize] =
                    TileDescriptor((tex.tile_levels + num_tiles) as u32);
                let mw = image_dimension_at_mip_level(tex.width, miplevel);
                let mh = image_dimension_at_mip_level(tex.height, miplevel);
                num_tiles += divide_up(mw, tile_size)
                    * divide_up(mh, tile_size);
            }
            debug_assert_eq!(num_tiles, tex.tile_num);
            offset += (tex.tile_levels + tex.tile_num) as usize;
        }
    }
    pub fn load_tile<F: FnMut(i32, i64, i64, i64, i64) -> bool>(
        &mut self, metadata: &ImageMetaData, interpolation: i32,
        miplevel: i32, x: i64, y: i64, bit_index: usize,
        padding: i32, mut load: F) -> Option<TileDescriptor> {
        let width = image_dimension_at_mip_level(metadata.width, miplevel)
            as i64;
        let height = image_dimension_at_mip_level(metadata.height, miplevel)
            as i64;
        let tile_size = metadata.tile_size as i64;
        let w = (width - x).min(tile_size);
        let h = (height - y).min(tile_size);
        if w <= 0 || h <= 0 { return None; }
        let padded = metadata.tile_size + padding * 2;
        let descriptor = self.alloc_tile(metadata.data_type, interpolation,
                                         padded);
        if !load(miplevel, x, y, w, h) {
            self.free_tile(descriptor, true);
            return None;
        }
        self.stats.load_tile(bit_index);
        Some(descriptor)
    }
    /// Find mip level containing tile index `tile_idx`.
    pub fn image_tile_find_miplevel(&self, tex: &KernelImageTexture,
                                   tile_idx: i32) -> (i32, i32) {
        let base = tex.tile_descriptor_offset as usize;
        for level in 0..tex.tile_levels {
            let start = self.tile_descriptors[base + level as usize].0
                as i32 - tex.tile_levels;
            let end = if level + 1 < tex.tile_levels {
                self.tile_descriptors[base + level as usize + 1].0 as i32
                    - tex.tile_levels
            } else { tex.tile_num };
            if tile_idx >= start && tile_idx < end {
                return (level, start); }
        }
        (0, 0)
    }
    /// Claim a requested tile for loading (was requested, not loaded).
    pub fn image_tile_claim_load(descriptor: &TileDescriptor) -> bool {
        !descriptor.loaded() }
    pub fn load_requested_tiles<F: FnMut(i32, i64, i64) -> bool>(
        &mut self, tex: &KernelImageTexture, metadata: &ImageMetaData,
        miplevel_offset: i32, access_state: &[u8], mut load: F) -> usize {
        let base = tex.tile_descriptor_offset as usize
            + tex.tile_levels as usize;
        let tile_size = metadata.tile_size;
        let mut loaded = 0;
        for i in 0..tex.tile_num as usize {
            let global = base + i;
            if self.tile_descriptors[global].loaded() { continue; }
            if access_state.get(global).copied().unwrap_or(0)
                & KERNEL_TILE_ACCESS_USED == 0 { continue; }
            let (level, start) =
                self.image_tile_find_miplevel(tex, i as i32);
            let local = i as i32 - start;
            let mw = image_dimension_at_mip_level(tex.width, level);
            let tiles_x = divide_up(mw, tile_size).max(1);
            let x = (local % tiles_x) as i64 * tile_size as i64;
            let y = (local / tiles_x) as i64 * tile_size as i64;
            if load(level + miplevel_offset, x, y) {
                self.tile_descriptors[global] =
                    self.alloc_tile(metadata.data_type, tex.interpolation,
                                    tile_size);
                self.stats.load_tile(global);
                loaded += 1;
            }
        }
        loaded
    }
    pub fn collect_statistics(&self, tex: &KernelImageTexture,
        metadata: &ImageMetaData) -> Vec<(i32, i32, i32, i32)> {
        // (width, height, tiles_total, tiles_loaded) per mip level.
        let mut out = Vec::new();
        if tex.tile_descriptor_offset == KERNEL_TILE_LOAD_NONE {
            return out; }
        let base = tex.tile_descriptor_offset as usize;
        for level in 0..tex.tile_levels {
            let width = image_dimension_at_mip_level(tex.width, level);
            let height = image_dimension_at_mip_level(tex.height, level);
            let total = divide_up(width, metadata.tile_size)
                * divide_up(height, metadata.tile_size);
            let start = self.tile_descriptors[base + level as usize].0
                as usize;
            let loaded = (0..total as usize)
                .filter(|i| self.tile_descriptors[base + start + i].loaded())
                .count() as i32;
            out.push((width, height, total, loaded));
        }
        out
    }
    pub fn evict_unused(&mut self, textures: &[KernelImageTexture],
        access_state: &[u8], cpu_only: bool, preserve_budget_mb: usize)
        -> (usize, usize, usize) {
        if self.tile_descriptors.is_empty() { return (0, 0, 0); }
        let preserve_budget = preserve_budget_mb * 1024 * 1024;
        let (mut used, mut evicted, mut preserved) = (0usize, 0usize, 0usize);
        let mut unused: Vec<(usize, usize)> = Vec::new();
        let mut preserved_bytes = 0usize;
        for tex in textures {
            if tex.tile_descriptor_offset == KERNEL_TILE_LOAD_NONE {
                continue; }
            let base = tex.tile_descriptor_offset as usize
                + tex.tile_levels as usize;
            for i in 0..tex.tile_num as usize {
                let global = base + i;
                let descriptor = self.tile_descriptors[global];
                if !descriptor.loaded() { continue; }
                if access_state.get(global).copied().unwrap_or(0)
                    & KERNEL_TILE_ACCESS_USED != 0 {
                    used += 1; continue; }
                let (host_mapped, tile_bytes) =
                    match self.images.get(descriptor.image_info_id())
                        .and_then(|o| o.as_ref()) {
                        Some(img) => (!cpu_only && img.host_mapped,
                            (img.height * img.height) as usize
                                * img.pixel_bytes()),
                        None => (false, 0),
                    };
                if host_mapped {
                    self.free_tile(descriptor, true);
                    self.tile_descriptors[global] =
                        TileDescriptor(KERNEL_TILE_LOAD_NONE);
                    evicted += 1;
                    self.stats.evict_tile(global);
                } else {
                    unused.push((global, tile_bytes));
                    preserved_bytes += tile_bytes;
                }
            }
        }
        for (global, tile_bytes) in unused {
            if preserved_bytes <= preserve_budget {
                preserved += 1;
            } else {
                let descriptor = self.tile_descriptors[global];
                self.free_tile(descriptor, true);
                self.tile_descriptors[global] =
                    TileDescriptor(KERNEL_TILE_LOAD_NONE);
                evicted += 1;
                self.stats.evict_tile(global);
                preserved_bytes -= tile_bytes;
            }
        }
        (evicted, used, preserved)
    }
    pub fn memory_size(&self) -> usize {
        self.tile_access_state.len()
            + self.tile_descriptors.len() * 4 }
    pub fn copy_images_to_device_no_lock(&mut self) -> usize {
        let n = self.deferred_updates.len();
        self.deferred_updates.clear();
        n
    }
    pub fn copy_to_device(&mut self) -> usize {
        self.copy_images_to_device_no_lock() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn stats_cycle() {
        let mut s = ImageCacheStats::default();
        s.resize(4);
        s.load_tile(1); s.evict_tile(1); s.load_tile(1);
        assert_eq!(s.total_loaded, 2);
        assert_eq!(s.total_evicted, 1);
        assert_eq!(s.total_reloaded, 1);
        assert_eq!(s.current_loaded, 1);
        s.add_tiled_bytes(100); s.remove_tiled_bytes(40);
        assert_eq!(s.current_tiled_bytes, 60);
        assert_eq!(s.peak_tiled_bytes, 100);
    }
    #[test] fn tiled_layout_and_evict() {
        let mut cache = ImageCache::new();
        let md = ImageMetaData { width: 128, height: 64, channels: 4,
            data_type: 1, tile_size: 64, is_tiled: true };
        let mut tex = KernelImageTexture { width: 128, height: 64,
            interpolation: INTERPOLATION_CLOSEST, ..Default::default() };
        cache.load_image_tiled(&md, &mut tex);
        // 2x1 + 1x1 tiles over 2 levels.
        assert_eq!((tex.tile_levels, tex.tile_num), (2, 3));
        let mut textures = vec![tex];
        cache.load_image_tiled_descriptors(&mut textures);
        let tex = textures[0];
        let loaded = cache.load_requested_tiles(&tex, &md, 0,
            &[KERNEL_TILE_ACCESS_USED; 16], |_, _, _| true);
        assert_eq!(loaded, 3);
        let stats = cache.collect_statistics(&tex, &md);
        assert_eq!(stats[0], (128, 64, 2, 2));
        let (evicted, used, _) =
            cache.evict_unused(&[tex], &[0; 16], true, 0);
        assert_eq!((evicted, used), (3, 0));
    }
}
