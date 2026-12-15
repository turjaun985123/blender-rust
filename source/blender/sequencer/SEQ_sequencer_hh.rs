// Rust port of upstream Blender file `source/blender/sequencer/SEQ_sequencer.hh` (commit 7d892b4e).
// Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
// cache logic is ported, job/threading/GPU work is modelled as state.
// Omissions: blend I/O, depsgraph evaluation and cache object ownership are state records.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_sequencer.hh";
pub const ORIGINAL_LINES: u32 = 259;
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

pub const MAX_CHANNELS: i32 = 128;
pub const SIDE_MOUSE: i32 = -1;
pub const SIDE_NONE: i32 = 0;
pub const SIDE_LEFT: i32 = 1;
pub const SIDE_RIGHT: i32 = 2;
pub const SIDE_BOTH: i32 = 3;
pub const SIDE_NO_CHANGE: i32 = 4;
pub const STRIP_DUPLICATE_SELECTED: u8 = 0;
pub const STRIP_DUPLICATE_UNIQUE_NAME: u8 = 1 << 0;
pub const STRIP_DUPLICATE_DATA: u8 = 1 << 1;
pub const STRIP_DUPLICATE_ALL: u8 = 1 << 3;
pub const STRIP_RUNTIME_FLAG_NONE: u32 = 0;
pub const STRIP_RUNTIME_FLAG_CLAMPED_LH: u32 = 1 << 0;
pub const STRIP_RUNTIME_FLAG_CLAMPED_RH: u32 = 1 << 1;
pub const STRIP_RUNTIME_FLAG_OVERLAP: u32 = 1 << 2;
pub const STRIP_RUNTIME_FLAG_MARK_FOR_DELETE: u32 = 1 << 4;
pub const STRIP_RUNTIME_FLAG_IGNORE_CHANNEL_LOCK: u32 = 1 << 5;
pub const STRIP_RUNTIME_FLAG_SHOW_OFFSETS: u32 = 1 << 6;
pub const SEQ_SCALE_TO_FIT: i32 = 0;
pub const SEQ_OVERLAP_RIPPLE: i32 = 0;
pub const SEQ_OVERLAP_OVERWRITE: i32 = 1;
pub const SEQ_OVERLAP_SHUFFLE: i32 = 2;
pub const SEQ_RIPPLE_ALL_CHANNELS: i32 = 1 << 0;
pub const SEQ_RIPPLE_MARKERS: i32 = 1 << 1;
pub const SEQ_RIPPLE_INSERT: i32 = 1 << 2;
pub const SEQ_RIPPLE_CLEAR_RANGES: i32 = 1 << 3;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StripRuntime {
    pub session_uid: u64,
    pub flag: u32,
    pub scene_sound: Option<u64>,
    pub sound_time_stretch: Option<u64>,
    pub sound_time_stretch_fps: f32,
    pub movie_metadata: Option<Vec<(String, String)>>,
    pub movie_metadata_is_loaded: bool,
    pub sound_modifiers_count: i32,
}
impl StripRuntime {
    pub fn clear_sound_time_stretch(&mut self) {
        self.sound_time_stretch = None;
        self.sound_time_stretch_fps = 0.0;
    }
    pub fn remove_scene_sound(&mut self) { self.scene_sound = None; }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditingRuntime {
    pub has_strip_lookup: bool,
    pub has_media_presence: bool,
    pub has_thumbnail_cache: bool,
    pub has_intra_frame_cache: bool,
    pub has_source_image_cache: bool,
    pub has_final_image_cache: bool,
    pub has_movie_reader_cache: bool,
    pub has_preview_cache: bool,
    pub has_prefetch_job: bool,
    pub has_compositor_cache: bool,
    pub temporary_animation_frame: Option<f32>,
    pub edit_point: Option<i32>,
    pub use_scene_strip_range: bool,
}
impl EditingRuntime {
    pub fn ensure_compositor_cache(&mut self) -> bool {
        self.has_compositor_cache = true;
        true
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SequencerToolSettings {
    pub fit_method: i32,
    pub snap_flag: i16,
    pub snap_mode: i16,
    pub snap_distance: i32,
    pub overlap_mode: i32,
    pub ripple_flag: i32,
    pub pivot_point: i32,
}
impl Default for SequencerToolSettings {
    fn default() -> Self {
        Self { fit_method: SEQ_SCALE_TO_FIT, snap_flag: 0, snap_mode: 0,
               snap_distance: 0, overlap_mode: SEQ_OVERLAP_SHUFFLE,
               ripple_flag: SEQ_RIPPLE_ALL_CHANNELS | SEQ_RIPPLE_MARKERS
                   | SEQ_RIPPLE_CLEAR_RANGES,
               pivot_point: 0 }
    }
}
pub fn tool_settings_init() -> SequencerToolSettings { SequencerToolSettings::default() }
pub fn tool_settings_ensure(settings: &mut Option<SequencerToolSettings>)
    -> &mut SequencerToolSettings {
    settings.get_or_insert_with(tool_settings_init)
}
pub fn tool_settings_free(settings: &mut Option<SequencerToolSettings>) { *settings = None; }
pub fn tool_settings_copy(settings: &SequencerToolSettings) -> SequencerToolSettings {
    settings.clone()
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Editing {
    pub seqbase: SeqBase,
    pub metastack: Vec<u64>,
    pub active_strip: Option<u64>,
    pub runtime: EditingRuntime,
    pub tool_settings: Option<SequencerToolSettings>,
}
pub fn editing_ensure(ed: &mut Option<Editing>) -> &mut Editing {
    ed.get_or_insert_with(Editing::default)
}
pub fn editing_free(ed: &mut Option<Editing>) { *ed = None; }
pub fn active_seqbase_get(ed: &Editing) -> &[Strip] {
    match ed.metastack.last() {
        Some(meta_id) => ed.seqbase.iter().find(|s| s.id == *meta_id)
            .map_or(&ed.seqbase, |m| &m.seqbase),
        None => &ed.seqbase,
    }
}
pub fn strip_alloc(seqbase: &mut SeqBase, timeline_frame: i32, channel: i32,
                   strip_type: u32) -> u64 {
    let id = seqbase.iter().map(|s| s.id).max().unwrap_or(0) + 1;
    seqbase.push(Strip::new(id, "", strip_type, timeline_frame as f32, channel, 0.0));
    id
}
pub fn strip_free(seqbase: &mut SeqBase, strip_id: u64) -> bool {
    let before = seqbase.len();
    seqbase.retain(|s| s.id != strip_id);
    seqbase.len() != before
}
pub fn meta_stack_active_get(ed: &Editing) -> Option<u64> { ed.metastack.last().copied() }
pub fn meta_stack_set(ed: &mut Editing, dst_meta: u64) { ed.metastack.push(dst_meta); }
pub fn meta_stack_pop(ed: &mut Editing) -> Option<u64> { ed.metastack.pop() }
pub fn is_valid_strip_channel(strip: &Strip) -> bool {
    strip.channel >= 1 && strip.channel <= MAX_CHANNELS
}
fn duplicate_recursive(strip: &Strip, next_id: &mut u64, dupe_flag: u8) -> Strip {
    *next_id += 1;
    let mut copy = strip.clone();
    copy.id = *next_id;
    if dupe_flag & STRIP_DUPLICATE_UNIQUE_NAME != 0 {
        copy.name = format!("{}.001", strip.name);
    }
    copy.seqbase = strip.seqbase.iter()
        .map(|c| duplicate_recursive(c, next_id, dupe_flag)).collect();
    copy
}
pub fn strip_duplicate_recursive(dst: &mut SeqBase, strip: &Strip, dupe_flag: u8) -> u64 {
    // Fresh ids must not collide with the source tree either (upstream
    // duplicates get new session uids).
    fn max_id(s: &Strip) -> u64 {
        s.seqbase.iter().map(max_id).fold(s.id, u64::max)
    }
    let mut next = dst.iter().map(max_id).chain([max_id(strip)]).max().unwrap_or(0);
    let copy = duplicate_recursive(strip, &mut next, dupe_flag);
    let id = copy.id;
    dst.push(copy);
    id
}
pub fn seqbase_duplicate_recursive(dst: &mut SeqBase, src: &[Strip], dupe_flag: u8) {
    for strip in src { strip_duplicate_recursive(dst, strip, dupe_flag); }
}
#[derive(Clone, Debug, Default)]
pub struct StripLookup {
    pub by_name: Vec<(String, u64)>,
    pub by_scene: Vec<(u64, u64)>,
    pub by_compositor_node_group: Vec<(u64, u64)>,
    pub effects_by_strip: Vec<(u64, u64)>,
    pub meta_by_strip: Vec<(u64, u64)>,
    pub valid: bool,
}
impl StripLookup {
    pub fn rebuild(&mut self, seqbase: &[Strip]) {
        self.by_name.clear();
        self.effects_by_strip.clear();
        self.meta_by_strip.clear();
        fn walk(strips: &[Strip], lookup: &mut StripLookup, meta: Option<u64>) {
            for s in strips {
                lookup.by_name.push((s.name.clone(), s.id));
                if let Some(m) = meta { lookup.meta_by_strip.push((s.id, m)); }
                for input in [s.input1, s.input2].into_iter().flatten() {
                    lookup.effects_by_strip.push((input, s.id));
                }
                walk(&s.seqbase, lookup, Some(s.id));
            }
        }
        walk(seqbase, self, None);
        self.valid = true;
    }
    pub fn invalidate(&mut self) { self.valid = false; }
    pub fn free(&mut self) { *self = StripLookup::default(); }
    pub fn lookup_strip_by_name(&self, key: &str) -> Option<u64> {
        self.by_name.iter().find(|(n, _)| n == key).map(|(_, id)| *id)
    }
    pub fn lookup_strips_by_scene(&self, key: u64) -> Vec<u64> {
        self.by_scene.iter().filter(|(sc, _)| *sc == key).map(|(_, id)| *id).collect()
    }
    pub fn lookup_strips_by_compositor_node_group(&self, key: u64) -> Vec<u64> {
        self.by_compositor_node_group.iter().filter(|(t, _)| *t == key)
            .map(|(_, id)| *id).collect()
    }
    pub fn lookup_effects_by_strip(&self, key: u64) -> Vec<u64> {
        self.effects_by_strip.iter().filter(|(i, _)| *i == key).map(|(_, id)| *id).collect()
    }
    pub fn lookup_meta_by_strip(&self, key: u64) -> Option<u64> {
        self.meta_by_strip.iter().find(|(id, _)| *id == key).map(|(_, m)| *m)
    }
}
pub fn movie_metadata_ensure(runtime: &mut StripRuntime) -> &mut Vec<(String, String)> {
    runtime.movie_metadata_is_loaded = true;
    runtime.movie_metadata.get_or_insert_with(Vec::new)
}
pub fn movie_metadata_invalidate(runtime: &mut StripRuntime) {
    runtime.movie_metadata = None;
    runtime.movie_metadata_is_loaded = false;
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_and_lookup() {
        let mut meta = Strip::new(1, "meta", STRIP_TYPE_META, 0.0, 1, 50.0);
        meta.seqbase.push(Strip::new(2, "child", STRIP_TYPE_MOVIE, 0.0, 1, 50.0));
        let mut dst = Vec::new();
        strip_duplicate_recursive(&mut dst, &meta, STRIP_DUPLICATE_UNIQUE_NAME);
        assert_eq!(dst[0].name, "meta.001");
        assert_ne!(dst[0].seqbase[0].id, 2);
        let mut lookup = StripLookup::default();
        lookup.rebuild(&dst);
        assert_eq!(lookup.lookup_meta_by_strip(dst[0].seqbase[0].id), Some(dst[0].id));
        assert!(is_valid_strip_channel(&dst[0]));
    }
}
