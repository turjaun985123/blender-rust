//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_sequence.h` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_sequence.h";
pub const ORIGINAL_LINES: usize = 65;
pub const STATUS: &str = "written";

use std::collections::HashMap;

pub type SoundHandle = u64;
pub type SessionUid = u64;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StripModifierRuntime {
    pub flag: i32,
    pub last_sound_in: Option<SoundHandle>,
    pub last_sound_out: Option<SoundHandle>,
    pub params_hash: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StripModifier {
    pub persistent_uid: u64,
    pub is_sound: bool,
    pub runtime: StripModifierRuntime,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Strip {
    pub session_uid: SessionUid,
    pub scene_sound: Option<SoundHandle>,
    pub sound_time_stretch: Option<SoundHandle>,
    pub sound_time_stretch_fps: f32,
    pub modifiers: Vec<StripModifier>,
}
pub const STRIP_MODIFIER_FLAG_NONE: i32 = 0;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StripModifierDataBackup {
    pub sound_in: Option<SoundHandle>,
    pub sound_out: Option<SoundHandle>,
    pub flag: i32,
    pub params_hash: u64,
}
impl StripModifierDataBackup {
    pub fn new() -> Self {
        let mut backup = Self::default();
        backup.reset();
        backup
    }
    pub fn reset(&mut self) {
        self.sound_in = None;
        self.sound_out = None;
        self.flag = STRIP_MODIFIER_FLAG_NONE;
        self.params_hash = 0;
    }
    pub fn is_empty(&self) -> bool {
        self.sound_in.is_none() && self.sound_out.is_none()
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct StripBackup {
    pub scene_sound: Option<SoundHandle>,
    pub sound_time_stretch: Option<SoundHandle>,
    pub sound_time_stretch_fps: f32,
    pub modifiers: HashMap<u64, StripModifierDataBackup>,
}
impl StripBackup {
    pub fn new() -> Self {
        let mut backup = Self::default();
        backup.reset();
        backup
    }
    pub fn reset(&mut self) {
        self.scene_sound = None;
        self.sound_time_stretch = None;
        self.sound_time_stretch_fps = 0.0;
        self.modifiers.clear();
    }
    pub fn is_empty(&self) -> bool {
        self.scene_sound.is_none()
            && self.sound_time_stretch.is_none()
            && self.modifiers.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn emptiness_and_reset() {
        let mut backup = StripBackup::new();
        assert!(backup.is_empty());
        backup.scene_sound = Some(1);
        assert!(!backup.is_empty());
        backup.reset();
        assert!(backup.is_empty());
        assert!(StripModifierDataBackup::new().is_empty());
    }
}
