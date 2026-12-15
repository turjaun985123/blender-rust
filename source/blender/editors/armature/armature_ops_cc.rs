//! Operator type, macro and keymap registration for the armature editor.
//! Registration itself is recorded as data (the caller appends to the real
//! operator registry); order matches upstream exactly.
pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/armature_ops.cc";
pub const ORIGINAL_LINES: u32 = 185;
pub const STATUS: &str = "written";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;

/// `ED_operatortypes_armature`: every operator appended, in order. Both
/// `ARMATURE_OT_*` (edit) and `POSE_OT_*` are registered here.
pub const OPERATOR_TYPES: &[&str] = &[
    // Edit armature.
    "ARMATURE_OT_bone_primitive_add",
    "ARMATURE_OT_align", "ARMATURE_OT_calculate_roll", "ARMATURE_OT_roll_clear",
    "ARMATURE_OT_switch_direction", "ARMATURE_OT_subdivide",
    "ARMATURE_OT_parent_set", "ARMATURE_OT_parent_clear",
    "ARMATURE_OT_select_all", "ARMATURE_OT_select_deform", "ARMATURE_OT_select_mirror",
    "ARMATURE_OT_select_more", "ARMATURE_OT_select_less", "ARMATURE_OT_select_hierarchy",
    "ARMATURE_OT_select_linked", "ARMATURE_OT_select_linked_pick",
    "ARMATURE_OT_select_similar", "ARMATURE_OT_shortest_path_pick",
    "ARMATURE_OT_delete", "ARMATURE_OT_dissolve", "ARMATURE_OT_duplicate",
    "ARMATURE_OT_duplicate_rename", "ARMATURE_OT_symmetrize", "ARMATURE_OT_extrude",
    "ARMATURE_OT_hide", "ARMATURE_OT_reveal", "ARMATURE_OT_click_extrude",
    "ARMATURE_OT_fill", "ARMATURE_OT_separate", "ARMATURE_OT_split",
    "ARMATURE_OT_autoside_names", "ARMATURE_OT_flip_names",
    "ARMATURE_OT_collection_add", "ARMATURE_OT_collection_remove",
    "ARMATURE_OT_collection_move", "ARMATURE_OT_collection_assign",
    "ARMATURE_OT_collection_create_and_assign", "ARMATURE_OT_collection_unassign",
    "ARMATURE_OT_collection_unassign_named", "ARMATURE_OT_collection_select",
    "ARMATURE_OT_collection_deselect",
    "ARMATURE_OT_move_to_collection", "ARMATURE_OT_assign_to_collection",
    // Pose.
    "POSE_OT_hide", "POSE_OT_reveal",
    "POSE_OT_armature_apply", "POSE_OT_visual_transform_apply",
    "POSE_OT_rot_clear", "POSE_OT_loc_clear", "POSE_OT_scale_clear",
    "POSE_OT_transforms_clear", "POSE_OT_user_transforms_clear",
    "POSE_OT_copy", "POSE_OT_paste",
    "POSE_OT_select_all", "POSE_OT_select_parent", "POSE_OT_select_hierarchy",
    "POSE_OT_select_linked", "POSE_OT_select_linked_pick", "POSE_OT_select_scaled",
    "POSE_OT_select_deform", "POSE_OT_select_constraint_target",
    "POSE_OT_select_constrained_by_selection", "POSE_OT_select_grouped",
    "POSE_OT_select_mirror",
    "POSE_OT_paths_calculate", "POSE_OT_paths_update", "POSE_OT_paths_clear",
    "POSE_OT_paths_range_update",
    "POSE_OT_autoside_names", "POSE_OT_flip_names",
    "POSE_OT_rotation_mode_set", "POSE_OT_quaternions_flip", "POSE_OT_propagate",
    // PoseLib.
    "POSELIB_OT_apply_pose_asset", "POSELIB_OT_blend_pose_asset",
    // Pose sliding.
    "POSE_OT_push", "POSE_OT_relax", "POSE_OT_blend_with_rest",
    "POSE_OT_breakdown", "POSE_OT_blend_to_neighbors",
];

pub fn ed_operatortypes_armature() -> &'static [&'static str] { OPERATOR_TYPES }

