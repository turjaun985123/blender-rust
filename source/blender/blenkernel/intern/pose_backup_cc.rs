//! Pose backup: snapshot pose channels animated by an action so an operator
//! can restore them afterwards.
//!
//! Upstream stores raw pointers to live pose channels plus shallow copies of
//! their data and deep copies of their ID properties. Here channels are
//! addressed by (object index, bone name) and the snapshot is an owned clone,
//! which keeps the same create/restore semantics without aliasing. The action
//! side is reduced to the list of bone names its FCurves target, in order,
//! duplicates included (deduplication happens here, as upstream).

use std::collections::{BTreeMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/pose_backup.cc";
pub const ORIGINAL_LINES: u32 = 221;
pub const STATUS: &str = "written-partial: action slot/FCurve traversal is reduced to caller-supplied animated bone names; IDProperty deep copy/sync is a generic property map; constraint settings are not restored (same limitation as upstream)";

/// `bPoseChannel.flag` selection bit (DNA_action_types.h).
pub const POSE_SELECTED: i16 = 1 << 6;
pub const POSE_SELECTED_ROOT: i16 = 1 << 7;
pub const POSE_SELECTED_TIP: i16 = 1 << 8;

/// Property bag standing in for an IDProperty group: name -> scalar value.
/// Syncing copies values for keys present in both, matching the upstream
/// group-sync behaviour of not adding/removing properties at restore time.
pub type PropertyGroup = BTreeMap<String, f64>;

pub fn sync_property_values(dst: &mut PropertyGroup, src: &PropertyGroup) {
    for (key, value) in dst.iter_mut() {
        if let Some(src_value) = src.get(key) {
            *value = *src_value;
        }
    }
}

/// The animatable state of one pose channel that a backup preserves.
#[derive(Debug, Clone, PartialEq)]
pub struct PoseChannel {
    pub name: String,
    pub flag: i16,
    pub loc: [f32; 3],
    pub rot_quat: [f32; 4],
    pub rot_euler: [f32; 3],
    pub scale: [f32; 3],
    /// Rotation mode and other scalar channel settings, kept opaque.
    pub settings: [i32; 4],
    pub props: Option<PropertyGroup>,
    pub system_props: Option<PropertyGroup>,
}

impl PoseChannel {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            flag: 0,
            loc: [0.0; 3],
            rot_quat: [1.0, 0.0, 0.0, 0.0],
            rot_euler: [0.0; 3],
            scale: [1.0; 3],
            settings: [0; 4],
            props: None,
            system_props: None,
        }
    }

    pub fn is_selected(&self) -> bool {
        self.flag & POSE_SELECTED != 0
    }
}

/// An armature object: an ordered set of pose channels plus the runtime
/// backup slot upstream hangs off the object.
#[derive(Debug, Clone, Default)]
pub struct PoseObject {
    pub name: String,
    pub channels: Vec<PoseChannel>,
    pub pose_backup: Option<PoseBackup>,
}

impl PoseObject {
    pub fn channel(&self, name: &str) -> Option<&PoseChannel> {
        self.channels.iter().find(|c| c.name == name)
    }
    pub fn channel_mut(&mut self, name: &str) -> Option<&mut PoseChannel> {
        self.channels.iter_mut().find(|c| c.name == name)
    }
    pub fn selected_names(&self) -> HashSet<String> {
        self.channels
            .iter()
            .filter(|c| c.is_selected())
            .map(|c| c.name.clone())
            .collect()
    }
}

/// Snapshot of one channel. `owner`/`bone` identify the live channel the
/// snapshot restores into.
#[derive(Debug, Clone, PartialEq)]
pub struct PoseChannelBackup {
    pub owner: usize,
    pub bone: String,
    pub old_data: PoseChannel,
    pub old_props: Option<PropertyGroup>,
    pub old_system_props: Option<PropertyGroup>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PoseBackup {
    pub is_bone_selection_relevant: bool,
    pub backups: Vec<PoseChannelBackup>,
}

fn backup_object(
    owner: usize,
    object: &PoseObject,
    animated_bones: &[String],
    selected: Option<&HashSet<String>>,
    backup: &mut PoseBackup,
) {
    let mut done: HashSet<&str> = HashSet::new();
    for bone_name in animated_bones {
        if !done.insert(bone_name.as_str()) {
            continue; // Each bone is backed up once.
        }
        let Some(channel) = object.channel(bone_name) else {
            continue; // FCurve targets a bone that does not exist.
        };
        if let Some(selected) = selected {
            if !selected.contains(bone_name) {
                continue;
            }
        }
        backup.backups.push(PoseChannelBackup {
            owner,
            bone: bone_name.clone(),
            old_data: channel.clone(),
            old_props: channel.props.clone(),
            old_system_props: channel.system_props.clone(),
        });
    }
}

/// Selected channels across all objects, as (object, bone) pairs. When every
/// bone is selected the result is empty: upstream then treats the selection
/// as irrelevant, i.e. like no selection at all.
pub fn armature_find_selected_pose_bones(objects: &[PoseObject]) -> HashSet<(usize, String)> {
    let mut selected = HashSet::new();
    let mut all_selected = true;
    for (index, object) in objects.iter().enumerate() {
        for channel in &object.channels {
            if channel.is_selected() {
                selected.insert((index, channel.name.clone()));
            } else {
                all_selected = false;
            }
        }
    }
    if all_selected {
        HashSet::new()
    } else {
        selected
    }
}

/// Back up every channel the action animates, on every object.
pub fn pose_backup_create_all_bones(
    objects: &[PoseObject],
    animated_bones: &[String],
) -> PoseBackup {
    let mut backup = PoseBackup {
        is_bone_selection_relevant: false,
        backups: Vec::new(),
    };
    for (index, object) in objects.iter().enumerate() {
        backup_object(index, object, animated_bones, None, &mut backup);
    }
    backup
}

/// Back up animated channels, restricted to the current bone selection when
/// that selection is a proper subset of all bones.
pub fn pose_backup_create_selected_bones(
    objects: &[PoseObject],
    animated_bones: &[String],
) -> PoseBackup {
    let selected = armature_find_selected_pose_bones(objects);
    let mut backup = PoseBackup {
        is_bone_selection_relevant: !selected.is_empty(),
        backups: Vec::new(),
    };
    for (index, object) in objects.iter().enumerate() {
        let names = object.selected_names();
        let filter = if backup.is_bone_selection_relevant {
            Some(&names)
        } else {
            None
        };
        backup_object(index, object, animated_bones, filter, &mut backup);
    }
    backup
}

impl PoseBackup {
    pub fn is_selection_relevant(&self) -> bool {
        self.is_bone_selection_relevant
    }

