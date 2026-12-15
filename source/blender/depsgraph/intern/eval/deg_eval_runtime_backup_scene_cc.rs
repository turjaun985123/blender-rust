//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_scene.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_scene.cc";
pub const ORIGINAL_LINES: usize = 59;
pub const STATUS: &str = "written-partial: sound lock modelled as counter; sequencer strip backup delegated to callback lists";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SceneAudioRuntime {
    pub listener: Option<u64>,
    pub scene_sound: Option<u64>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene {
    pub audio_runtime: SceneAudioRuntime,
    pub rigidbody_last_time: Option<f32>,
    pub sequencer_strips: Vec<u64>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SceneBackup {
    pub audio_runtime: SceneAudioRuntime,
    pub rigidbody_last_time: f32,
    pub sequencer_backup_strips: Vec<u64>,
    pub sound_lock_depth: i32,
}
impl SceneBackup {
    pub fn new() -> Self {
        let mut backup = Self::default();
        backup.reset();
        backup
    }
    pub fn reset(&mut self) {
        self.audio_runtime = SceneAudioRuntime::default();
        self.rigidbody_last_time = -1.0;
    }
    /// Lock sound, take audio runtime and rigid-body time out of the
    /// scene, and back up sequencer strips.
    pub fn init_from_scene(&mut self, scene: &mut Scene) {
        self.sound_lock_depth += 1;
        if let Some(last_time) = scene.rigidbody_last_time {
            self.rigidbody_last_time = last_time;
        }
        self.audio_runtime = std::mem::take(&mut scene.audio_runtime);
        self.sequencer_backup_strips = scene.sequencer_strips.clone();
    }
    pub fn restore_to_scene(&mut self, scene: &mut Scene) {
        scene.audio_runtime = std::mem::take(&mut self.audio_runtime);
        if scene.rigidbody_last_time.is_some() {
            scene.rigidbody_last_time = Some(self.rigidbody_last_time);
        }
        scene.sequencer_strips = self.sequencer_backup_strips.clone();
        self.sound_lock_depth -= 1;
        self.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let mut scene = Scene {
            audio_runtime: SceneAudioRuntime { listener: Some(1), scene_sound: Some(2) },
            rigidbody_last_time: Some(3.5),
            sequencer_strips: vec![7, 8],
        };
        let mut backup = SceneBackup::new();
        backup.init_from_scene(&mut scene);
        assert_eq!(scene.audio_runtime, SceneAudioRuntime::default());
        assert_eq!(backup.sound_lock_depth, 1);
        scene.rigidbody_last_time = Some(0.0);
        backup.restore_to_scene(&mut scene);
        assert_eq!(scene.audio_runtime.listener, Some(1));
        assert_eq!(scene.rigidbody_last_time, Some(3.5));
        assert_eq!(backup.sound_lock_depth, 0);
        assert_eq!(backup.rigidbody_last_time, -1.0);
    }
}
