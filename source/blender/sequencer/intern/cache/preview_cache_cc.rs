//! Rust port of upstream Blender file `source/blender/sequencer/intern/cache/preview_cache.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: GPU textures as records; 4-slot LRU logic ported.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/cache/preview_cache.cc";
pub const ORIGINAL_LINES: u32 = 222;
pub const STATUS: &str = "written-partial";

pub const CACHE_SIZE: usize = 4;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GpuTexture { pub id: u64, pub width: i32, pub height: i32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PreviewCacheItem {
    pub last_used: i64,
    pub timeline_frame: i32,
    pub view_id: i32,
    pub display_channel: i32,
    pub width: i32,
    pub height: i32,
    pub texture: Option<GpuTexture>,
    pub scope_texture: Option<GpuTexture>,
}
impl Default for PreviewCacheItem {
    fn default() -> Self {
        Self { last_used: -1, timeline_frame: -1, view_id: -1, display_channel: -1,
               width: -1, height: -1, texture: None, scope_texture: None }
    }
}
impl PreviewCacheItem {
    pub fn clear(&mut self) {
        self.last_used = -1;
        self.timeline_frame = -1;
        self.width = -1;
        self.height = -1;
        self.texture = None;
        self.scope_texture = None;
    }
    fn matches(&self, frame: i32, view_id: i32, channel: i32, w: i32, h: i32) -> bool {
        self.timeline_frame == frame && self.view_id == view_id
            && self.display_channel == channel && self.width == w && self.height == h
    }
}
#[derive(Clone, Debug)]
pub struct PreviewCache {
    pub items: [PreviewCacheItem; CACHE_SIZE],
    pub tick_count: i64,
}
impl Default for PreviewCache {
    fn default() -> Self {
        Self { items: [PreviewCacheItem::default(); CACHE_SIZE], tick_count: 0 }
    }
}
impl PreviewCache {
    pub fn clear(&mut self) {
        for item in &mut self.items { item.clear(); }
    }
    pub fn get_gpu_texture(&mut self, frame: i32, view_id: i32, channel: i32,
                           width: i32, height: i32) -> Option<GpuTexture> {
        self.tick_count += 1;
        for item in &mut self.items {
            if item.matches(frame, view_id, channel, width, height)
                && item.texture.is_some() {
                item.last_used = self.tick_count;
                return item.texture;
            }
        }
        None
    }
    pub fn get_gpu_scope_texture(&mut self, frame: i32, view_id: i32, channel: i32,
                                 width: i32, height: i32) -> Option<GpuTexture> {
        self.tick_count += 1;
        for item in &mut self.items {
            if item.matches(frame, view_id, channel, width, height)
                && item.scope_texture.is_some() {
                item.last_used = self.tick_count;
                return item.scope_texture;
            }
        }
        None
    }
    fn find_slot(&mut self, frame: i32, view_id: i32, channel: i32,
                 width: i32, height: i32) -> usize {
        self.tick_count += 1;
        for (i, item) in self.items.iter().enumerate() {
            if item.matches(frame, view_id, channel, width, height) { return i; }
        }
        let mut best = 0usize;
        let mut best_score = -1i64;
        for (i, item) in self.items.iter().enumerate() {
            if item.texture.is_none() && item.scope_texture.is_none() { return i; }
            let score = self.tick_count - item.last_used;
            if score >= best_score {
                best_score = score;
                best = i;
            }
        }
        best
    }
    pub fn set_gpu_texture(&mut self, frame: i32, view_id: i32, channel: i32,
                           texture: GpuTexture) {
        let slot = self.find_slot(frame, view_id, channel, texture.width, texture.height);
        let item = &mut self.items[slot];
        item.timeline_frame = frame;
        item.view_id = view_id;
        item.display_channel = channel;
        item.width = texture.width;
        item.height = texture.height;
        item.last_used = self.tick_count;
        item.texture = Some(texture);
        item.scope_texture = None;
    }
    pub fn set_gpu_scope_texture(&mut self, frame: i32, view_id: i32, channel: i32,
                                 texture: GpuTexture) {
        let slot = self.find_slot(frame, view_id, channel, texture.width, texture.height);
        let item = &mut self.items[slot];
        item.timeline_frame = frame;
        item.view_id = view_id;
        item.display_channel = channel;
        item.width = texture.width;
        item.height = texture.height;
        item.last_used = self.tick_count;
        item.scope_texture = Some(texture);
    }
    pub fn invalidate(&mut self) { self.clear(); }
}
#[derive(Clone, Debug, Default)]
pub struct ScenePreviewCache {
    pub cache: Option<PreviewCache>,
    pub has_editing: bool,
}
impl ScenePreviewCache {
    pub fn ensure(&mut self) -> Option<&mut PreviewCache> {
        if !self.has_editing { return None; }
        Some(self.cache.get_or_insert_with(PreviewCache::default))
    }
    pub fn destroy(&mut self) { self.cache = None; }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lru_slots() {
        let mut cache = PreviewCache::default();
        for frame in 0..4 {
            cache.set_gpu_texture(frame, 0, 1,
                GpuTexture { id: frame as u64, width: 64, height: 64 });
        }
        assert!(cache.get_gpu_texture(0, 0, 1, 64, 64).is_some());
        // Frame 1 is now least recently used and gets evicted.
        cache.set_gpu_texture(9, 0, 1, GpuTexture { id: 9, width: 64, height: 64 });
        assert!(cache.get_gpu_texture(1, 0, 1, 64, 64).is_none());
        assert!(cache.get_gpu_texture(9, 0, 1, 64, 64).is_some());
        cache.invalidate();
        assert!(cache.get_gpu_texture(9, 0, 1, 64, 64).is_none());
    }
}
