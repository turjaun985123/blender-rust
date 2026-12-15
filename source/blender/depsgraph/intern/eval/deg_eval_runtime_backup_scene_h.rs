//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_scene.h` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_scene.h";
pub const ORIGINAL_LINES: usize = 39;
pub const STATUS: &str = "written";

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

/// Scene runtime backup: audio runtime, rigid-body last time and the
/// sequencer backup (modelled by backed-up strip session UIDs here).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SceneBackup {
    pub audio_runtime: SceneAudioRuntime,
    pub rigidbody_last_time: f32,
    pub sequencer_backup_strips: Vec<u64>,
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
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reset_defaults() {
        let backup = SceneBackup::new();
        assert_eq!(backup.rigidbody_last_time, -1.0);
        assert_eq!(backup.audio_runtime, SceneAudioRuntime::default());
    }
}
