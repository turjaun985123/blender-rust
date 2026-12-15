//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_pose.h` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_pose.h";
pub const ORIGINAL_LINES: usize = 13;
pub const STATUS: &str = "written";

use std::collections::HashMap;

pub type SessionUid = u64;
pub type RuntimeHandle = u64;

/// Pose channel runtime slice backed up across copy-on-eval. The
/// upstream header is an empty namespace; the pose backup itself lives
/// in the object backup, keyed by pose channel session UID.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PoseChannelRuntime {
    pub session_uid: SessionUid,
    pub custom_transforms: Option<RuntimeHandle>,
    pub ik_data: Option<RuntimeHandle>,
}
impl PoseChannelRuntime {
    pub fn reset(&mut self) {
        let uid = self.session_uid;
        *self = Self::default();
        self.session_uid = uid;
    }
    pub fn is_generated_uid(&self) -> bool { self.session_uid != 0 }
}

#[derive(Debug, Clone, Default)]
pub struct PoseRuntimeBackup {
    pub channels: HashMap<SessionUid, PoseChannelRuntime>,
}
impl PoseRuntimeBackup {
    pub fn backup_channel(&mut self, channel: &mut PoseChannelRuntime) {
        assert!(channel.is_generated_uid());
        self.channels.insert(channel.session_uid, channel.clone());
        channel.reset();
    }
    pub fn restore_channel(&mut self, channel: &mut PoseChannelRuntime) -> bool {
        match self.channels.remove(&channel.session_uid) {
            Some(runtime) => {
                *channel = runtime;
                true
            }
            None => false,
        }
    }
    /// Leftover runtimes whose channels vanished; caller frees them.
    pub fn take_leftovers(&mut self) -> Vec<PoseChannelRuntime> {
        self.channels.drain().map(|(_, v)| v).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn backup_and_restore_by_uid() {
        let mut backup = PoseRuntimeBackup::default();
        let mut channel = PoseChannelRuntime {
            session_uid: 7, custom_transforms: Some(1), ik_data: None,
        };
        backup.backup_channel(&mut channel);
        assert_eq!(channel.custom_transforms, None);
        assert_eq!(channel.session_uid, 7);
        assert!(backup.restore_channel(&mut channel));
        assert_eq!(channel.custom_transforms, Some(1));
        assert!(backup.take_leftovers().is_empty());
    }
}
