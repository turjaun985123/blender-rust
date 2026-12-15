//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_sequencer.h` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_sequencer.h";
pub const ORIGINAL_LINES: usize = 39;
pub const STATUS: &str = "written";

use std::collections::HashMap;

pub type SoundHandle = u64;
pub type SessionUid = u64;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Strip {
    pub session_uid: SessionUid,
    pub scene_sound: Option<SoundHandle>,
    pub sound_time_stretch: Option<SoundHandle>,
    pub sound_time_stretch_fps: f32,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene {
    /// `None` when the scene has no sequencer editing data.
    pub strips: Option<Vec<Strip>>,
    pub removed_scene_sounds: Vec<SoundHandle>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StripBackup {
    pub scene_sound: Option<SoundHandle>,
    pub sound_time_stretch: Option<SoundHandle>,
    pub sound_time_stretch_fps: f32,
}
impl StripBackup {
    pub fn init_from_strip(&mut self, strip: &mut Strip) {
        self.scene_sound = strip.scene_sound.take();
        self.sound_time_stretch = strip.sound_time_stretch.take();
        self.sound_time_stretch_fps = strip.sound_time_stretch_fps;
        strip.sound_time_stretch_fps = 0.0;
    }
    pub fn restore_to_strip(&mut self, strip: &mut Strip) {
        strip.scene_sound = self.scene_sound;
        strip.sound_time_stretch = self.sound_time_stretch;
        strip.sound_time_stretch_fps = self.sound_time_stretch_fps;
        *self = Self::default();
    }
    pub fn is_empty(&self) -> bool {
        self.scene_sound.is_none() && self.sound_time_stretch.is_none()
    }
}

/// Sequencer backup: per-strip backups keyed by session UID.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SequencerBackup {
    pub graph_id: u64,
    pub strips_backup: HashMap<SessionUid, StripBackup>,
}
impl SequencerBackup {
    pub fn new(graph_id: u64) -> Self {
        Self { graph_id, strips_backup: HashMap::new() }
    }
    pub fn is_empty(&self) -> bool { self.strips_backup.is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_by_default() {
        let backup = SequencerBackup::new(3);
        assert_eq!(backup.graph_id, 3);
        assert!(backup.is_empty());
    }
}
