//! Rust port of upstream Blender file `source/blender/sequencer/intern/cache/final_image_cache.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: mutex/ImBuf refcounting as owned records; keying and eviction scoring ported.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/cache/final_image_cache.cc";
pub const ORIGINAL_LINES: u32 = 293;
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImBuf {
    pub width: i32,
    pub height: i32,
    pub memory_bytes: usize,
}
impl ImBuf {
    pub fn new(width: i32, height: i32) -> Self {
        Self { width, height,
               memory_bytes: (width.max(0) * height.max(0)) as usize * 4 }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct FinalImageKey {
    pub timeline_frame: i32,
    pub view_id: i32,
    pub display_channel: i32,
    pub image_size: [i32; 2],
}
#[derive(Clone, Debug, Default)]
pub struct FinalImageCache {
    pub map: HashMap<FinalImageKey, ImBuf>,
}
impl FinalImageCache {
    pub fn clear(&mut self) { self.map.clear(); }
    pub fn get(&self, timeline_frame: f32, view_id: i32, display_channel: i32,
               image_size: [i32; 2], is_render: bool) -> Option<&ImBuf> {
        if is_render { return None; }
        let key = FinalImageKey { timeline_frame: timeline_frame.round() as i32,
                                  view_id, display_channel, image_size };
        self.map.get(&key)
    }
    pub fn put(&mut self, timeline_frame: f32, view_id: i32, display_channel: i32,
               image_size: [i32; 2], is_render: bool, image: ImBuf) {
        if is_render { return; }
        let key = FinalImageKey { timeline_frame: timeline_frame.round() as i32,
                                  view_id, display_channel, image_size };
        self.map.insert(key, image);
    }
    pub fn invalidate_frame_range(&mut self, start: f32, end: f32) {
        let key_start = start.floor() as i32;
        let key_end = end.ceil() as i32;
        self.map.retain(|k, _| k.timeline_frame < key_start || k.timeline_frame > key_end);
    }
    pub fn iterate_frames(&self) -> Vec<i32> {
        self.map.keys().map(|k| k.timeline_frame).collect()
    }
    pub fn calc_memory_size(&self) -> usize {
        self.map.values().map(|i| i.memory_bytes).sum()
    }
    pub fn image_count(&self) -> usize { self.map.len() }
    /// Evict furthest-from-current frame, 2x score behind current frame,
    /// never evicting inside the active prefetch range (wrap-aware).
    pub fn evict(&mut self, scene_cur_frame: i32, cache_store_final_out: bool,
                 prefetch_range: (i32, i32), timeline: (i32, i32)) -> bool {
        let (prefetch_start, prefetch_end) = if cache_store_final_out {
            prefetch_range
        } else {
            (i32::MIN, i32::MIN)
        };
        let loops = prefetch_start > prefetch_end;
        let cur_frame = if loops { timeline.0 } else { scene_cur_frame };
        let mut best: Option<FinalImageKey> = None;
        let mut best_score = 0i32;
        for key in self.map.keys() {
            let frame = key.timeline_frame;
            let in_prefetch = if loops {
                (frame >= timeline.0 && frame <= prefetch_end)
                    || (frame >= prefetch_start && frame <= timeline.1)
            } else {
                frame >= prefetch_start && frame <= prefetch_end
            };
            if in_prefetch { continue; }
            let score = if frame < cur_frame { (cur_frame - frame) * 2 }
                        else if frame > cur_frame { frame - cur_frame } else { 0 };
            if score > best_score {
                best_score = score;
                best = Some(*key);
            }
        }
        match best {
            Some(key) => { self.map.remove(&key); true }
            None => false,
        }
    }
}
/// Scene-side holder mirroring ensure/query/destroy on EditingRuntime.
#[derive(Clone, Debug, Default)]
pub struct SceneFinalImageCache {
    pub cache: Option<FinalImageCache>,
    pub has_editing: bool,
}
impl SceneFinalImageCache {
    pub fn ensure(&mut self) -> &mut FinalImageCache {
        self.cache.get_or_insert_with(FinalImageCache::default)
    }
    pub fn query(&self) -> Option<&FinalImageCache> {
        if !self.has_editing { None } else { self.cache.as_ref() }
    }
    pub fn destroy(&mut self) { self.cache = None; }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn put_get_evict() {
        let mut cache = FinalImageCache::default();
        for frame in [0, 10, 100] {
            cache.put(frame as f32, 0, 1, [64, 64], false, ImBuf::new(64, 64));
        }
        assert!(cache.get(10.4, 0, 1, [64, 64], false).is_some());
        assert!(cache.get(10.0, 0, 1, [64, 64], true).is_none());
        // Current frame 50: frame 0 scores 100 (behind, 2x), frame 100 scores 50.
        assert!(cache.evict(50, false, (i32::MIN, i32::MIN), (1, 250)));
        assert!(cache.get(0.0, 0, 1, [64, 64], false).is_none());
        cache.invalidate_frame_range(9.2, 10.8);
        assert_eq!(cache.image_count(), 1);
    }
}
