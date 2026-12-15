//! Rust port of upstream Blender file `source/blender/sequencer/intern/cache/intra_frame_cache.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: ImBuf refcounting as owned records; channel-based invalidation ported.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/cache/intra_frame_cache.cc";
pub const ORIGINAL_LINES: u32 = 192;
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeqResult {
    pub image_id: Option<u64>,
    pub width: i32,
    pub height: i32,
}
impl SeqResult {
    pub fn is_valid(&self) -> bool { self.image_id.is_some() }
}
#[derive(Clone, Debug, Default)]
pub struct StripImageMap {
    /// strip id -> (channel, result)
    pub map: HashMap<u64, (i32, SeqResult)>,
}
impl StripImageMap {
    pub fn get(&self, strip_id: u64) -> SeqResult {
        self.map.get(&strip_id).map(|(_, r)| r.clone()).unwrap_or_default()
    }
    pub fn put(&mut self, strip_id: u64, channel: i32, result: SeqResult) {
        if !result.is_valid() { return; }
        self.map.insert(strip_id, (channel, result));
    }
    /// Invalidate the strip and everything on its channel or above:
    /// those composites depend on it.
    pub fn invalidate(&mut self, strip_id: u64, channel: i32) {
        self.map.retain(|id, (ch, _)| *id != strip_id && *ch < channel);
    }
    pub fn clear(&mut self) { self.map.clear(); }
}
#[derive(Clone, Debug)]
pub struct IntraFrameCache {
    pub preprocessed: StripImageMap,
    pub composite: StripImageMap,
    pub timeline_frame: f32,
    pub view_id: i32,
    pub width: i32,
    pub height: i32,
    pub is_render: bool,
}
impl Default for IntraFrameCache {
    fn default() -> Self {
        Self { preprocessed: StripImageMap::default(),
               composite: StripImageMap::default(),
               timeline_frame: -1.0, view_id: -1, width: -1, height: -1,
               is_render: false }
    }
}
impl IntraFrameCache {
    pub fn invalidate_all(&mut self) {
        self.preprocessed.clear();
        self.composite.clear();
        self.timeline_frame = -1.0;
        self.view_id = -1;
        self.width = -1;
        self.height = -1;
        self.is_render = false;
    }
    pub fn invalidate_strip(&mut self, strip_id: u64, channel: i32) {
        self.preprocessed.invalidate(strip_id, channel);
        self.composite.invalidate(strip_id, channel);
    }
    pub fn get_preprocessed(&self, strip_id: u64) -> SeqResult {
        self.preprocessed.get(strip_id)
    }
    pub fn get_composite(&self, strip_id: u64) -> SeqResult {
        self.composite.get(strip_id)
    }
    pub fn put_preprocessed(&mut self, strip_id: u64, channel: i32, result: SeqResult) {
        self.preprocessed.put(strip_id, channel, result);
    }
    pub fn put_composite(&mut self, strip_id: u64, channel: i32, result: SeqResult) {
        self.composite.put(strip_id, channel, result);
    }
    pub fn set_cur_frame(&mut self, frame: f32, view_id: i32, width: i32, height: i32,
                         is_render: bool) {
        if self.timeline_frame != frame || self.view_id != view_id
            || self.width != width || self.height != height
            || self.is_render != is_render {
            self.timeline_frame = frame;
            self.view_id = view_id;
            self.width = width;
            self.height = height;
            self.is_render = is_render;
            self.preprocessed.clear();
            self.composite.clear();
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct SceneIntraFrameCache {
    pub cache: Option<IntraFrameCache>,
    pub has_editing: bool,
}
impl SceneIntraFrameCache {
    pub fn ensure(&mut self) -> Option<&mut IntraFrameCache> {
        if !self.has_editing { return None; }
        Some(self.cache.get_or_insert_with(IntraFrameCache::default))
    }
    pub fn destroy(&mut self) { self.cache = None; }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn channel_invalidation_and_frame_change() {
        let mut cache = IntraFrameCache::default();
        let img = SeqResult { image_id: Some(1), width: 8, height: 8 };
        cache.put_composite(1, 1, img.clone());
        cache.put_composite(2, 2, img.clone());
        cache.put_composite(3, 3, img);
        cache.invalidate_strip(2, 2);
        assert!(cache.get_composite(1).is_valid());
        assert!(!cache.get_composite(2).is_valid());
        assert!(!cache.get_composite(3).is_valid());
        cache.set_cur_frame(10.0, 0, 8, 8, false);
        assert!(!cache.get_composite(1).is_valid());
    }
}