    /// Write every snapshot back into its live channel. Channels that have
    /// vanished since the backup are skipped. Property groups are synced
    /// (values only) rather than replaced, as upstream.
    pub fn restore(&self, objects: &mut [PoseObject]) {
        for entry in &self.backups {
            let Some(object) = objects.get_mut(entry.owner) else {
                continue;
            };
            let Some(channel) = object.channel_mut(&entry.bone) else {
                continue;
            };
            let live_props = channel.props.take();
            let live_system = channel.system_props.take();
            *channel = entry.old_data.clone();
            channel.props = live_props;
            channel.system_props = live_system;
            if let (Some(dst), Some(src)) = (&mut channel.props, &entry.old_props) {
                sync_property_values(dst, src);
            }
            if let (Some(dst), Some(src)) = (&mut channel.system_props, &entry.old_system_props) {
                sync_property_values(dst, src);
            }
        }
    }
}

/// Create a backup on a single object, replacing any previous one.
pub fn pose_backup_create_on_object(object: &mut PoseObject, animated_bones: &[String]) {
    pose_backup_clear(object);
    let backup = {
        let slice = std::slice::from_ref(&*object);
        pose_backup_create_all_bones(slice, animated_bones)
    };
    object.pose_backup = Some(backup);
}

/// Restore the object's stored backup; false when there is none.
pub fn pose_backup_restore_on_object(object: &mut PoseObject) -> bool {
    let Some(backup) = object.pose_backup.take() else {
        return false;
    };
    backup.restore(std::slice::from_mut(object));
    object.pose_backup = Some(backup);
    true
}

pub fn pose_backup_clear(object: &mut PoseObject) {
    object.pose_backup = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rig() -> Vec<PoseObject> {
        let mut a = PoseChannel::new("root");
        a.loc = [1.0, 0.0, 0.0];
        let mut b = PoseChannel::new("spine");
        b.flag |= POSE_SELECTED;
        b.props = Some(BTreeMap::from([("weight".to_string(), 0.5)]));
        vec![PoseObject {
            name: "Armature".into(),
            channels: vec![a, b],
            pose_backup: None,
        }]
    }

    #[test]
    fn all_bones_dedupes_and_skips_missing() {
        let objects = rig();
        let bones = vec!["root".into(), "root".into(), "ghost".into(), "spine".into()];
        let backup = pose_backup_create_all_bones(&objects, &bones);
        assert_eq!(backup.backups.len(), 2);
        assert!(!backup.is_selection_relevant());
    }

    #[test]
    fn selected_bones_filters() {
        let objects = rig();
        let bones = vec!["root".into(), "spine".into()];
        let backup = pose_backup_create_selected_bones(&objects, &bones);
        assert!(backup.is_selection_relevant());
        assert_eq!(backup.backups.len(), 1);
        assert_eq!(backup.backups[0].bone, "spine");
    }

    #[test]
    fn all_selected_means_selection_irrelevant() {
        let mut objects = rig();
        objects[0].channels[0].flag |= POSE_SELECTED;
        assert!(armature_find_selected_pose_bones(&objects).is_empty());
        let backup = pose_backup_create_selected_bones(&objects, &["root".into()]);
        assert!(!backup.is_selection_relevant());
        assert_eq!(backup.backups.len(), 1);
    }

    #[test]
    fn restore_writes_back_and_syncs_props() {
        let mut objects = rig();
        let backup = pose_backup_create_all_bones(&objects, &["root".into(), "spine".into()]);
        objects[0].channels[0].loc = [9.0; 3];
        objects[0].channels[1]
            .props
            .as_mut()
            .unwrap()
            .insert("weight".into(), 2.0);
        objects[0].channels[1]
            .props
            .as_mut()
            .unwrap()
            .insert("extra".into(), 7.0);
        backup.restore(&mut objects);
        assert_eq!(objects[0].channels[0].loc, [1.0, 0.0, 0.0]);
        let props = objects[0].channels[1].props.as_ref().unwrap();
        assert_eq!(props["weight"], 0.5);
        assert_eq!(props["extra"], 7.0); // Sync does not remove live keys.
    }

    #[test]
    fn on_object_round_trip() {
        let mut object = rig().into_iter().next().unwrap();
        assert!(!pose_backup_restore_on_object(&mut object));
        pose_backup_create_on_object(&mut object, &["root".into()]);
        object.channels[0].loc = [5.0; 3];
        assert!(pose_backup_restore_on_object(&mut object));
        assert_eq!(object.channels[0].loc, [1.0, 0.0, 0.0]);
        pose_backup_clear(&mut object);
        assert!(!pose_backup_restore_on_object(&mut object));
    }
}
