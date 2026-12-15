//! Internal declarations shared by the armature editor translation units:
//! operator registration entry points, pose-sliding subject records, and
//! cross-file helper signatures. Declarations only upstream, so this port
//! is the declaration table plus the small value types it defines.
pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/armature_intern.hh";
pub const ORIGINAL_LINES: u32 = 332;
pub const STATUS: &str = "written";

/// One `void X_OT_y(wmOperatorType *)` declaration, with its defining file
/// so registration (armature_ops) can be audited against it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDecl { pub idname: &'static str, pub defined_in: &'static str }
const fn decl(idname: &'static str, defined_in: &'static str) -> OperatorDecl {
    OperatorDecl { idname, defined_in }
}

pub const ARMATURE_OPERATORS: &[OperatorDecl] = &[
    decl("ARMATURE_OT_bone_primitive_add", "armature_add.cc"),
    decl("ARMATURE_OT_align", "armature_edit.cc"),
    decl("ARMATURE_OT_calculate_roll", "armature_edit.cc"),
    decl("ARMATURE_OT_roll_clear", "armature_edit.cc"),
    decl("ARMATURE_OT_switch_direction", "armature_edit.cc"),
    decl("ARMATURE_OT_subdivide", "armature_add.cc"),
    decl("ARMATURE_OT_parent_set", "armature_relations.cc"),
    decl("ARMATURE_OT_parent_clear", "armature_relations.cc"),
    decl("ARMATURE_OT_select_all", "armature_select.cc"),
    decl("ARMATURE_OT_select_deform", "armature_select.cc"),
    decl("ARMATURE_OT_select_mirror", "armature_select.cc"),
    decl("ARMATURE_OT_select_more", "armature_select.cc"),
    decl("ARMATURE_OT_select_less", "armature_select.cc"),
    decl("ARMATURE_OT_select_hierarchy", "armature_select.cc"),
    decl("ARMATURE_OT_select_linked_pick", "armature_select.cc"),
    decl("ARMATURE_OT_select_linked", "armature_select.cc"),
    decl("ARMATURE_OT_select_similar", "armature_select.cc"),
    decl("ARMATURE_OT_shortest_path_pick", "armature_select.cc"),
    decl("ARMATURE_OT_delete", "armature_edit.cc"),
    decl("ARMATURE_OT_dissolve", "armature_edit.cc"),
    decl("ARMATURE_OT_duplicate", "armature_add.cc"),
    decl("ARMATURE_OT_duplicate_rename", "armature_add.cc"),
    decl("ARMATURE_OT_symmetrize", "armature_add.cc"),
    decl("ARMATURE_OT_extrude", "armature_add.cc"),
    decl("ARMATURE_OT_hide", "armature_edit.cc"),
    decl("ARMATURE_OT_reveal", "armature_edit.cc"),
    decl("ARMATURE_OT_click_extrude", "armature_add.cc"),
    decl("ARMATURE_OT_fill", "armature_edit.cc"),
    decl("ARMATURE_OT_separate", "armature_relations.cc"),
    decl("ARMATURE_OT_split", "armature_edit.cc"),
    decl("ARMATURE_OT_autoside_names", "armature_naming.cc"),
    decl("ARMATURE_OT_flip_names", "armature_naming.cc"),
    decl("ARMATURE_OT_collection_add", "bone_collections.cc"),
    decl("ARMATURE_OT_collection_remove", "bone_collections.cc"),
    decl("ARMATURE_OT_collection_move", "bone_collections.cc"),
    decl("ARMATURE_OT_collection_assign", "bone_collections.cc"),
    decl("ARMATURE_OT_collection_create_and_assign", "bone_collections.cc"),
    decl("ARMATURE_OT_collection_unassign", "bone_collections.cc"),
    decl("ARMATURE_OT_collection_unassign_named", "bone_collections.cc"),
    decl("ARMATURE_OT_collection_select", "bone_collections.cc"),
    decl("ARMATURE_OT_collection_deselect", "bone_collections.cc"),
    decl("ARMATURE_OT_move_to_collection", "bone_collections.cc"),
    decl("ARMATURE_OT_assign_to_collection", "bone_collections.cc"),
];

