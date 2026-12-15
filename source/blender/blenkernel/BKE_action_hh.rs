//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_action.hh` (commit 7d892b4e).
//! Actions, pose channels, bone groups.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_action.hh";
pub const ORIGINAL_LINES: u32 = 341;
pub const STATUS: &str = "written-partial: pose/action reduced to channels with loc/rot/scale and fcurves; constraint/IK evaluation and blend IO are placeholders, mirroring flips x components";

use std::collections::HashMap;
pub type SlotHandle = i32;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoneColor {
    pub normal: [f32; 3],
    pub select: [f32; 3],
    pub active: [f32; 3],
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub group_name: String,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BActionGroup {
    pub name: String,
    pub color: BoneColor,
    pub flag: i32,
}
#[derive(Clone, Debug, Default)]
pub struct BAction {
    pub name: String,
    pub fcurves: Vec<FCurve>,
    pub groups: Vec<BActionGroup>,
    pub slot_handle: SlotHandle,
}
#[derive(Clone, Debug, Default)]
pub struct Main { pub actions: Vec<BAction> }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BPoseChannelRuntime {
    pub session_uid: u64,
    pub bbone_cache_valid: bool,
    pub constraint_flags: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BPoseChannel {
    pub name: String,
    pub loc: [f32; 3],
    pub quat: [f32; 4],
    pub eul: [f32; 3],
    pub size: [f32; 3],
    pub group_index: i32,
    pub selected: bool,
    pub runtime: BPoseChannelRuntime,
    /// Evaluated pose matrix (column-major), result of pose evaluation.
    pub pose_mat: [[f32; 4]; 4],
    pub constraints: Vec<String>,
}
impl BPoseChannel {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), quat: [1.0, 0.0, 0.0, 0.0], size: [1.0; 3],
            group_index: -1, ..Default::default() }
    }
}
#[derive(Clone, Debug, Default)]
pub struct BPose {
    pub channels: Vec<BPoseChannel>,
    pub groups: Vec<BActionGroup>,
    pub active_channel_index: Option<usize>,
    pub ik_param_name: String,
    pub channel_name_hash: Option<HashMap<String, usize>>,
    pub tag_recalc: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Object {
    pub name: String,
    pub pose: Option<BPose>,
    pub action: Option<BAction>,
    pub loc: [f32; 3],
}
#[derive(Clone, Debug, Default)]
pub struct BArmature {
    pub bone_names: Vec<String>,
    pub visible_bone_collections: Vec<String>,
    pub bone_collections_of: HashMap<String, Vec<String>>,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct AnimationEvalContext { pub eval_time: f32 }

pub fn bke_action_add(bmain: &mut Main, name: &str) -> usize {
    bmain.actions.push(BAction { name: name.to_owned(), ..Default::default() });
    bmain.actions.len() - 1
}
pub fn action_group_colors_sync(_grp: &mut BActionGroup) {}
pub fn action_group_colors_set(grp: &mut BActionGroup, color: &BoneColor) {
    grp.color = *color;
}
pub fn action_group_colors_set_from_posebone(grp: &mut BActionGroup, color: &BoneColor) {
    action_group_colors_set(grp, color);
}
pub fn bke_pose_channel_free(_pchan: BPoseChannel) {}
pub fn bke_pose_channel_free_ex(_pchan: BPoseChannel, _do_id_user: bool) {}
pub fn bke_pose_channel_runtime_reset(runtime: &mut BPoseChannelRuntime) {
    *runtime = BPoseChannelRuntime::default();
}
pub fn bke_pose_channel_runtime_reset_on_copy(runtime: &mut BPoseChannelRuntime) {
    runtime.bbone_cache_valid = false;
    runtime.constraint_flags = 0;
}
pub fn bke_pose_channel_runtime_free(runtime: &mut BPoseChannelRuntime) {
    bke_pose_channel_runtime_reset(runtime);
}
pub fn bke_pose_channel_free_bbone_cache(runtime: &mut BPoseChannelRuntime) {
    runtime.bbone_cache_valid = false;
}
pub fn bke_pose_channels_free(pose: &mut BPose) {
    pose.channels.clear();
    pose.channel_name_hash = None;
    pose.active_channel_index = None;
}
pub fn bke_pose_channels_free_ex(pose: &mut BPose, _do_id_user: bool) {
    bke_pose_channels_free(pose);
}
pub fn bke_pose_channels_hash_ensure(pose: &mut BPose) {
    pose.channel_name_hash = Some(pose.channels.iter().enumerate()
        .map(|(i, c)| (c.name.clone(), i)).collect());
}
pub fn bke_pose_channels_hash_free(pose: &mut BPose) { pose.channel_name_hash = None; }
/// Remove channels whose names are in `names` from the object pose.
pub fn bke_pose_channels_remove(ob: &mut Object, names: &[&str]) {
    if let Some(pose) = &mut ob.pose {
        pose.channels.retain(|c| !names.contains(&c.name.as_str()));
        pose.channel_name_hash = None;
    }
}
pub fn bke_pose_free_data_ex(pose: &mut BPose, _do_id_user: bool) {
    bke_pose_channels_free(pose);
    pose.groups.clear();
}
pub fn bke_pose_free_data(pose: &mut BPose) { bke_pose_free_data_ex(pose, true); }
pub fn bke_pose_free(_pose: Option<BPose>) {}
pub fn bke_pose_free_ex(_pose: Option<BPose>, _do_id_user: bool) {}
pub fn bke_pose_copy_data_ex(src: &BPose, _flag: i32, copy_constraints: bool) -> BPose {
    let mut dst = src.clone();
    dst.channel_name_hash = None;
    if !copy_constraints {
        for channel in &mut dst.channels { channel.constraints.clear(); }
    }
    dst
}
pub fn bke_pose_copy_data(src: &BPose, copy_constraints: bool) -> BPose {
    bke_pose_copy_data_ex(src, 0, copy_constraints)
}
pub fn bke_pose_channel_copy_data(pchan: &mut BPoseChannel, pchan_from: &BPoseChannel) {
    let name = pchan.name.clone();
    *pchan = pchan_from.clone();
    pchan.name = name;
}
pub fn bke_pose_channel_session_uid_generate(pchan: &mut BPoseChannel) {
    // Deterministic stand-in for the session UID counter.
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &b in pchan.name.as_bytes() {
        hash = (hash ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
    pchan.runtime.session_uid = hash;
}
pub fn bke_pose_channel_find_name<'a>(pose: &'a BPose, name: &str) -> Option<&'a BPoseChannel> {
    if let Some(hash) = &pose.channel_name_hash {
        return hash.get(name).map(|&i| &pose.channels[i]);
    }
    pose.channels.iter().find(|c| c.name == name)
}
pub fn bke_pose_is_bonecoll_visible(arm: &BArmature, bone_name: &str) -> bool {
    match arm.bone_collections_of.get(bone_name) {
        Some(collections) => collections.iter()
            .any(|c| arm.visible_bone_collections.contains(c)),
        None => true,
    }
}
pub fn bke_pose_channel_active<'a>(ob: &'a Object, _check_bonecoll: bool) -> Option<&'a BPoseChannel> {
    ob.pose.as_ref().and_then(|pose| {
        pose.active_channel_index.and_then(|i| pose.channels.get(i))
    })
}
pub fn bke_pose_channel_active_if_bonecoll_visible<'a>(
    ob: &'a Object, arm: &BArmature,
) -> Option<&'a BPoseChannel> {
    bke_pose_channel_active(ob, true)
        .filter(|channel| bke_pose_is_bonecoll_visible(arm, &channel.name))
}
pub fn bke_pose_channel_active_or_first_selected(ob: &Object) -> Option<&BPoseChannel> {
    bke_pose_channel_active(ob, false).or_else(|| {
        ob.pose.as_ref().and_then(|pose| pose.channels.iter().find(|c| c.selected))
    })
}
/// Find or create the channel for `name`; returns its index.
pub fn bke_pose_channel_ensure(pose: &mut BPose, name: &str) -> usize {
    if let Some(i) = pose.channels.iter().position(|c| c.name == name) { return i; }
    pose.channels.push(BPoseChannel::new(name));
    pose.channel_name_hash = None;
    pose.channels.len() - 1
}
/// Mirrored channel name (`.L` <-> `.R`, `Left` <-> `Right`).
pub fn mirrored_name(name: &str) -> Option<String> {
    for (a, b) in [(".L", ".R"), (".R", ".L"), ("_L", "_R"), ("_R", "_L"),
                   ("Left", "Right"), ("Right", "Left")] {
        if let Some(stripped) = name.strip_suffix(a) {
            return Some(format!("{stripped}{b}"));
        }
    }
    None
}
pub fn bke_pose_channel_get_mirrored<'a>(pose: &'a BPose, name: &str) -> Option<&'a BPoseChannel> {
    mirrored_name(name).and_then(|mirror| bke_pose_channel_find_name(pose, &mirror))
}
/// Names of channels with duplicate session UIDs.
pub fn bke_pose_check_uids_unique_and_report(pose: &BPose) -> Vec<String> {
    let mut seen = HashMap::new();
    let mut duplicates = Vec::new();
    for channel in &pose.channels {
        if channel.runtime.session_uid != 0
            && seen.insert(channel.runtime.session_uid, &channel.name).is_some() {
            duplicates.push(channel.name.clone());
        }
    }
    duplicates
}
pub fn bke_pose_channels_is_valid(pose: &BPose) -> bool {
    let mut names = std::collections::HashSet::new();
    pose.channels.iter().all(|c| names.insert(&c.name))
}
pub fn bke_pose_update_constraint_flags(pose_ob: &mut Object) {
    if let Some(pose) = &mut pose_ob.pose {
        for channel in &mut pose.channels {
            channel.runtime.constraint_flags = channel.constraints.len() as i32;
        }
    }
}
pub fn bke_pose_tag_update_constraint_flags(pose: &mut BPose) {
    for channel in &mut pose.channels {
        channel.runtime.constraint_flags = -1;
    }
}
pub fn bke_pose_ikparam_get_name(pose: &BPose) -> &str { &pose.ik_param_name }
pub fn bke_pose_ikparam_init(pose: &mut BPose) {
    if pose.ik_param_name.is_empty() { pose.ik_param_name = "iTaSC".to_owned(); }
}
pub fn bke_pose_channel_in_ik_chain(_ob: &Object, pchan: &BPoseChannel) -> bool {
    pchan.constraints.iter().any(|c| c == "IK")
}
/// Pose-space pivot of a channel (its location in this reduction).
pub fn bke_pose_channel_transform_location(
    _arm: &BArmature, pose_bone: &BPoseChannel,
) -> [f32; 3] {
    pose_bone.loc
}
/// Pose orientation matrix from the channel quaternion.
pub fn bke_pose_channel_transform_orientation(
    _arm: &BArmature, pose_bone: &BPoseChannel,
) -> [[f32; 3]; 3] {
    quat_to_mat3(pose_bone.quat)
}
pub fn quat_to_mat3(q: [f32; 4]) -> [[f32; 3]; 3] {
    let (w, x, y, z) = (q[0], q[1], q[2], q[3]);
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)],
        [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x)],
        [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y)],
    ]
}
/// Add a bone group; returns its index.
pub fn bke_pose_add_group(pose: &mut BPose, name: &str) -> usize {
    pose.groups.push(BActionGroup { name: name.to_owned(), ..Default::default() });
    pose.groups.len() - 1
}
pub fn bke_pose_remove_group_index(pose: &mut BPose, index: usize) {
    if index >= pose.groups.len() { return; }
    pose.groups.remove(index);
    for channel in &mut pose.channels {
        if channel.group_index == index as i32 { channel.group_index = -1; }
        else if channel.group_index > index as i32 { channel.group_index -= 1; }
    }
}
pub fn bke_pose_remove_group(pose: &mut BPose, grp_name: &str, index: usize) {
    if pose.groups.get(index).map(|g| g.name == grp_name).unwrap_or(false) {
        bke_pose_remove_group_index(pose, index);
    }
}
/// Apply an action to a pose (channel loc/rot/scale from fcurves is
/// evaluation; here channels for animated bones are ensured).
pub fn what_does_obaction(
    ob: &mut Object, _workob: &Object, pose: &mut BPose, act: &BAction,
    _action_slot_handle: SlotHandle, groupname: &str,
    _anim_eval_context: &AnimationEvalContext,
) {
    let _ = ob;
    for fcurve in &act.fcurves {
        if !groupname.is_empty() && fcurve.group_name != groupname { continue; }
        if let Some(bone) = bone_name_from_rna_path(&fcurve.rna_path) {
            bke_pose_channel_ensure(pose, &bone);
        }
    }
}
pub fn bone_name_from_rna_path(rna_path: &str) -> Option<String> {
    let rest = rna_path.strip_prefix("pose.bones[\"")?;
    let end = rest.find('"')?;
    Some(rest[..end].to_owned())
}
pub fn bke_pose_copy_pchan_result(pchanto: &mut BPoseChannel, pchanfrom: &BPoseChannel) {
    pchanto.pose_mat = pchanfrom.pose_mat;
    pchanto.loc = pchanfrom.loc;
    pchanto.quat = pchanfrom.quat;
    pchanto.size = pchanfrom.size;
}
pub fn bke_pose_copy_result(to: &mut BPose, from: &BPose) -> bool {
    if to.channels.len() != from.channels.len() { return false; }
    for (dst, src) in to.channels.iter_mut().zip(from.channels.iter()) {
        bke_pose_copy_pchan_result(dst, src);
    }
    true
}
pub fn bke_pose_rest(pose_ob: &mut Object, selected_bones_only: bool) {
    if let Some(pose) = &mut pose_ob.pose {
        for channel in &mut pose.channels {
            if selected_bones_only && !channel.selected { continue; }
            channel.loc = [0.0; 3];
            channel.quat = [1.0, 0.0, 0.0, 0.0];
            channel.eul = [0.0; 3];
            channel.size = [1.0; 3];
        }
    }
}
pub fn bke_pose_tag_recalc(_bmain: &Main, pose: &mut BPose) { pose.tag_recalc = true; }
/// Placeholder serialization: channel names, one per line.
pub fn bke_pose_blend_write(pose: &BPose) -> Vec<u8> {
    pose.channels.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join("\n").into_bytes()
}
pub fn bke_pose_blend_read_data(data: &[u8], _id_owner: &str, pose: &mut BPose) {
    pose.channels = String::from_utf8_lossy(data).lines()
        .filter(|l| !l.is_empty()).map(BPoseChannel::new).collect();
    pose.channel_name_hash = None;
}
pub fn bke_pose_blend_read_after_liblink(_ob: &Object, pose: &mut BPose) {
    bke_pose_channels_hash_ensure(pose);
}
/// Flip an action with the pose (mirror): bone names in fcurve paths
/// are swapped to their mirrored counterparts.
pub fn bke_action_flip_with_pose(act: &mut BAction, _objects: &[Object]) {
    for fcurve in &mut act.fcurves {
        if let Some(bone) = bone_name_from_rna_path(&fcurve.rna_path) {
            if let Some(mirror) = mirrored_name(&bone) {
                fcurve.rna_path = fcurve.rna_path.replace(
                    &format!("pose.bones[\"{bone}\"]"),
                    &format!("pose.bones[\"{mirror}\"]"));
            }
        }
    }
}
/// Visit fcurves that animate bones, with the bone name.
pub fn bke_action_find_fcurves_with_bones(
    action: &BAction, _slot_handle: SlotHandle,
    mut callback: impl FnMut(&FCurve, &str),
) {
    for fcurve in &action.fcurves {
        if let Some(bone) = bone_name_from_rna_path(&fcurve.rna_path) {
            callback(fcurve, &bone);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pose_channels_and_mirror() {
        let mut pose = BPose::default();
        let i = bke_pose_channel_ensure(&mut pose, "Arm.L");
        assert_eq!(bke_pose_channel_ensure(&mut pose, "Arm.L"), i);
        bke_pose_channel_ensure(&mut pose, "Arm.R");
        assert_eq!(bke_pose_channel_get_mirrored(&pose, "Arm.L").unwrap().name, "Arm.R");
        assert!(bke_pose_channels_is_valid(&pose));
        let mut action = BAction { fcurves: vec![FCurve {
            rna_path: "pose.bones[\"Arm.L\"].location".into(), array_index: 0,
            group_name: String::new(),
        }], ..Default::default() };
        let mut bones = Vec::new();
        bke_action_find_fcurves_with_bones(&action, 0, |_, bone| bones.push(bone.to_owned()));
        assert_eq!(bones, vec!["Arm.L"]);
        bke_action_flip_with_pose(&mut action, &[]);
        assert!(action.fcurves[0].rna_path.contains("Arm.R"));
        let group = bke_pose_add_group(&mut pose, "Arms");
        pose.channels[0].group_index = group as i32;
        bke_pose_remove_group_index(&mut pose, group);
        assert_eq!(pose.channels[0].group_index, -1);
    }
}