/// One step of an operator macro, with the RNA property preset upstream
/// applies to that step (`RNA_boolean_set` on the macro's ptr).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MacroStep {
    pub idname: &'static str,
    pub preset_bool: Option<(&'static str, bool)>,
}
const fn step(idname: &'static str) -> MacroStep { MacroStep { idname, preset_bool: None } }
const fn step_preset(idname: &'static str, prop: &'static str, v: bool) -> MacroStep {
    MacroStep { idname, preset_bool: Some((prop, v)) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorMacro {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flag: u32,
    pub steps: &'static [MacroStep],
}

/// `ED_operatormacros_armature`. Extrude has separate forked/non-forked
/// macros because the forked property cannot be set separately (bug #19733
/// noted upstream); both then translate without proportional editing.
pub const OPERATOR_MACROS: &[OperatorMacro] = &[
    OperatorMacro {
        idname: "ARMATURE_OT_duplicate_move", name: "Duplicate",
        description: "Make copies of the selected bones within the same armature and move them",
        flag: OPTYPE_UNDO | OPTYPE_REGISTER,
        steps: &[step("ARMATURE_OT_duplicate"),
                 step_preset("TRANSFORM_OT_translate", "use_proportional_edit", false)],
    },
    OperatorMacro {
        idname: "ARMATURE_OT_extrude_move", name: "Extrude",
        description: "Create new bones from the selected joints and move them",
        flag: OPTYPE_UNDO | OPTYPE_REGISTER,
        steps: &[step_preset("ARMATURE_OT_extrude", "forked", false),
                 step_preset("TRANSFORM_OT_translate", "use_proportional_edit", false)],
    },
    OperatorMacro {
        idname: "ARMATURE_OT_extrude_forked", name: "Extrude Forked",
        description: "Create new bones from the selected joints and move them",
        flag: OPTYPE_UNDO | OPTYPE_REGISTER,
        steps: &[step_preset("ARMATURE_OT_extrude", "forked", true),
                 step_preset("TRANSFORM_OT_translate", "use_proportional_edit", false)],
    },
];

pub fn ed_operatormacros_armature() -> &'static [OperatorMacro] { OPERATOR_MACROS }
pub fn find_macro(idname: &str) -> Option<&'static OperatorMacro> {
    OPERATOR_MACROS.iter().find(|m| m.idname == idname)
}

/// Poll functions gating the two keymaps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeymapPoll { EditArmature, PoseMode }
impl KeymapPoll {
    pub fn function_name(&self) -> &'static str {
        match self {
            KeymapPoll::EditArmature => "ED_operator_editarmature",
            KeymapPoll::PoseMode => "ED_operator_posemode",
        }
    }
    /// Whether the keymap is active for a mode name, as the space_view3d
    /// listener ensures it only in the matching mode.
    pub fn active_in_mode(&self, mode: &str) -> bool {
        match self {
            KeymapPoll::EditArmature => mode == "EDIT_ARMATURE",
            KeymapPoll::PoseMode => mode == "POSE",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeymapDef {
    pub name: &'static str,
    /// `SPACE_EMPTY` / `RGN_TYPE_WINDOW` upstream for both.
    pub space_type: &'static str,
    pub region_type: &'static str,
    pub poll: KeymapPoll,
}

/// `ED_keymap_armature`: both keymaps are ensured empty here; bindings are
/// added by the keyconfig, activation by the view3d listener.
pub const KEYMAPS: &[KeymapDef] = &[
    KeymapDef { name: "Armature", space_type: "SPACE_EMPTY",
                region_type: "RGN_TYPE_WINDOW", poll: KeymapPoll::EditArmature },
    KeymapDef { name: "Pose", space_type: "SPACE_EMPTY",
                region_type: "RGN_TYPE_WINDOW", poll: KeymapPoll::PoseMode },
];

pub fn ed_keymap_armature() -> &'static [KeymapDef] { KEYMAPS }

/// Registration actions in the order the three entry points perform them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistrationAction {
    AppendOperatorType(&'static str),
    AppendMacro(&'static str),
    EnsureKeymap(&'static str),
}
pub fn register_all() -> Vec<RegistrationAction> {
    let mut out: Vec<_> = OPERATOR_TYPES.iter()
        .map(|id| RegistrationAction::AppendOperatorType(id)).collect();
    out.extend(OPERATOR_MACROS.iter().map(|m| RegistrationAction::AppendMacro(m.idname)));
    out.extend(KEYMAPS.iter().map(|k| RegistrationAction::EnsureKeymap(k.name)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_order_and_uniqueness() {
        assert_eq!(OPERATOR_TYPES[0], "ARMATURE_OT_bone_primitive_add");
        assert_eq!(*OPERATOR_TYPES.last().unwrap(), "POSE_OT_blend_to_neighbors");
        let mut v = OPERATOR_TYPES.to_vec();
        let n = v.len(); v.sort_unstable(); v.dedup();
        assert_eq!(v.len(), n);
        // select_linked is registered before select_linked_pick upstream,
        // the reverse of the header declaration order.
        let pos = |s: &str| OPERATOR_TYPES.iter().position(|x| *x == s).unwrap();
        assert!(pos("ARMATURE_OT_select_linked") < pos("ARMATURE_OT_select_linked_pick"));
        assert_eq!(register_all().len(), n + 3 + 2);
    }
    #[test]
    fn macros_preset_forked_and_proportional() {
        let forked = find_macro("ARMATURE_OT_extrude_forked").unwrap();
        assert_eq!(forked.steps[0].preset_bool, Some(("forked", true)));
        assert_eq!(forked.steps[1].preset_bool, Some(("use_proportional_edit", false)));
        assert_eq!(find_macro("ARMATURE_OT_extrude_move").unwrap().steps[0].preset_bool,
                   Some(("forked", false)));
        assert!(OPERATOR_MACROS.iter().all(|m| m.flag == OPTYPE_UNDO | OPTYPE_REGISTER));
    }
    #[test]
    fn keymap_polls_gate_modes() {
        assert!(KEYMAPS[0].poll.active_in_mode("EDIT_ARMATURE"));
        assert!(!KEYMAPS[0].poll.active_in_mode("POSE"));
        assert!(KEYMAPS[1].poll.active_in_mode("POSE"));
        assert_eq!(KEYMAPS[1].poll.function_name(), "ED_operator_posemode");
    }
}