pub const POSE_OPERATORS: &[OperatorDecl] = &[
    decl("POSE_OT_hide", "pose_edit.cc"),
    decl("POSE_OT_reveal", "pose_edit.cc"),
    decl("POSE_OT_armature_apply", "pose_transform.cc"),
    decl("POSE_OT_visual_transform_apply", "pose_transform.cc"),
    decl("POSE_OT_rot_clear", "pose_transform.cc"),
    decl("POSE_OT_loc_clear", "pose_transform.cc"),
    decl("POSE_OT_scale_clear", "pose_transform.cc"),
    decl("POSE_OT_transforms_clear", "pose_transform.cc"),
    decl("POSE_OT_user_transforms_clear", "pose_transform.cc"),
    decl("POSE_OT_copy", "pose_edit.cc"),
    decl("POSE_OT_paste", "pose_edit.cc"),
    decl("POSE_OT_select_all", "pose_select.cc"),
    decl("POSE_OT_select_parent", "pose_select.cc"),
    decl("POSE_OT_select_hierarchy", "pose_select.cc"),
    decl("POSE_OT_select_linked", "pose_select.cc"),
    decl("POSE_OT_select_linked_pick", "pose_select.cc"),
    decl("POSE_OT_select_scaled", "pose_select.cc"),
    decl("POSE_OT_select_deform", "pose_select.cc"),
    decl("POSE_OT_select_constraint_target", "pose_select.cc"),
    decl("POSE_OT_select_constrained_by_selection", "pose_select.cc"),
    decl("POSE_OT_select_grouped", "pose_select.cc"),
    decl("POSE_OT_select_mirror", "pose_select.cc"),
    decl("POSE_OT_paths_calculate", "pose_edit.cc"),
    decl("POSE_OT_paths_update", "pose_edit.cc"),
    decl("POSE_OT_paths_clear", "pose_edit.cc"),
    decl("POSE_OT_paths_range_update", "pose_edit.cc"),
    decl("POSE_OT_autoside_names", "armature_naming.cc"),
    decl("POSE_OT_flip_names", "armature_naming.cc"),
    decl("POSE_OT_rotation_mode_set", "pose_edit.cc"),
    decl("POSE_OT_quaternions_flip", "pose_edit.cc"),
    decl("POSELIB_OT_apply_pose_asset", "pose_lib_2.cc"),
    decl("POSELIB_OT_blend_pose_asset", "pose_lib_2.cc"),
    decl("POSE_OT_push", "pose_slide.cc"),
    decl("POSE_OT_relax", "pose_slide.cc"),
    decl("POSE_OT_blend_with_rest", "pose_slide.cc"),
    decl("POSE_OT_breakdown", "pose_slide.cc"),
    decl("POSE_OT_blend_to_neighbors", "pose_slide.cc"),
    decl("POSE_OT_propagate", "pose_slide.cc"),
];

pub fn find_operator(idname: &str) -> Option<OperatorDecl> {
    ARMATURE_OPERATORS.iter().chain(POSE_OPERATORS).find(|d| d.idname == idname).copied()
}
pub fn operators_defined_in(file: &str) -> Vec<&'static str> {
    ARMATURE_OPERATORS.iter().chain(POSE_OPERATORS)
        .filter(|d| d.defined_in == file).map(|d| d.idname).collect()
}

/// `eAction_TransformFlags`: which channels a slide subject is animated on.
pub mod act_trans {
    pub const LOC: u32 = 1 << 0;
    pub const ROT: u32 = 1 << 1;
    pub const SCALE: u32 = 1 << 2;
    /// BBone shape: all parameters, provided one is set.
    pub const BBONE: u32 = 1 << 3;
    pub const PROP: u32 = 1 << 4;
    pub const ONLY: u32 = LOC | ROT | SCALE;
    pub const ALL: u32 = ONLY | PROP;
}

