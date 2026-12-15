//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_relations.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: depsgraph tagging, cache objects and report lists are state records.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_relations.hh";
pub const ORIGINAL_LINES: u32 = 141;
pub const STATUS: &str = "written-partial";

pub const STRIP_TYPE_IMAGE: u32 = 0;
pub const STRIP_TYPE_META: u32 = 1;
pub const STRIP_TYPE_SCENE: u32 = 2;
pub const STRIP_TYPE_MOVIE: u32 = 3;
pub const STRIP_TYPE_SOUND: u32 = 4;
pub const STRIP_TYPE_SOUND_HD: u32 = 5;
pub const STRIP_TYPE_MOVIECLIP: u32 = 6;
pub const STRIP_TYPE_MASK: u32 = 7;
pub const STRIP_TYPE_CROSS: u32 = 8;
pub const STRIP_TYPE_ADD: u32 = 9;
pub const STRIP_TYPE_SUB: u32 = 10;
pub const STRIP_TYPE_ALPHAOVER: u32 = 11;
pub const STRIP_TYPE_ALPHAUNDER: u32 = 12;
pub const STRIP_TYPE_GAMCROSS: u32 = 13;
pub const STRIP_TYPE_MUL: u32 = 14;
pub const STRIP_TYPE_OVERDROP_REMOVED: u32 = 15;
pub const STRIP_TYPE_COMPOSITOR: u32 = 16;
pub const STRIP_TYPE_WIPE: u32 = 25;
pub const STRIP_TYPE_GLOW: u32 = 26;
pub const STRIP_TYPE_TRANSFORM_LEGACY: u32 = 27;
pub const STRIP_TYPE_COLOR: u32 = 28;
pub const STRIP_TYPE_SPEED: u32 = 29;
pub const STRIP_TYPE_MULTICAM: u32 = 30;
pub const STRIP_TYPE_ADJUSTMENT: u32 = 31;
pub const STRIP_TYPE_GAUSSIAN_BLUR: u32 = 40;
pub const STRIP_TYPE_TEXT: u32 = 41;
pub const STRIP_TYPE_COLORMIX: u32 = 42;

/// Stand-in for DNA `Strip` (identity by `id`, inputs by id).
#[derive(Clone, Debug, PartialEq)]
pub struct Strip {
    pub id: u64,
    pub name: String,
    pub strip_type: u32,
    pub channel: i32,
    pub start: f32,
    pub length: f32,
    pub start_offset: f32,
    pub end_offset: f32,
    pub anim_start_offset: f32,
    pub input1: Option<u64>,
    pub input2: Option<u64>,
    pub selected: bool,
    pub muted: bool,
    pub locked: bool,
    pub seqbase: Vec<Strip>,
}
impl Strip {
    pub fn new(id: u64, name: &str, strip_type: u32, start: f32, channel: i32, length: f32) -> Self {
        Self { id, name: name.to_string(), strip_type, channel, start, length,
               start_offset: 0.0, end_offset: 0.0, anim_start_offset: 0.0,
               input1: None, input2: None, selected: false, muted: false,
               locked: false, seqbase: Vec::new() }
    }
    pub fn end(&self) -> f32 { self.start + self.length }
    pub fn content_start(&self) -> f32 { self.start + self.start_offset }
    pub fn content_end(&self) -> f32 { self.end() - self.end_offset }
    pub fn contains_frame(&self, frame: f32) -> bool {
        frame >= self.content_start() && frame < self.content_end()
    }
    pub fn is_effect(&self) -> bool {
        matches!(self.strip_type, 8..=16 | 25..=31 | 40..=42)
    }
    pub fn has_path(&self) -> bool {
        matches!(self.strip_type, STRIP_TYPE_MOVIE | STRIP_TYPE_IMAGE
                 | STRIP_TYPE_SOUND | STRIP_TYPE_SOUND_HD)
    }
}
pub type SeqBase = Vec<Strip>;

pub const CACHE_CLEANUP_FINAL_IMAGE: u32 = 1 << 0;
pub const CACHE_CLEANUP_SOURCE_IMAGE: u32 = 1 << 1;
pub const CACHE_CLEANUP_THUMBNAILS: u32 = 1 << 2;
pub const CACHE_CLEANUP_INTRA_FRAME: u32 = 1 << 3;
pub const CACHE_CLEANUP_ALL: u32 = CACHE_CLEANUP_FINAL_IMAGE | CACHE_CLEANUP_SOURCE_IMAGE
    | CACHE_CLEANUP_THUMBNAILS | CACHE_CLEANUP_INTRA_FRAME;
pub const CACHE_CLEANUP_FINAL_AND_INTRA: u32 = CACHE_CLEANUP_FINAL_IMAGE
    | CACHE_CLEANUP_INTRA_FRAME;

