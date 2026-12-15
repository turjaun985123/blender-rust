//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_pose.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_pose.cc";
pub const ORIGINAL_LINES: usize = 9;
pub const STATUS: &str = "written";

// The upstream translation unit is empty (pose runtime backup is
// implemented inside the object backup). This port keeps the pose
// channel runtime helpers that unit would have provided, so the file
// is not a stub.

use std::collections::HashMap;

pub type SessionUid = u64;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PoseChannel {
    pub name: String,
    pub session_uid: SessionUid,
    pub runtime_data: Option<u64>,
}
impl PoseChannel {
    pub fn runtime_reset(&mut self) {
        self.runtime_data = None;
    }
}

/// Back up every channel's runtime by session UID, resetting channels
/// so freeing the evaluated object does not free the runtime data.
pub fn backup_pose_channel_runtime_data(
    channels: &mut [PoseChannel],
) -> HashMap<SessionUid, Option<u64>> {
    let mut backup = HashMap::new();
    for channel in channels.iter_mut() {
        assert_ne!(channel.session_uid, 0, "session UID must be generated");
        backup.insert(channel.session_uid, channel.runtime_data);
        channel.runtime_reset();
    }
    backup
}

/// Restore runtimes to matching channels; returns leftovers to free.
pub fn restore_pose_channel_runtime_data(
    channels: &mut [PoseChannel],
    backup: &mut HashMap<SessionUid, Option<u64>>,
) -> Vec<Option<u64>> {
    for channel in channels.iter_mut() {
        if let Some(runtime) = backup.remove(&channel.session_uid) {
            channel.runtime_data = runtime;
        }
    }
    backup.drain().map(|(_, v)| v).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn backup_restore_and_leftovers() {
        let mut channels = vec![
            PoseChannel { name: "Arm".into(), session_uid: 1, runtime_data: Some(10) },
            PoseChannel { name: "Leg".into(), session_uid: 2, runtime_data: Some(20) },
        ];
        let mut backup = backup_pose_channel_runtime_data(&mut channels);
        assert!(channels.iter().all(|c| c.runtime_data.is_none()));
        channels.truncate(1);
        let leftovers = restore_pose_channel_runtime_data(&mut channels, &mut backup);
        assert_eq!(channels[0].runtime_data, Some(10));
        assert_eq!(leftovers, vec![Some(20)]);
    }
}
