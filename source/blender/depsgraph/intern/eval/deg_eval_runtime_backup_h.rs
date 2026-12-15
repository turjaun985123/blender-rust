//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup.h` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup.h";
pub const ORIGINAL_LINES: usize = 58;
pub const STATUS: &str = "written";

pub type RuntimeHandle = u64;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AnimationBackup {
    pub need_value_backup: bool,
    pub values: usize,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SceneBackup {
    pub rigidbody_last_time: f32,
    pub audio_listener: Option<RuntimeHandle>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SoundBackup {
    pub cache: Option<RuntimeHandle>,
    pub playback_handle: Option<RuntimeHandle>,
    pub has_waveform: bool,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ObjectRuntimeBackup {
    pub base_flag: i32,
    pub modifiers: usize,
    pub pose_channels: usize,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MovieClipBackup {
    pub anim: Option<RuntimeHandle>,
    pub cache: Option<RuntimeHandle>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VolumeBackup {
    pub grids: Option<RuntimeHandle>,
    pub filepath: String,
}

/// ID slice the top-level backup dispatches on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdBlock {
    pub code: &'static str,
    pub name: String,
    pub py_instance: Option<RuntimeHandle>,
}
impl IdBlock {
    pub fn is_expanded(&self) -> bool { !self.name.is_empty() }
}

/// Runtime data preserved across a copy-on-eval refresh of one ID.
/// `have_backup` is false when the ID was never expanded, in which case
/// restore is a no-op (audio locking relies on this symmetry).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RuntimeBackup {
    pub have_backup: bool,
    pub py_instance: Option<RuntimeHandle>,
    pub animation_backup: AnimationBackup,
    pub scene_backup: SceneBackup,
    pub sound_backup: SoundBackup,
    pub object_backup: ObjectRuntimeBackup,
    pub movieclip_backup: MovieClipBackup,
    pub volume_backup: VolumeBackup,
}
impl RuntimeBackup {
    pub fn new(graph_is_active: bool) -> Self {
        Self {
            have_backup: false,
            py_instance: None,
            animation_backup: AnimationBackup {
                need_value_backup: !graph_is_active,
                values: 0,
            },
            scene_backup: SceneBackup { rigidbody_last_time: -1.0, audio_listener: None },
            ..Self::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults() {
        let backup = RuntimeBackup::new(true);
        assert!(!backup.have_backup);
        assert!(!backup.animation_backup.need_value_backup);
        assert_eq!(backup.scene_backup.rigidbody_last_time, -1.0);
        assert!(RuntimeBackup::new(false).animation_backup.need_value_backup);
    }
}
