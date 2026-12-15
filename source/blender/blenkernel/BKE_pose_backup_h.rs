//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_pose_backup.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Backup/restore of pose channel transforms around action edits.
//! Omissions: action channel traversal; backup records are real.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_pose_backup.h";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Debug, Default, PartialEq)]
pub struct PoseChannelBackup {
    pub object_name: String,
    pub bone_name: String,
    pub loc: [f32; 3],
    pub rot_quat: [f32; 4],
    pub rot_euler: [f32; 3],
    pub scale: [f32; 3],
    pub selected: bool,
}
#[derive(Clone, Debug, Default)]
pub struct PoseBackup {
    pub channels: Vec<PoseChannelBackup>,
    pub selection_relevant: bool,
}
impl PoseBackup {
    pub fn create_selected_bones(channels: Vec<PoseChannelBackup>) -> Self {
        Self { channels: channels.into_iter().filter(|c| c.selected).collect(),
               selection_relevant: true }
    }
    pub fn create_all_bones(channels: Vec<PoseChannelBackup>) -> Self {
        Self { channels, selection_relevant: false }
    }
    pub fn is_selection_relevant(&self) -> bool { self.selection_relevant }
    /// Restore into a channel list matched by (object, bone) name.
    pub fn restore(&self, channels: &mut [PoseChannelBackup]) -> usize {
        let mut restored = 0;
        for saved in &self.channels {
            if let Some(cur) = channels.iter_mut().find(|c|
                c.object_name == saved.object_name && c.bone_name == saved.bone_name) {
                cur.loc = saved.loc; cur.rot_quat = saved.rot_quat;
                cur.rot_euler = saved.rot_euler; cur.scale = saved.scale;
                restored += 1;
            }
        }
        restored
    }
    pub fn free(&mut self) { self.channels.clear(); }
}
/// Per-object backup slot (upstream stores it in ObjectRuntime).
#[derive(Default)]
pub struct ObjectPoseBackupSlot { pub backup: Option<PoseBackup> }
impl ObjectPoseBackupSlot {
    pub fn create_on_object(&mut self, channels: Vec<PoseChannelBackup>) {
        self.backup = Some(PoseBackup::create_all_bones(channels));
    }
    pub fn restore_on_object(&self, channels: &mut [PoseChannelBackup]) -> bool {
        match &self.backup { Some(b) => b.restore(channels) > 0, None => false }
    }
    pub fn clear(&mut self) { self.backup = None; }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn backup_restore() {
    let mut channels = vec![
        PoseChannelBackup { object_name: "Rig".into(), bone_name: "Arm".into(),
            loc: [1.0, 0.0, 0.0], selected: true, ..Default::default() },
        PoseChannelBackup { object_name: "Rig".into(), bone_name: "Leg".into(),
            loc: [2.0, 0.0, 0.0], selected: false, ..Default::default() },
    ];
    let backup = PoseBackup::create_selected_bones(channels.clone());
    assert_eq!(backup.channels.len(), 1);
    channels[0].loc = [9.0; 3];
    assert_eq!(backup.restore(&mut channels), 1);
    assert_eq!(channels[0].loc, [1.0, 0.0, 0.0]);
} }