/// `PropertySnapshot`: RNA values captured for later restore; non-float
/// properties are also stored as float, length matching the property.
#[derive(Clone, Debug, PartialEq)]
pub struct PropertySnapshot { pub property: String, pub values: Vec<f32> }
impl PropertySnapshot {
    pub fn new(property: &str, values: Vec<f32>) -> Self {
        Self { property: property.to_string(), values }
    }
    pub fn restore_action(&self) -> SlideAction {
        SlideAction::RestoreProperty { property: self.property.clone(), values: self.values.clone() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rotation {
    Quat([f32; 4]),
    Euler([f32; 3]),
    AxisAngle { axis: [f32; 3], angle: f32 },
}
impl Default for Rotation {
    fn default() -> Self { Rotation::Quat([1.0, 0.0, 0.0, 0.0]) }
}

/// `SlideSubject`: one transformable wrapped for pose sliding, holding its
/// start-of-operator transform so each modal step can restore it first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SlideSubject {
    pub transformable: String,
    pub fcurve_paths: Vec<String>,
    pub transform_flag: u32,
    pub old_loc: [f32; 3],
    pub old_rot: Rotation,
    pub old_scale: [f32; 3],
    /// Extra non-custom properties (bbone data for bones).
    pub additional_properties: Vec<PropertySnapshot>,
    pub properties: Vec<PropertySnapshot>,
    pub system_properties: Vec<PropertySnapshot>,
}
impl SlideSubject {
    pub fn has(&self, flag: u32) -> bool { self.transform_flag & flag != 0 }
    pub fn reset_actions(&self) -> Vec<SlideAction> {
        let mut out = vec![SlideAction::RestoreTransform {
            subject: self.transformable.clone(),
            loc: self.old_loc, rot: self.old_rot, scale: self.old_scale,
        }];
        for list in [&self.additional_properties, &self.properties, &self.system_properties] {
            out.extend(list.iter().map(|p| p.restore_action()));
        }
        out
    }
}

/// Side effects the slide helpers perform through RNA/depsgraph upstream.
#[derive(Clone, Debug, PartialEq)]
pub enum SlideAction {
    RestoreTransform { subject: String, loc: [f32; 3], rot: Rotation, scale: [f32; 3] },
    RestoreProperty { property: String, values: Vec<f32> },
    Refresh { subject: String },
    Autokey { subject: String },
}

pub fn slide_subjects_reset(subjects: &[SlideSubject]) -> Vec<SlideAction> {
    subjects.iter().flat_map(|s| s.reset_actions()).collect()
}
pub fn slide_subjects_refresh(subject: &SlideSubject) -> SlideAction {
    SlideAction::Refresh { subject: subject.transformable.clone() }
}
pub fn slide_subjects_autokey(subjects: &[SlideSubject]) -> Vec<SlideAction> {
    subjects.iter().map(|s| SlideAction::Autokey { subject: s.transformable.clone() }).collect()
}

/// Cross-file helpers declared at the bottom of the header; implementations
/// live in the named files' ports.
pub const HELPER_DECLS: &[OperatorDecl] = &[
    decl("make_boneList", "armature_utils.cc"),
    decl("duplicateEditBone", "armature_add.cc"),
    decl("duplicateEditBoneObjects", "armature_add.cc"),
    decl("add_points_bone", "armature_add.cc"),
    decl("bone_free", "armature_utils.cc"),
    decl("armature_tag_select_mirrored", "armature_utils.cc"),
    decl("armature_select_mirrored_ex", "armature_utils.cc"),
    decl("armature_select_mirrored", "armature_utils.cc"),
    decl("armature_tag_unselect", "armature_utils.cc"),
    decl("ED_armature_pick_ebone_from_selectbuffer", "armature_select.cc"),
    decl("ED_armature_pick_pchan_from_selectbuffer", "armature_select.cc"),
    decl("ED_armature_pick_bone_from_selectbuffer", "armature_select.cc"),
    decl("bone_looper", "armature_utils.cc"),
];

/// `bone_looper`: a nonzero callback result stops the walk and propagates.
pub fn bone_looper<B, F: FnMut(&B) -> i32>(bones: &[B], mut bone_func: F) -> i32 {
    for bone in bones {
        let r = bone_func(bone);
        if r != 0 { return r; }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn operator_tables_have_no_duplicates() {
        let mut names: Vec<_> = ARMATURE_OPERATORS.iter().chain(POSE_OPERATORS)
            .map(|d| d.idname).collect();
        let total = names.len();
        names.sort_unstable(); names.dedup();
        assert_eq!(names.len(), total);
        assert_eq!(find_operator("ARMATURE_OT_subdivide").unwrap().defined_in, "armature_add.cc");
        assert!(find_operator("ARMATURE_OT_nope").is_none());
        assert!(operators_defined_in("armature_select.cc").contains(&"ARMATURE_OT_select_all"));
    }
    #[test]
    fn transform_flags_compose() {
        assert_eq!(act_trans::ONLY, 0b00111);
        assert_eq!(act_trans::ALL & act_trans::BBONE, 0);
    }
    #[test]
    fn slide_reset_restores_everything() {
        let s = SlideSubject {
            transformable: "spine".into(), old_loc: [1.0, 2.0, 3.0],
            properties: vec![PropertySnapshot::new("ik", vec![0.5])],
            ..Default::default()
        };
        let actions = slide_subjects_reset(&[s]);
        assert_eq!(actions.len(), 2);
        assert!(matches!(actions[0], SlideAction::RestoreTransform { .. }));
    }
    #[test]
    fn looper_stops_on_nonzero() {
        let mut seen = 0;
        let r = bone_looper(&[1, 2, 3], |b| { seen += 1; if *b == 2 { 7 } else { 0 } });
        assert_eq!((r, seen), (7, 2));
    }
}
