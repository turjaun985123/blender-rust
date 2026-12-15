//! Armature edit/pose editor API: edit bones, selection, mirroring, pose mode entry/exit and operators.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_armature.hh";
pub const ORIGINAL_LINES: u32 = 352;
pub const STATUS: &str = "written-partial: edit-bone/selection logic over stand-ins; viewport picking, RNA and depsgraph execution recorded as actions";

/// Preprocessor constants declared by the header (name, value text).
pub const DEFINES: &[(&str, &str)] = &[
    ("BONESEL_ROOT", "(1u << 29)"),
    ("BONESEL_TIP", "(1u << 30)"),
    ("BONESEL_BONE", "(1u << 31)"),
    ("BONESEL_ANY", "(BONESEL_TIP | BONESEL_ROOT | BONESEL_BONE)"),
    ("BONE_SELECT_PARENT", "0"),
    ("BONE_SELECT_CHILD", "1"),
    ("ARM_GROUPS_NAME", "1"),
    ("ARM_GROUPS_ENVELOPE", "2"),
    ("ARM_GROUPS_AUTO", "3"),
];
pub fn define_value(name: &str) -> Option<&'static str> {
    DEFINES.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}
pub const BONESEL_ROOT: i64 = 1 << 29;
pub const BONESEL_TIP: i64 = 1 << 30;
pub const BONESEL_BONE: i64 = 1 << 31;
pub const BONE_SELECT_PARENT: i64 = 0;
pub const BONE_SELECT_CHILD: i64 = 1;
pub const ARM_GROUPS_NAME: i64 = 1;
pub const ARM_GROUPS_ENVELOPE: i64 = 2;
pub const ARM_GROUPS_AUTO: i64 = 3;

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "Base"),
    ("struct", "Bone"),
    ("struct", "Depsgraph"),
    ("struct", "EditBone"),
    ("struct", "GPUSelectResult"),
    ("struct", "Main"),
    ("struct", "Mesh"),
    ("struct", "MeshDeformModifierData"),
    ("struct", "Object"),
    ("struct", "ReportList"),
    ("struct", "Scene"),
    ("struct", "SelectPick_Params"),
    ("struct", "UndoType"),
    ("struct", "View3D"),
    ("struct", "ViewLayer"),
    ("struct", "bArmature"),
    ("struct", "bContext"),
    ("struct", "bPoseChannel"),
    ("struct", "wmKeyConfig"),
    ("struct", "wmOperator"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_armature_ebone_add", signature: "EditBone * ED_armature_ebone_add(bArmature *arm, const char *name)", category: "editor" },
    FunctionSpec { name: "ED_armature_ebone_add_primitive", signature: "EditBone * ED_armature_ebone_add_primitive(Object *obedit_arm, float length, bool view_aligned)", category: "editor" },
    FunctionSpec { name: "ED_armature_ebone_copy", signature: "void ED_armature_ebone_copy(EditBone *dest, const EditBone *source)", category: "editor" },
    FunctionSpec { name: "ED_armature_context", signature: "bArmature * ED_armature_context(const bContext *C)", category: "editor" },
    FunctionSpec { name: "ED_armature_ebone_roll_to_vector", signature: "float ED_armature_ebone_roll_to_vector(const EditBone *bone, const float align_axis[3], bool axis_only)", category: "editor" },
    FunctionSpec { name: "ED_armature_origin_set", signature: "void ED_armature_origin_set(Main *bmain, Object *ob, const float cursor[3], int centermode, int around)", category: "editor" },
    FunctionSpec { name: "ED_armature_edit_transform", signature: "void ED_armature_edit_transform(bArmature *arm, const float mat[4][4], bool do_props)", category: "editor" },
    FunctionSpec { name: "ED_armature_transform", signature: "void ED_armature_transform(bArmature *arm, const float mat[4][4], bool do_props)", category: "editor" },
    FunctionSpec { name: "ED_armature_ebone_unique_name", signature: "void ED_armature_ebone_unique_name(ListBaseT<EditBone> *ebones, char *name, EditBone *bone)", category: "editor" },
    FunctionSpec { name: "ED_armature_bone_rename", signature: "void ED_armature_bone_rename(Main *bmain, bArmature *arm, const char *oldnamep, const char *newnamep)", category: "editor" },
    FunctionSpec { name: "ED_armature_bones_flip_names", signature: "void ED_armature_bones_flip_names(Main *bmain, bArmature *arm, ListBaseT<LinkData> *bones_names, bool do_strip_numbers)", category: "editor" },
    FunctionSpec { name: "ED_operatortypes_armature", signature: "void ED_operatortypes_armature()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatormacros_armature", signature: "void ED_operatormacros_armature()", category: "operator-registration" },
    FunctionSpec { name: "ED_keymap_armature", signature: "void ED_keymap_armature(wmKeyConfig *keyconf)", category: "keymap-registration" },
    FunctionSpec { name: "ED_armature_join_objects_exec", signature: "wmOperatorStatus ED_armature_join_objects_exec(bContext *C, wmOperator *op)", category: "join" },
    FunctionSpec { name: "ED_armature_selectresult_is_bone", signature: "bool ED_armature_selectresult_is_bone(const GPUSelectResult &hit_result)", category: "selection" },
    FunctionSpec { name: "ED_armature_base_and_ebone_from_select_buffer", signature: "Base * ED_armature_base_and_ebone_from_select_buffer(Span<Base *> bases, unsigned int select_id, EditBone **r_ebone)", category: "selection" },
    FunctionSpec { name: "ED_armature_object_and_ebone_from_select_buffer", signature: "Object * ED_armature_object_and_ebone_from_select_buffer(Span<Object *> objects, unsigned int select_id, EditBone **r_ebone)", category: "selection" },
    FunctionSpec { name: "ED_armature_base_and_pchan_from_select_buffer", signature: "Base * ED_armature_base_and_pchan_from_select_buffer(Span<Base *> bases, unsigned int select_id, bPoseChannel **r_pchan)", category: "selection" },
    FunctionSpec { name: "ED_armature_base_and_bone_from_select_buffer", signature: "Base * ED_armature_base_and_bone_from_select_buffer(Span<Base *> bases, unsigned int select_id, Bone **r_bone)", category: "selection" },
    FunctionSpec { name: "ED_armature_edit_deselect_all", signature: "bool ED_armature_edit_deselect_all(Object *obedit)", category: "selection" },
    FunctionSpec { name: "ED_armature_edit_deselect_all_visible", signature: "bool ED_armature_edit_deselect_all_visible(Object *obedit)", category: "selection" },
    FunctionSpec { name: "ED_armature_edit_deselect_all_multi_ex", signature: "bool ED_armature_edit_deselect_all_multi_ex(Span<Base *> bases)", category: "selection" },
    FunctionSpec { name: "ED_armature_edit_deselect_all_visible_multi_ex", signature: "bool ED_armature_edit_deselect_all_visible_multi_ex(Span<Base *> bases)", category: "selection" },
    FunctionSpec { name: "ED_armature_edit_deselect_all_visible_multi", signature: "bool ED_armature_edit_deselect_all_visible_multi(bContext *C)", category: "selection" },
    FunctionSpec { name: "ED_armature_edit_select_pick_bone", signature: "bool ED_armature_edit_select_pick_bone(bContext *C, Base *basact, EditBone *ebone, eBone_Flag selmask, const SelectPick_Params &params)", category: "selection" },
    FunctionSpec { name: "ED_armature_edit_select_pick", signature: "bool ED_armature_edit_select_pick(bContext *C, const int mval[2], const SelectPick_Params &params)", category: "selection" },
    FunctionSpec { name: "ED_armature_edit_select_op_from_tagged", signature: "bool ED_armature_edit_select_op_from_tagged(bArmature *arm, int sel_op)", category: "selection" },
    FunctionSpec { name: "ED_object_vgroup_calc_from_armature", signature: "void ED_object_vgroup_calc_from_armature(ReportList *reports, Depsgraph *depsgraph, Scene *scene, Object *ob, Object *par, int mode, bool mirror)", category: "editor" },
    FunctionSpec { name: "ED_armature_undosys_type", signature: "void ED_armature_undosys_type(UndoType *ut)", category: "undo" },
    FunctionSpec { name: "ED_armature_edit_sync_selection", signature: "void ED_armature_edit_sync_selection(ListBaseT<EditBone> *edbo)", category: "selection" },
    FunctionSpec { name: "ED_armature_ebone_remove_ex", signature: "void ED_armature_ebone_remove_ex(bArmature *arm, EditBone *exBone, bool clear_connected)", category: "editor" },
    FunctionSpec { name: "ED_armature_ebone_remove", signature: "void ED_armature_ebone_remove(bArmature *arm, EditBone *exBone)", category: "editor" },
    FunctionSpec { name: "ED_armature_ebone_is_child_recursive", signature: "bool ED_armature_ebone_is_child_recursive(EditBone *ebone_parent, EditBone *ebone_child)", category: "editor" },
    FunctionSpec { name: "ED_armature_ebone_find_shared_parent", signature: "EditBone * ED_armature_ebone_find_shared_parent(EditBone *ebone_child[], unsigned int ebone_child_tot)", category: "editor" },
    FunctionSpec { name: "ED_armature_ebone_to_mat3", signature: "void ED_armature_ebone_to_mat3(EditBone *ebone, float r_mat[3][3])", category: "editor" },
    FunctionSpec { name: "ED_armature_ebone_to_mat4", signature: "void ED_armature_ebone_to_mat4(EditBone *ebone, float r_mat[4][4])", category: "editor" },
    FunctionSpec { name: "ED_armature_ebone_from_mat3", signature: "void ED_armature_ebone_from_mat3(EditBone *ebone, const float mat[3][3])", category: "editor" },
    FunctionSpec { name: "ED_armature_ebone_from_mat4", signature: "void ED_armature_ebone_from_mat4(EditBone *ebone, const float mat[4][4])", category: "editor" },
    FunctionSpec { name: "ED_armature_ebone_find_name", signature: "EditBone * ED_armature_ebone_find_name(const ListBaseT<EditBone> *edbo, const char *name)", category: "editor" },
    FunctionSpec { name: "ED_armature_ebone_get_mirrored", signature: "EditBone * ED_armature_ebone_get_mirrored(const ListBaseT<EditBone> *edbo, EditBone *ebo)", category: "editor" },
    FunctionSpec { name: "ED_armature_ebone_transform_mirror_update", signature: "void ED_armature_ebone_transform_mirror_update(bArmature *arm, EditBone *ebo, bool check_select)", category: "editor" },
    FunctionSpec { name: "ED_armature_edit_transform_mirror_update", signature: "void ED_armature_edit_transform_mirror_update(Object *obedit)", category: "editor" },
    FunctionSpec { name: "ED_armature_from_edit", signature: "void ED_armature_from_edit(Main *bmain, bArmature *arm)", category: "editor" },
    FunctionSpec { name: "ED_armature_to_edit", signature: "void ED_armature_to_edit(bArmature *arm)", category: "editor" },
    FunctionSpec { name: "ED_armature_edit_free", signature: "void ED_armature_edit_free(bArmature *arm)", category: "editor" },
    FunctionSpec { name: "ED_armature_ebone_listbase_temp_clear", signature: "void ED_armature_ebone_listbase_temp_clear(ListBaseT<EditBone> *lb)", category: "editor" },
    FunctionSpec { name: "ED_armature_ebone_listbase_free", signature: "void ED_armature_ebone_listbase_free(ListBaseT<EditBone> *lb, bool do_id_user)", category: "editor" },
    FunctionSpec { name: "ED_armature_ebone_listbase_copy", signature: "void ED_armature_ebone_listbase_copy(ListBaseT<EditBone> *lb_dst, ListBaseT<EditBone> *lb_src, bool do_id_user)", category: "editor" },
    FunctionSpec { name: "ED_armature_ebone_selectflag_get", signature: "int ED_armature_ebone_selectflag_get(const EditBone *ebone)", category: "selection" },
    FunctionSpec { name: "ED_armature_ebone_selectflag_set", signature: "void ED_armature_ebone_selectflag_set(EditBone *ebone, eBone_Flag flag)", category: "selection" },
    FunctionSpec { name: "ED_armature_ebone_select_set", signature: "void ED_armature_ebone_select_set(EditBone *ebone, bool select)", category: "selection" },
    FunctionSpec { name: "ED_armature_ebone_selectflag_enable", signature: "void ED_armature_ebone_selectflag_enable(EditBone *ebone, eBone_Flag flag)", category: "selection" },
    FunctionSpec { name: "ED_armature_ebone_selectflag_disable", signature: "void ED_armature_ebone_selectflag_disable(EditBone *ebone, eBone_Flag flag)", category: "selection" },
    FunctionSpec { name: "ED_pose_object_from_context", signature: "Object * ED_pose_object_from_context(bContext *C)", category: "editor" },
    FunctionSpec { name: "ED_object_posemode_exit_ex", signature: "bool ED_object_posemode_exit_ex(Main *bmain, Object *ob)", category: "editor" },
    FunctionSpec { name: "ED_object_posemode_exit", signature: "bool ED_object_posemode_exit(bContext *C, Object *ob)", category: "editor" },
    FunctionSpec { name: "ED_object_posemode_enter_ex", signature: "bool ED_object_posemode_enter_ex(Main *bmain, Object *ob)", category: "editor" },
    FunctionSpec { name: "ED_object_posemode_enter", signature: "bool ED_object_posemode_enter(bContext *C, Object *ob)", category: "editor" },
    FunctionSpec { name: "ED_pose_recalculate_paths", signature: "void ED_pose_recalculate_paths(bContext *C, Scene *scene, Object *ob)", category: "editor" },
    FunctionSpec { name: "ED_armature_pose_select_pick_bone", signature: "bool ED_armature_pose_select_pick_bone(const Main &bmain, const Scene *scene, ViewLayer *view_layer, View3D *v3d, Object *ob, bPoseChannel *pchan, const SelectPick_Params &params)", category: "selection" },
    FunctionSpec { name: "ED_armature_pose_select_pick_with_buffer", signature: "bool ED_armature_pose_select_pick_with_buffer(const Main &bmain, const Scene *scene, ViewLayer *view_layer, View3D *v3d, Base *base, const GPUSelectResult *hit_results, int hits, const SelectPick_Params &params, bool do_nearest)", category: "selection" },
    FunctionSpec { name: "ED_armature_pose_select_in_wpaint_mode", signature: "void ED_armature_pose_select_in_wpaint_mode(const Main &bmain, const Scene *scene, ViewLayer *view_layer, Base *base_select)", category: "selection" },
    FunctionSpec { name: "ED_pose_deselect_all_multi_ex", signature: "bool ED_pose_deselect_all_multi_ex(Span<Base *> bases, int select_mode, bool ignore_visibility)", category: "selection" },
    FunctionSpec { name: "ED_pose_deselect_all_multi", signature: "bool ED_pose_deselect_all_multi(bContext *C, int select_mode, bool ignore_visibility)", category: "selection" },
    FunctionSpec { name: "ED_pose_deselect_all", signature: "bool ED_pose_deselect_all(Object *ob, int select_mode, bool ignore_visibility)", category: "selection" },
    FunctionSpec { name: "ED_pose_bone_select_tag_update", signature: "void ED_pose_bone_select_tag_update(Object *ob)", category: "selection" },
    FunctionSpec { name: "ED_pose_bone_select", signature: "void ED_pose_bone_select(Object *ob, bPoseChannel *pchan, bool select, bool change_active)", category: "selection" },
    FunctionSpec { name: "ED_mesh_deform_bind_callback", signature: "void ED_mesh_deform_bind_callback(Object *object, MeshDeformModifierData *mmd, Mesh *cagemesh, float *vertexcos, int verts_num, float cagemat[4][4])", category: "editor" },
    FunctionSpec { name: "ED_armature_pick_ebone", signature: "EditBone * ED_armature_pick_ebone(bContext *C, const int xy[2], bool findunsel, Base **r_base)", category: "editor" },
    FunctionSpec { name: "ED_armature_pick_pchan", signature: "bPoseChannel * ED_armature_pick_pchan(bContext *C, const int xy[2], bool findunsel, Base **r_base)", category: "editor" },
    FunctionSpec { name: "ED_armature_pick_bone", signature: "Bone * ED_armature_pick_bone(bContext *C, const int xy[2], bool findunsel, Base **r_base)", category: "editor" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Debug)]
