//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_scene_strip.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: scene playback range from stand-in scene record.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_scene_strip.hh";
pub const ORIGINAL_LINES: u32 = 40;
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScenePlaybackRange {
    pub start_frame: i32,
    pub end_frame: i32,
    pub use_scene_strip_range: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneLite {
    pub id: u64,
    pub frame_start: i32,
    pub frame_end: i32,
    pub seqbase: SeqBase,
    /// Strip id -> referenced scene id.
    pub strip_scenes: Vec<(u64, u64)>,
    pub use_scene_strip_range: bool,
}
/// First unmuted scene strip used for time sync, if any.
pub fn scene_strip_for_time_sync_get(scene: &SceneLite) -> Option<u64> {
    scene.seqbase.iter()
        .find(|s| s.strip_type == STRIP_TYPE_SCENE && !s.muted)
        .map(|s| s.id)
}
pub fn scene_strip_frame_range_get(scene: &SceneLite) -> Option<ScenePlaybackRange> {
    if !scene.use_scene_strip_range { return None; }
    let id = scene_strip_for_time_sync_get(scene)?;
    let strip = scene.seqbase.iter().find(|s| s.id == id)?;
    Some(ScenePlaybackRange { start_frame: strip.content_start() as i32,
                              end_frame: strip.content_end() as i32 - 1,
                              use_scene_strip_range: true })
}
pub fn scene_playback_range_get(scene: &SceneLite) -> ScenePlaybackRange {
    scene_strip_frame_range_get(scene).unwrap_or(ScenePlaybackRange {
        start_frame: scene.frame_start, end_frame: scene.frame_end,
        use_scene_strip_range: false })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn range_fallback() {
        let mut scene = SceneLite { id: 1, frame_start: 1, frame_end: 250,
                                    ..Default::default() };
        assert_eq!(scene_playback_range_get(&scene).end_frame, 250);
        scene.seqbase.push(Strip::new(2, "sc", STRIP_TYPE_SCENE, 10.0, 1, 50.0));
        scene.use_scene_strip_range = true;
        let range = scene_playback_range_get(&scene);
        assert_eq!((range.start_frame, range.end_frame), (10, 59));
    }
}
