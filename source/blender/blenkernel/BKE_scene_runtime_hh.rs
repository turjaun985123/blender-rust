//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_scene_runtime.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Scene runtime: compositor, sequencer and audio runtime state.
//! Omissions: compositor cache/eval-log and audio device handles
//! (presence flags / counts).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_scene_runtime.hh";
pub const ORIGINAL_LINES: u32 = 107;
pub const STATUS: &str = "written-partial";


#[derive(Default)]
pub struct CompositorRuntime {
    pub has_nodes_evaluation_log: bool,
    pub cache_entry_count: usize,
    pub has_preview_depsgraph: bool,
}
impl CompositorRuntime {
    pub fn clear_cache(&mut self) { self.cache_entry_count = 0; }
}
#[derive(Default)]
pub struct SequencerRuntime { pub has_depsgraph: bool }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AudioAnimationWriteState { #[default] Normal, Bake }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AudioAnimationCacheType { #[default] None, Automatic, Explicit }
#[derive(Default)]
pub struct SceneAudioRuntime {
    pub has_sound_scene: bool,
    pub has_playback_handle: bool,
    pub has_sound_scrub_handle: bool,
    pub speaker_handle_count: usize,
    pub volume_update_needed: bool,
    pub animation_cache_dirty: bool,
    pub animation_write_state: AudioAnimationWriteState,
    pub animation_cache_type: AudioAnimationCacheType,
    pub animation_cache_frame_change_handlers_hash: Option<u64>,
    pub cached_animation_frames: Vec<(i32, i32)>,
    pub has_recording: bool,
    pub has_animation_use: bool,
}
impl SceneAudioRuntime {
    pub fn new() -> Self { Self { animation_cache_dirty: true, ..Default::default() } }
    pub fn is_frame_cached(&self, frame: i32) -> bool {
        self.cached_animation_frames.iter().any(|(a, b)| frame >= *a && frame <= *b)
    }
    pub fn mark_cache_dirty(&mut self) {
        self.animation_cache_dirty = true;
        self.cached_animation_frames.clear();
    }
    pub fn add_cached_range(&mut self, start: i32, end: i32) {
        self.cached_animation_frames.push((start.min(end), start.max(end)));
        self.animation_cache_dirty = false;
    }
}
#[derive(Default)]
pub struct SceneRuntime {
    pub compositor: CompositorRuntime,
    pub sequencer: SequencerRuntime,
    pub audio: SceneAudioRuntime,
}
impl SceneRuntime {
    pub fn new() -> Self {
        Self { audio: SceneAudioRuntime::new(), ..Default::default() }
    }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn audio_cache() {
    let mut rt = SceneRuntime::new();
    assert!(rt.audio.animation_cache_dirty);
    rt.audio.add_cached_range(1, 10);
    assert!(rt.audio.is_frame_cached(5));
    assert!(!rt.audio.is_frame_cached(11));
    rt.audio.mark_cache_dirty();
    assert!(!rt.audio.is_frame_cached(5));
} }