pub struct EditBone { pub name: String, pub parent: Option<String>, pub head: [f32; 3],
    pub tail: [f32; 3], pub roll: f32, pub selected: bool, pub head_selected: bool,
    pub tail_selected: bool, pub connected: bool, pub hidden: bool }
impl EditBone {
    pub fn length(&self) -> f32 {
        let d = [self.tail[0]-self.head[0], self.tail[1]-self.head[1], self.tail[2]-self.head[2]];
        (d[0]*d[0] + d[1]*d[1] + d[2]*d[2]).sqrt()
    }
    pub fn select_flag(&self) -> i32 {
        (if self.head_selected { BONESEL_ROOT as i32 } else { 0 })
            | (if self.tail_selected { BONESEL_TIP as i32 } else { 0 })
            | (if self.selected { BONESEL_BONE as i32 } else { 0 })
    }
    pub fn set_select_flag(&mut self, flag: i32) {
        self.head_selected = flag & BONESEL_ROOT as i32 != 0;
        self.tail_selected = flag & BONESEL_TIP as i32 != 0;
        self.selected = flag & BONESEL_BONE as i32 != 0;
    }
    pub fn mirrored_name(&self) -> Option<String> { flip_bone_name(&self.name) }
}
/// Flip .L/.R (and _L/_R, left/right) suffixes for mirrored bones.
pub fn flip_bone_name(name: &str) -> Option<String> {
    for (a, b) in [(".L", ".R"), (".R", ".L"), ("_L", "_R"), ("_R", "_L"),
                   (".l", ".r"), (".r", ".l"), ("Left", "Right"), ("Right", "Left")] {
        if let Some(stem) = name.strip_suffix(a) { return Some(format!("{stem}{b}")); }
    }
    None
}
pub fn unique_bone_name(existing: &[String], wanted: &str) -> String {
    if !existing.iter().any(|n| n == wanted) { return wanted.to_string(); }
    for i in 1..1000 {
        let candidate = format!("{wanted}.{i:03}");
        if !existing.iter().any(|n| n == &candidate) { return candidate; }
    }
    format!("{wanted}.999")
}
#[derive(Clone, Debug, Default)]
pub struct ArmatureEdit { pub bones: Vec<EditBone> }
impl ArmatureEdit {
    pub fn deselect_all_visible(&mut self) {
        for b in &mut self.bones { if !b.hidden { b.set_select_flag(0); } }
    }
    pub fn is_child_recursive(&self, bone: &str, ancestor: &str) -> bool {
        let mut cur = self.bones.iter().find(|b| b.name == bone);
        while let Some(b) = cur {
            match &b.parent {
                Some(p) if p == ancestor => return true,
                Some(p) => cur = self.bones.iter().find(|x| &x.name == p),
                None => return false,
            }
        }
        false
    }
    pub fn shared_parent(&self, a: &str, b: &str) -> Option<String> {
        let ancestors = |start: &str| {
            let mut out = Vec::new();
            let mut cur = self.bones.iter().find(|x| x.name == start);
            while let Some(bone) = cur {
                match &bone.parent { Some(p) => { out.push(p.clone());
                    cur = self.bones.iter().find(|x| &x.name == p); } None => break }
            }
            out
        };
        ancestors(a).into_iter().find(|p| ancestors(b).contains(p))
    }
    pub fn rename(&mut self, old: &str, new: &str) -> bool {
        if self.bones.iter().any(|b| b.name == new) { return false; }
        for b in &mut self.bones {
            if b.name == old { b.name = new.to_string(); }
            if b.parent.as_deref() == Some(old) { b.parent = Some(new.to_string()); }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_armature_ebone_add").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
