//! Rust port of upstream Blender `source/blender/blenkernel/intern/armature_selection.cc`.
//!
//! Upstream commit: 7d892b4e. Depth-first walk of the bone tree (roots in
//! order, children recursively), callback per selected bone, and an
//! all/none-selected aggregate. The upstream `animrig::bone_is_selected`
//! predicate (selection + collection visibility) is injected as a closure
//! to keep the file self-contained; traversal/aggregation are faithful.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/armature_selection.cc";
pub const ORIGINAL_LINES: u32 = 81;
pub const STATUS: &str = "written";

use std::collections::BTreeSet;

#[derive(Clone, Debug, Default)]
pub struct Bone {
    pub name: String,
    pub children: Vec<Bone>,
}

impl Bone {
    pub fn new(name: &str, children: Vec<Bone>) -> Self {
        Self { name: name.to_string(), children }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Armature {
    pub roots: Vec<Bone>,
}

/// Upstream `SelectedBonesResult`: both flags start true and are AND-ed per
/// bone, so an empty armature reports both true.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectedBonesResult {
    pub all_bones_selected: bool,
    pub no_bones_selected: bool,
}

impl Default for SelectedBonesResult {
    fn default() -> Self {
        Self { all_bones_selected: true, no_bones_selected: true }
    }
}

fn visit_bone<'a>(
    is_selected: &dyn Fn(&Bone) -> bool,
    callback: &mut dyn FnMut(&'a Bone),
    result: &mut SelectedBonesResult,
    bone: &'a Bone,
) {
    let selected = is_selected(bone);
    result.all_bones_selected &= selected;
    result.no_bones_selected &= !selected;
    if selected {
        callback(bone);
    }
    for child in &bone.children {
        visit_bone(is_selected, callback, result, child);
    }
}

pub fn bke_armature_find_selected_bones<'a>(
    armature: &'a Armature,
    is_selected: &dyn Fn(&Bone) -> bool,
    callback: &mut dyn FnMut(&'a Bone),
) -> SelectedBonesResult {
    let mut result = SelectedBonesResult::default();
    for root in &armature.roots {
        visit_bone(is_selected, callback, &mut result, root);
    }
    result
}

pub type BoneNameSet = BTreeSet<String>;

pub fn bke_armature_find_selected_bone_names(
    armature: &Armature,
    is_selected: &dyn Fn(&Bone) -> bool,
) -> BoneNameSet {
    let mut names = BoneNameSet::new();
    bke_armature_find_selected_bones(armature, is_selected, &mut |bone| {
        names.insert(bone.name.clone());
    });
    names
}

#[derive(Clone, Debug, Default)]
pub struct PoseChannel {
    pub name: String,
    pub bone_name: String,
}

/// Empty set when there is no pose, mirroring the upstream early-out.
/// Selection is judged on the bone; the reported name is the channel's.
pub fn bke_pose_channel_find_selected_names(
    pose_channels: Option<&[PoseChannel]>,
    is_bone_selected: &dyn Fn(&str) -> bool,
) -> BoneNameSet {
    let mut names = BoneNameSet::new();
    let Some(channels) = pose_channels else { return names };
    for channel in channels {
        if is_bone_selected(&channel.bone_name) {
            names.insert(channel.name.clone());
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Armature {
        Armature { roots: vec![Bone::new("root", vec![Bone::new("a", vec![]), Bone::new("b", vec![])])] }
    }
    #[test]
    fn some_none_all() {
        let arm = fixture();
        let mut seen = Vec::new();
        let r = bke_armature_find_selected_bones(&arm, &|b| b.name != "a", &mut |b| seen.push(b.name.as_str()));
        assert_eq!(seen, ["root", "b"]);
        assert!(!r.all_bones_selected && !r.no_bones_selected);
        let none = bke_armature_find_selected_bones(&arm, &|_| false, &mut |_| {});
        assert!(!none.all_bones_selected && none.no_bones_selected);
        let all = bke_armature_find_selected_bones(&arm, &|_| true, &mut |_| {});
        assert!(all.all_bones_selected && !all.no_bones_selected);
        assert!(bke_pose_channel_find_selected_names(None, &|_| true).is_empty());
    }
}
