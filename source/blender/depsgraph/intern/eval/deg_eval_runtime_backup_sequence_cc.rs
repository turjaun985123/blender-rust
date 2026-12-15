//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_sequence.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_sequence.cc";
pub const ORIGINAL_LINES: usize = 119;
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
    pub fn init_from_modifier(&mut self, modifier: &mut StripModifier) {
        if modifier.is_sound {
            self.flag = modifier.runtime.flag;
            self.sound_in = modifier.runtime.last_sound_in.take();
            self.sound_out = modifier.runtime.last_sound_out.take();
            self.params_hash = modifier.runtime.params_hash;
        }
    }
    pub fn restore_to_modifier(&mut self, modifier: &mut StripModifier) {
        if modifier.is_sound {
            modifier.runtime.flag = self.flag;
            modifier.runtime.last_sound_in = self.sound_in;
            modifier.runtime.last_sound_out = self.sound_out;
            modifier.runtime.params_hash = self.params_hash;
        }
        self.reset();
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
    pub fn init_from_strip(&mut self, strip: &mut Strip) {
        self.scene_sound = strip.scene_sound;
        self.sound_time_stretch = strip.sound_time_stretch;
        self.sound_time_stretch_fps = strip.sound_time_stretch_fps;
        for modifier in &mut strip.modifiers {
            let mut mod_backup = StripModifierDataBackup::new();
            mod_backup.init_from_modifier(modifier);
            if !mod_backup.is_empty() {
                self.modifiers.insert(modifier.persistent_uid, mod_backup);
            }
        }
        strip.scene_sound = None;
        strip.sound_time_stretch = None;
        strip.sound_time_stretch_fps = 0.0;
    }
    pub fn restore_to_strip(&mut self, strip: &mut Strip) {
        strip.scene_sound = self.scene_sound;
        strip.sound_time_stretch = self.sound_time_stretch;
        strip.sound_time_stretch_fps = self.sound_time_stretch_fps;
        for modifier in &mut strip.modifiers {
            if let Some(mut backup) = self.modifiers.remove(&modifier.persistent_uid) {
                backup.restore_to_modifier(modifier);
            }
        }
        self.reset();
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
    fn strip_round_trip() {
        let mut strip = Strip {
            session_uid: 1,
            scene_sound: Some(10),
            sound_time_stretch: Some(11),
            sound_time_stretch_fps: 24.0,
            modifiers: vec![
                StripModifier {
                    persistent_uid: 5,
                    is_sound: true,
                    runtime: StripModifierRuntime {
                        flag: 1,
                        last_sound_in: Some(20),
                        last_sound_out: Some(21),
                        params_hash: 99,
                    },
                },
                StripModifier {
                    persistent_uid: 6,
                    is_sound: false,
                    runtime: StripModifierRuntime::default(),
                },
            ],
        };
        let mut backup = StripBackup::new();
        backup.init_from_strip(&mut strip);
        assert_eq!(strip.scene_sound, None);
        assert_eq!(strip.modifiers[0].runtime.last_sound_in, None);
        assert!(!backup.is_empty());
        backup.restore_to_strip(&mut strip);
        assert_eq!(strip.scene_sound, Some(10));
        assert_eq!(strip.sound_time_stretch_fps, 24.0);
        assert_eq!(strip.modifiers[0].runtime.last_sound_out, Some(21));
        assert_eq!(strip.modifiers[0].runtime.params_hash, 99);
        assert!(backup.is_empty());
    }
}