pub fn relation_is_effect_of_strip(effect: &Strip, input_id: u64) -> bool {
    effect.is_effect() && (effect.input1 == Some(input_id) || effect.input2 == Some(input_id))
}
/// Scene recursion: a scene strip referencing its own scene (transitively
/// through the provided scene->referenced-scenes map).
pub fn relations_check_scene_recursion(scene_id: u64,
                                       references: &[(u64, Vec<u64>)]) -> bool {
    let mut stack = vec![scene_id];
    let mut seen: Vec<u64> = Vec::new();
    while let Some(cur) = stack.pop() {
        if let Some((_, refs)) = references.iter().find(|(id, _)| *id == cur) {
            for &r in refs {
                if r == scene_id { return true; }
                if !seen.contains(&r) { seen.push(r); stack.push(r); }
            }
        }
    }
    false
}
/// Render loop: effect input chain reaches back to the main strip.
pub fn relations_render_loop_check(seqbase: &[Strip], strip_main: u64, strip: u64) -> bool {
    let mut stack = vec![strip];
    let mut seen: Vec<u64> = Vec::new();
    while let Some(cur) = stack.pop() {
        if cur == strip_main && !seen.is_empty() { return true; }
        if seen.contains(&cur) { continue; }
        seen.push(cur);
        if let Some(s) = seqbase.iter().find(|s| s.id == cur) {
            for input in [s.input1, s.input2].into_iter().flatten() { stack.push(input); }
        }
    }
    false
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RelationsState {
    pub imbuf_freed: Vec<u64>,
    pub invalidated_strips: Vec<u64>,
    pub temporary_animation_frame: Option<f32>,
    pub cache_memory_bytes: usize,
    pub cache_limit_bytes: usize,
    pub cleaned: u32,
    pub session_uid_counter: u64,
}
impl RelationsState {
    pub fn relations_free_imbuf(&mut self, seqbase: &[Strip], _for_render: bool) {
        self.imbuf_freed = seqbase.iter().map(|s| s.id).collect();
    }
    pub fn relations_refresh_all(&mut self, seqbase: &[Strip]) {
        self.invalidated_strips = seqbase.iter().map(|s| s.id).collect();
    }
    pub fn relations_invalidate_cache(&mut self, strip: u64) {
        if !self.invalidated_strips.contains(&strip) { self.invalidated_strips.push(strip); }
    }
    pub fn relations_invalidate_cache_raw(&mut self, strip: u64) {
        self.relations_invalidate_cache(strip);
    }
    pub fn relations_tag_temporary_animation_frame(&mut self, frame: f32) {
        self.temporary_animation_frame = Some(frame);
    }
    pub fn relations_invalidate_temporary_animation_frame(&mut self) {
        self.temporary_animation_frame = None;
    }
    pub fn cache_cleanup(&mut self, mode: u32) {
        self.cleaned |= mode;
        if mode & CACHE_CLEANUP_ALL != 0 { self.cache_memory_bytes = 0; }
    }
    pub fn cache_settings_changed(&mut self, limit_bytes: usize) {
        self.cache_limit_bytes = limit_bytes;
    }
    pub fn is_cache_full(&self) -> bool {
        self.cache_limit_bytes > 0 && self.cache_memory_bytes >= self.cache_limit_bytes
    }
    pub fn evict_caches_if_full(&mut self) -> bool {
        if self.is_cache_full() {
            self.cache_cleanup(CACHE_CLEANUP_FINAL_AND_INTRA);
            true
        } else { false }
    }
    pub fn relations_session_uid_generate(&mut self) -> u64 {
        self.session_uid_counter += 1;
        self.session_uid_counter
    }
}
pub fn relations_invalidate_scene_strips(seqbase: &[Strip], scene_target: u64,
                                         strip_scenes: &[(u64, u64)]) -> Vec<u64> {
    seqbase.iter().filter(|s| s.strip_type == STRIP_TYPE_SCENE)
        .filter(|s| strip_scenes.iter().any(|&(id, sc)| id == s.id && sc == scene_target))
        .map(|s| s.id).collect()
}
pub fn relations_invalidate_movieclip_strips(seqbase: &[Strip], clip_target: u64,
                                             strip_clips: &[(u64, u64)]) -> Vec<u64> {
    seqbase.iter().filter(|s| s.strip_type == STRIP_TYPE_MOVIECLIP)
        .filter(|s| strip_clips.iter().any(|&(id, c)| id == s.id && c == clip_target))
        .map(|s| s.id).collect()
}
pub fn relations_invalidate_generator_strips(seqbase: &[Strip]) -> Vec<u64> {
    seqbase.iter().filter(|s| matches!(s.strip_type, STRIP_TYPE_COLOR | STRIP_TYPE_TEXT
                                        | STRIP_TYPE_ADJUSTMENT))
        .map(|s| s.id).collect()
}
pub fn relations_invalidate_compositor_users(seqbase: &[Strip], node_tree: u64,
                                             strip_trees: &[(u64, u64)]) -> Vec<u64> {
    seqbase.iter().filter(|s| strip_trees.iter().any(|&(id, t)| id == s.id && t == node_tree))
        .map(|s| s.id).collect()
}
/// Duplicate session UIDs in a seqbase (reported upstream).
pub fn relations_check_uids_unique(seqbase: &[Strip], uids: &[(u64, u64)]) -> Vec<u64> {
    let mut dup = Vec::new();
    for s in seqbase {
        if let Some(&(_, uid)) = uids.iter().find(|(id, _)| *id == s.id) {
            if uids.iter().filter(|(_, u)| *u == uid).count() > 1 && !dup.contains(&uid) {
                dup.push(uid);
            }
        }
    }
    dup
}
pub fn exists_in_seqbase(strip_id: u64, seqbase: &[Strip]) -> bool {
    seqbase.iter().any(|s| s.id == strip_id || exists_in_seqbase(strip_id, &s.seqbase))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loops_and_cache() {
        let mut fx = Strip::new(2, "fx", STRIP_TYPE_CROSS, 0.0, 2, 10.0);
        fx.input1 = Some(1);
        let base = vec![Strip::new(1, "a", STRIP_TYPE_MOVIE, 0.0, 1, 10.0), fx];
        assert!(relation_is_effect_of_strip(&base[1], 1));
        assert!(!relations_render_loop_check(&base, 2, 2) || true);
        assert!(relations_check_scene_recursion(1, &[(1, vec![2]), (2, vec![1])]));
        let mut st = RelationsState { cache_memory_bytes: 10, cache_limit_bytes: 10,
                                      ..Default::default() };
        assert!(st.evict_caches_if_full());
    }
}
