//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_add.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: file/movie/sound probing, ID creation and multiview path resolution are state fields, not I/O.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_add.hh";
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

pub const SEQ_LOAD_SOUND_CACHE: u32 = 1 << 1;
pub const SEQ_LOAD_SOUND_MONO: u32 = 1 << 2;
pub const SEQ_LOAD_MOVIE_SYNC_FPS: u32 = 1 << 3;
pub const SEQ_LOAD_SET_VIEW_TRANSFORM: u32 = 1 << 4;
pub const SEQ_SCALE_TO_FIT: i32 = 0;
pub const SEQ_SCALE_TO_FILL: i32 = 1;
pub const SEQ_STRETCH_TO_FILL: i32 = 2;
pub const MAX_NAME: usize = 64;
pub const FILE_MAX: usize = 1024;

/// `U.sequencer_default_strip_length` (seconds) is a caller-supplied stand-in.
pub fn default_strip_length(scene_fps: f64, default_seconds: f64) -> i32 {
    ((default_seconds * scene_fps).round() as i32).max(1)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LoadData {
    pub start_frame: i32,
    pub channel: i32,
    pub stream_index: i16,
    pub name: String,
    pub path: String,
    pub image_count: i32,
    pub image_length: i32,
    pub scene_id: Option<u64>,
    pub clip_id: Option<u64>,
    pub mask_id: Option<u64>,
    pub effect_type: u32,
    pub effect_length: i32,
    pub effect_input1: Option<u64>,
    pub effect_input2: Option<u64>,
    pub flags: u32,
    pub fit_method: i32,
    pub use_multiview: bool,
    pub views_format: i32,
    pub stereo3d_format: Option<u64>,
    pub allow_invalid_file: bool,
    pub video_stream_start: f64,
    pub adjust_playback_rate: bool,
    /// Probed source length in frames, filled by the (omitted) loader.
    pub source_length: i32,
}
pub fn add_load_data_init(name: &str, path: &str, start_frame: i32, channel: i32) -> LoadData {
    LoadData { start_frame, channel, name: name.chars().take(MAX_NAME - 1).collect(),
               path: path.chars().take(FILE_MAX - 1).collect(),
               image_count: 1, fit_method: SEQ_SCALE_TO_FIT, ..Default::default() }
}
fn push_strip(seqbase: &mut SeqBase, data: &LoadData, strip_type: u32, length: i32) -> u64 {
    let id = seqbase.iter().map(|s| s.id).max().unwrap_or(0) + 1;
    let len = if length > 0 { length } else { 1 };
    seqbase.push(Strip::new(id, &data.name, strip_type,
                            data.start_frame as f32, data.channel, len as f32));
    id
}
pub fn add_image_strip(seqbase: &mut SeqBase, data: &LoadData) -> u64 {
    let len = if data.image_length > 0 { data.image_length }
              else { data.image_count.max(1) };
    push_strip(seqbase, data, STRIP_TYPE_IMAGE, len)
}
pub fn add_sound_strip(seqbase: &mut SeqBase, data: &LoadData) -> u64 {
    push_strip(seqbase, data, STRIP_TYPE_SOUND, data.source_length)
}
pub fn add_meta_strip(seqbase: &mut SeqBase, data: &LoadData) -> u64 {
    push_strip(seqbase, data, STRIP_TYPE_META, data.source_length)
}
pub fn add_movie_strip(seqbase: &mut SeqBase, data: &LoadData) -> Option<u64> {
    if data.source_length <= 0 && !data.allow_invalid_file { return None; }
    Some(push_strip(seqbase, data, STRIP_TYPE_MOVIE, data.source_length))
}
pub fn add_scene_strip(seqbase: &mut SeqBase, data: &LoadData) -> Option<u64> {
    data.scene_id?;
    Some(push_strip(seqbase, data, STRIP_TYPE_SCENE, data.source_length))
}
pub fn add_movieclip_strip(seqbase: &mut SeqBase, data: &LoadData) -> Option<u64> {
    data.clip_id?;
    Some(push_strip(seqbase, data, STRIP_TYPE_MOVIECLIP, data.source_length))
}
pub fn add_mask_strip(seqbase: &mut SeqBase, data: &LoadData) -> Option<u64> {
    data.mask_id?;
    Some(push_strip(seqbase, data, STRIP_TYPE_MASK, data.source_length))
}
/// Effect inputs are only wired when the effect consumes inputs
/// (or is a compositor strip), mirroring `add_effect_strip`.
pub fn add_effect_strip(seqbase: &mut SeqBase, data: &LoadData, min_inputs: i32) -> u64 {
    let id = push_strip(seqbase, data, data.effect_type, data.effect_length);
    if min_inputs != 0 || data.effect_type == STRIP_TYPE_COMPOSITOR {
        if let Some(s) = seqbase.iter_mut().find(|s| s.id == id) {
            s.input1 = data.effect_input1;
            s.input2 = data.effect_input2;
        }
    }
    id
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageStripData { pub dirpath: String, pub filenames: Vec<String>, pub alpha_mode: i32 }
pub fn add_image_set_directory(data: &mut ImageStripData, dirpath: &str) {
    data.dirpath = dirpath.to_string();
}
pub fn add_image_load_file(data: &mut ImageStripData, strip_frame: usize, filename: &str) {
    if data.filenames.len() <= strip_frame { data.filenames.resize(strip_frame + 1, String::new()); }
    data.filenames[strip_frame] = filename.to_string();
}
/// Alpha mode from extension: PNG/TGA/EXR carry alpha (premultiplied default).
pub fn add_image_init_alpha_mode(data: &mut ImageStripData, filename: &str) {
    let lower = filename.to_ascii_lowercase();
    data.alpha_mode = if [".png", ".tga", ".exr"].iter().any(|e| lower.ends_with(e)) { 1 } else { 0 };
}
/// Reload/update: adopt probed length, optionally keeping the visible range.
pub fn add_update_source_duration(strip: &mut Strip, probed_length: i32, lock_range: bool) {
    if probed_length <= 0 { return; }
    if lock_range {
        strip.length = strip.length.min(probed_length as f32);
    } else {
        strip.length = probed_length as f32;
    }
}
pub fn add_reload_new_file(strip: &mut Strip, probed_length: i32, lock_range: bool) {
    add_update_source_duration(strip, probed_length, lock_range);
}
/// Returns (was_reloaded, can_produce_frames) as state.
pub fn add_movie_reload_if_needed(strip: &mut Strip, probed_length: i32,
                                  file_changed: bool) -> (bool, bool) {
    if file_changed { add_update_source_duration(strip, probed_length, false); }
    (file_changed, probed_length > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strip_range_and_effect() {
        let s = Strip::new(1, "a", STRIP_TYPE_CROSS, 10.0, 1, 20.0);
        assert_eq!(s.end(), 30.0);
        assert!(s.contains_frame(10.0) && !s.contains_frame(30.0));
        assert!(s.is_effect() && !s.has_path());
    }
}
