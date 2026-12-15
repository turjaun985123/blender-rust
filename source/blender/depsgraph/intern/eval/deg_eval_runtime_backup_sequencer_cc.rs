//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_sequencer.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_sequencer.cc";
pub const ORIGINAL_LINES: usize = 73;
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

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SequencerBackup {
    pub graph_id: u64,
    pub strips_backup: HashMap<SessionUid, StripBackup>,
}
impl SequencerBackup {
    pub fn new(graph_id: u64) -> Self {
        Self { graph_id, strips_backup: HashMap::new() }
    }
    pub fn init_from_scene(&mut self, scene: &mut Scene) {
        if let Some(strips) = scene.strips.as_mut() {
            for strip in strips.iter_mut() {
                let mut strip_backup = StripBackup::default();
                strip_backup.init_from_strip(strip);
                if !strip_backup.is_empty() {
                    assert_ne!(strip.session_uid, 0);
                    self.strips_backup.insert(strip.session_uid, strip_backup);
                }
            }
        }
    }
    pub fn restore_to_scene(&mut self, scene: &mut Scene) {
        if let Some(strips) = scene.strips.as_mut() {
            for strip in strips.iter_mut() {
                assert_ne!(strip.session_uid, 0);
                if let Some(backup) = self.strips_backup.get_mut(&strip.session_uid) {
                    backup.restore_to_strip(strip);
                }
            }
        }
        // Clean up scene sounds of strips that no longer exist.
        for backup in self.strips_backup.values_mut() {
            if let Some(scene_sound) = backup.scene_sound.take() {
                scene.removed_scene_sounds.push(scene_sound);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_and_cleanup() {
        let mut scene = Scene {
            strips: Some(vec![
                Strip { session_uid: 1, scene_sound: Some(10),
                        sound_time_stretch: None, sound_time_stretch_fps: 0.0 },
                Strip { session_uid: 2, scene_sound: None,
                        sound_time_stretch: None, sound_time_stretch_fps: 0.0 },
            ]),
            removed_scene_sounds: Vec::new(),
        };
        let mut backup = SequencerBackup::new(1);
        backup.init_from_scene(&mut scene);
        assert_eq!(backup.strips_backup.len(), 1);
        assert_eq!(scene.strips.as_ref().unwrap()[0].scene_sound, None);
        // Strip 1 removed before restore: its scene sound is cleaned up.
        scene.strips.as_mut().unwrap().remove(0);
        backup.restore_to_scene(&mut scene);
        assert_eq!(scene.removed_scene_sounds, vec![10]);
    }
    #[test]
    fn no_sequencer_data_is_noop() {
        let mut scene = Scene::default();
        let mut backup = SequencerBackup::new(1);
        backup.init_from_scene(&mut scene);
        backup.restore_to_scene(&mut scene);
        assert!(backup.strips_backup.is_empty());
    }
}
