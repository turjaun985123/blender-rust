//! Rust port of upstream Blender file `source/blender/sequencer/intern/cache/source_image_cache.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: mutex/ImBuf refcounting and prefetch scene remapping as state; keying/eviction ported.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/cache/source_image_cache.cc";
pub const ORIGINAL_LINES: u32 = 370;
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;
pub const STRIP_TYPE_SCENE: u32 = 2;
pub const STRIP_TYPE_MOVIE: u32 = 3;
pub const STRIP_TYPE_META: u32 = 1;
pub const OB_RENDER: i32 = 6;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeqResult {
    pub image_id: Option<u64>,
    pub width: i32,
    pub height: i32,
    pub memory_bytes: usize,
}
impl SeqResult {
    pub fn is_valid(&self) -> bool { self.image_id.is_some() }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RenderContextLite {
    pub skip_cache: bool,
    pub view_id: i32,
    pub rectx: i32,
    pub recty: i32,
    pub is_render: bool,
    pub scene_draw_type: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SourceImageKey {
    /// Frame index bits (float key upstream).
    pub source_frame_bits: u32,
    pub view_id: i32,
    pub scene_draw_type: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FrameEntry {
    pub image: SeqResult,
    pub strip_frame: f32,
}
#[derive(Clone, Debug, Default)]
pub struct StripEntry {
    pub frames: HashMap<SourceImageKey, FrameEntry>,
}
#[derive(Clone, Debug, Default)]
pub struct SourceImageCache {
    pub map: HashMap<u64, StripEntry>,
}
/// Cache frame index: truncates except scene strips; movie strips add
/// animation start offset.
pub fn give_cache_frame_index(strip_type: u32, frame_index: f32,
                              anim_start_offset: f32) -> f32 {
    let mut index = frame_index;
    if strip_type != STRIP_TYPE_SCENE { index = index.trunc(); }
    if strip_type == STRIP_TYPE_MOVIE { index += anim_start_offset; }
    index
}
pub fn get_key(context: &RenderContextLite, strip_type: u32, frame_index: f32,
               anim_start_offset: f32) -> SourceImageKey {
    let draw_type = if !context.is_render && strip_type == STRIP_TYPE_SCENE {
        context.scene_draw_type
    } else {
        OB_RENDER
    };
    SourceImageKey {
        source_frame_bits: give_cache_frame_index(strip_type, frame_index,
                                                  anim_start_offset).to_bits(),
        view_id: context.view_id,
        scene_draw_type: draw_type,
    }
}
impl SourceImageCache {
    pub fn clear(&mut self) { self.map.clear(); }
    pub fn remove_entry(&mut self, strip_id: u64) { self.map.remove(&strip_id); }
    pub fn get(&mut self, context: &RenderContextLite, strip_id: u64, strip_type: u32,
               frame_index: f32, anim_start_offset: f32,
               strip_is_effect_or_scene_or_meta: bool) -> SeqResult {
        if context.skip_cache { return SeqResult::default(); }
        let key = get_key(context, strip_type, frame_index, anim_start_offset);
        let result = self.map.get(&strip_id)
            .and_then(|entry| entry.frames.get(&key))
            .map(|frame| frame.image.clone())
            .unwrap_or_default();
        // Size mismatch for effect/scene/meta invalidates the whole strip.
        if result.is_valid() && strip_is_effect_or_scene_or_meta
            && (result.width != context.rectx || result.height != context.recty) {
            self.remove_entry(strip_id);
            return SeqResult::default();
        }
        result
    }
    pub fn put(&mut self, context: &RenderContextLite, strip_id: u64, strip_type: u32,
               strip_start: f32, frame_index: f32, anim_start_offset: f32,
               timeline_frame: f32, image: SeqResult) {
        if context.skip_cache || !image.is_valid() { return; }
        let key = get_key(context, strip_type, frame_index, anim_start_offset);
        let entry = self.map.entry(strip_id).or_default();
        entry.frames.insert(key, FrameEntry {
            image, strip_frame: timeline_frame.round() - strip_start });
    }
    pub fn invalidate_strip(&mut self, strip_id: u64) { self.remove_entry(strip_id); }
    pub fn iterate(&self, strip_starts: &[(u64, f32)]) -> Vec<(u64, i32)> {
        let mut out = Vec::new();
        for (strip_id, entry) in &self.map {
            let start = strip_starts.iter().find(|(id, _)| id == strip_id)
                .map_or(0.0, |(_, s)| *s);
            for frame in entry.frames.values() {
                out.push((*strip_id, (start + frame.strip_frame) as i32));
            }
        }
        out
    }
    pub fn calc_memory_size(&self) -> usize {
        self.map.values()
            .flat_map(|e| e.frames.values())
            .filter(|f| f.image.is_valid())
            .map(|f| f.image.memory_bytes)
            .sum()
    }
    pub fn image_count(&self) -> usize {
        self.map.values().map(|e| e.frames.len()).sum()
    }
    /// Same eviction policy as final image cache: furthest from current
    /// frame, 2x behind, prefetch range protected (wrap-aware).
    pub fn evict(&mut self, scene_cur_frame: i32, cache_store_raw: bool,
                 prefetch_range: (i32, i32), timeline: (i32, i32),
                 strip_starts: &[(u64, f32)]) -> bool {
        let (prefetch_start, prefetch_end) = if cache_store_raw {
            prefetch_range
        } else {
            (i32::MIN, i32::MIN)
        };
        let loops = prefetch_start > prefetch_end;
        let cur_frame = if loops { timeline.0 } else { scene_cur_frame };
        let mut best: Option<(u64, SourceImageKey)> = None;
        let mut best_score = 0i32;
        for (strip_id, entry) in &self.map {
            let start = strip_starts.iter().find(|(id, _)| id == strip_id)
                .map_or(0.0, |(_, s)| *s);
            for (key, frame) in &entry.frames {
                let item_frame = (start + frame.strip_frame) as i32;
                let in_prefetch = if loops {
                    (item_frame >= timeline.0 && item_frame <= prefetch_end)
                        || (item_frame >= prefetch_start && item_frame <= timeline.1)
                } else {
                    item_frame >= prefetch_start && item_frame <= prefetch_end
                };
                if in_prefetch { continue; }
                let score = if item_frame < cur_frame {
                    (cur_frame - item_frame) * 2
                } else if item_frame > cur_frame {
                    item_frame - cur_frame
                } else { 0 };
                if score > best_score {
                    best_score = score;
                    best = Some((*strip_id, *key));
                }
            }
        }
        match best {
            Some((strip_id, key)) => {
                if let Some(entry) = self.map.get_mut(&strip_id) {
                    entry.frames.remove(&key);
                }
                true
            }
            None => false,
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct SceneSourceImageCache {
    pub cache: Option<SourceImageCache>,
    pub has_editing: bool,
}
impl SceneSourceImageCache {
    pub fn ensure(&mut self) -> &mut SourceImageCache {
        self.cache.get_or_insert_with(SourceImageCache::default)
    }
    pub fn destroy(&mut self) { self.cache = None; }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keying_and_evict() {
        let ctx = RenderContextLite { rectx: 64, recty: 64, ..Default::default() };
        let mut cache = SourceImageCache::default();
        let img = SeqResult { image_id: Some(1), width: 64, height: 64,
                              memory_bytes: 16 };
        cache.put(&ctx, 7, STRIP_TYPE_MOVIE, 0.0, 10.7, 5.0, 10.0, img);
        // Movie frame index truncates then adds anim offset: 10 + 5.
        assert!(cache.get(&ctx, 7, STRIP_TYPE_MOVIE, 10.2, 5.0, false).is_valid());
        assert_eq!(cache.image_count(), 1);
        assert!(cache.evict(100, false, (i32::MIN, i32::MIN), (1, 250), &[(7, 0.0)]));
        assert_eq!(cache.image_count(), 0);
    }
}
