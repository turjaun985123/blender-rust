//! Rust port of `source/blender/editors/animation/anim_intern.hh`.
//! Internal operator-registration declarations; wmOperatorType
//! construction belongs to the window-manager layer, recorded here.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/anim_intern.hh";
pub const ORIGINAL_LINES: u32 = 135;
pub const STATUS: &str = "written";

/// Size of string buffers for animation channel displayed names.
pub const ANIM_CHAN_NAME_SIZE: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorGroup {
    KeyframeManagement,
    PerSpaceMenu,
    UiButton,
    KeyingSetButton,
    KeyingSetCollection,
    KeyingSetGeneral,
    DriverButton,
    PoseAsset,
    WorldSpaceCopyPaste,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDeclaration {
    pub register_fn: &'static str,
    pub idname: &'static str,
    pub group: OperatorGroup,
    /// Inside `blender::ed::animrig` rather than `blender`.
    pub in_ed_animrig: bool,
}
const fn d(name: &'static str, group: OperatorGroup) -> OperatorDeclaration {
    OperatorDeclaration { register_fn: name, idname: name, group, in_ed_animrig: false }
}
const fn e(name: &'static str, group: OperatorGroup) -> OperatorDeclaration {
    OperatorDeclaration { register_fn: name, idname: name, group, in_ed_animrig: true }
}
use OperatorGroup as G;

/// Every registration declared by the header, in header order.
pub const OPERATOR_DECLARATIONS: &[OperatorDeclaration] = &[
    d("ANIM_OT_keyframe_insert", G::KeyframeManagement),
    d("ANIM_OT_keyframe_delete", G::KeyframeManagement),
    d("ANIM_OT_keyframe_insert_by_name", G::KeyframeManagement),
    d("ANIM_OT_keyframe_delete_by_name", G::KeyframeManagement),
    d("ANIM_OT_keyframe_insert_menu", G::PerSpaceMenu),
    d("ANIM_OT_keyframe_delete_v3d", G::PerSpaceMenu),
    d("ANIM_OT_keyframe_delete_vse", G::PerSpaceMenu),
    d("ANIM_OT_keyframe_clear_v3d", G::PerSpaceMenu),
    d("ANIM_OT_keyframe_clear_vse", G::PerSpaceMenu),
    d("ANIM_OT_keyframe_insert_button", G::UiButton),
    d("ANIM_OT_keyframe_delete_button", G::UiButton),
    d("ANIM_OT_keyframe_clear_button", G::UiButton),
    d("ANIM_OT_keyingset_button_add", G::KeyingSetButton),
    d("ANIM_OT_keyingset_button_remove", G::KeyingSetButton),
    d("ANIM_OT_keying_set_add", G::KeyingSetCollection),
    d("ANIM_OT_keying_set_remove", G::KeyingSetCollection),
    d("ANIM_OT_keying_set_path_add", G::KeyingSetCollection),
    d("ANIM_OT_keying_set_path_remove", G::KeyingSetCollection),
    d("ANIM_OT_keying_set_active_set", G::KeyingSetGeneral),
    d("ANIM_OT_driver_button_add", G::DriverButton),
    d("ANIM_OT_driver_button_remove", G::DriverButton),
    d("ANIM_OT_driver_button_edit", G::DriverButton),
    d("ANIM_OT_copy_driver_button", G::DriverButton),
    d("ANIM_OT_paste_driver_button", G::DriverButton),
    e("POSELIB_OT_create_pose_asset", G::PoseAsset),
    e("POSELIB_OT_asset_modify", G::PoseAsset),
    e("POSELIB_OT_asset_delete", G::PoseAsset),
    e("POSELIB_OT_screenshot_preview", G::PoseAsset),
    e("ANIM_OT_world_space_copy", G::WorldSpaceCopyPaste),
    e("ANIM_OT_world_space_paste", G::WorldSpaceCopyPaste),
];

pub fn declaration(idname: &str) -> Option<&'static OperatorDeclaration> {
    OPERATOR_DECLARATIONS.iter().find(|x| x.idname == idname)
}
pub fn declarations_in(group: OperatorGroup) -> Vec<&'static OperatorDeclaration> {
    OPERATOR_DECLARATIONS.iter().filter(|x| x.group == group).collect()
}

/// Stand-in entry of the extern `builtin_keyingsets` list
/// (defined in `blender/animrig/keyingsets.cc`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyingSetRef {
    pub name: String,
    pub idname: String,
    pub builtin: bool,
}
#[derive(Clone, Debug, Default)]
pub struct BuiltinKeyingSets {
    pub sets: Vec<KeyingSetRef>,
}
impl BuiltinKeyingSets {
    pub fn find(&self, idname: &str) -> Option<&KeyingSetRef> {
        self.sets.iter().find(|s| s.idname == idname)
    }
    pub fn register(&mut self, set: KeyingSetRef) -> bool {
        if self.find(&set.idname).is_some() {
            return false;
        }
        self.sets.push(set);
        true
    }
}

/// Truncate to the fixed channel-name buffer (room for NUL), on a
/// char boundary.
pub fn truncate_chan_name(name: &str) -> String {
    if name.len() < ANIM_CHAN_NAME_SIZE {
        return name.to_string();
    }
    let mut end = ANIM_CHAN_NAME_SIZE - 1;
    while !name.is_char_boundary(end) {
        end -= 1;
    }
    name[..end].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table_complete_unique() {
        assert_eq!(OPERATOR_DECLARATIONS.len(), 30);
        let mut ids: Vec<_> = OPERATOR_DECLARATIONS.iter().map(|x| x.idname).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 30);
        assert_eq!(declarations_in(G::PoseAsset).len(), 4);
        assert_eq!(OPERATOR_DECLARATIONS.iter().filter(|x| x.in_ed_animrig).count(), 6);
        assert!(declaration("ANIM_OT_paste_driver_button").is_some());
    }
    #[test]
    fn truncation() {
        assert_eq!(truncate_chan_name(&"x".repeat(400)).len(), 255);
        assert_eq!(truncate_chan_name("loc"), "loc");
    }
}
