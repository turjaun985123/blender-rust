//! Object editor API: add/duplicate/delete, mode switching, constraints and operators.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_object.hh";
pub const ORIGINAL_LINES: u32 = 635;
pub const STATUS: &str = "written-partial: object mode/duplicate planning over stand-ins; datablock creation and depsgraph recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eParentType {
    PAR_OBJECT,
    PAR_ARMATURE,
    PAR_ARMATURE_NAME,
    PAR_ARMATURE_ENVELOPE,
    PAR_ARMATURE_AUTO,
    PAR_BONE,
    PAR_BONE_RELATIVE,
    PAR_CURVE,
    PAR_FOLLOW,
    PAR_PATH_CONST,
    PAR_LATTICE,
    PAR_VERTEX,
    PAR_VERTEX_TRI,
}
impl eParentType {
    pub const ALL: &[eParentType] = &[
        eParentType::PAR_OBJECT,
        eParentType::PAR_ARMATURE,
        eParentType::PAR_ARMATURE_NAME,
        eParentType::PAR_ARMATURE_ENVELOPE,
        eParentType::PAR_ARMATURE_AUTO,
        eParentType::PAR_BONE,
        eParentType::PAR_BONE_RELATIVE,
        eParentType::PAR_CURVE,
        eParentType::PAR_FOLLOW,
        eParentType::PAR_PATH_CONST,
        eParentType::PAR_LATTICE,
        eParentType::PAR_VERTEX,
        eParentType::PAR_VERTEX_TRI,
    ];
    pub fn name(self) -> &'static str { match self {
        eParentType::PAR_OBJECT => "PAR_OBJECT",
        eParentType::PAR_ARMATURE => "PAR_ARMATURE",
        eParentType::PAR_ARMATURE_NAME => "PAR_ARMATURE_NAME",
        eParentType::PAR_ARMATURE_ENVELOPE => "PAR_ARMATURE_ENVELOPE",
        eParentType::PAR_ARMATURE_AUTO => "PAR_ARMATURE_AUTO",
        eParentType::PAR_BONE => "PAR_BONE",
        eParentType::PAR_BONE_RELATIVE => "PAR_BONE_RELATIVE",
        eParentType::PAR_CURVE => "PAR_CURVE",
        eParentType::PAR_FOLLOW => "PAR_FOLLOW",
        eParentType::PAR_PATH_CONST => "PAR_PATH_CONST",
        eParentType::PAR_LATTICE => "PAR_LATTICE",
        eParentType::PAR_VERTEX => "PAR_VERTEX",
        eParentType::PAR_VERTEX_TRI => "PAR_VERTEX_TRI",
    } }
    pub fn from_name(name: &str) -> Option<eParentType> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eObjectSelect_Mode {
    BA_DESELECT = 0,
    BA_SELECT = 1,
    BA_INVERT = 2,
}
impl eObjectSelect_Mode {
    pub const ALL: &[eObjectSelect_Mode] = &[
        eObjectSelect_Mode::BA_DESELECT,
        eObjectSelect_Mode::BA_SELECT,
        eObjectSelect_Mode::BA_INVERT,
    ];
    pub fn name(self) -> &'static str { match self {
        eObjectSelect_Mode::BA_DESELECT => "BA_DESELECT",
        eObjectSelect_Mode::BA_SELECT => "BA_SELECT",
        eObjectSelect_Mode::BA_INVERT => "BA_INVERT",
    } }
    pub fn from_name(name: &str) -> Option<eObjectSelect_Mode> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eObClearParentTypes {
    CLEAR_PARENT_ALL = 0,
    CLEAR_PARENT_KEEP_TRANSFORM,
    CLEAR_PARENT_INVERSE,
}
impl eObClearParentTypes {
    pub const ALL: &[eObClearParentTypes] = &[
        eObClearParentTypes::CLEAR_PARENT_ALL,
        eObClearParentTypes::CLEAR_PARENT_KEEP_TRANSFORM,
        eObClearParentTypes::CLEAR_PARENT_INVERSE,
    ];
    pub fn name(self) -> &'static str { match self {
        eObClearParentTypes::CLEAR_PARENT_ALL => "CLEAR_PARENT_ALL",
        eObClearParentTypes::CLEAR_PARENT_KEEP_TRANSFORM => "CLEAR_PARENT_KEEP_TRANSFORM",
        eObClearParentTypes::CLEAR_PARENT_INVERSE => "CLEAR_PARENT_INVERSE",
    } }
    pub fn from_name(name: &str) -> Option<eObClearParentTypes> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

/// Preprocessor constants declared by the header (name, value text).
pub const DEFINES: &[(&str, &str)] = &[
    ("OBJECT_ADD_SIZE_MAXF", "1.0e12f"),
];
pub fn define_value(name: &str) -> Option<&'static str> {
    DEFINES.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "Base"),
    ("struct", "Depsgraph"),
    ("struct", "EnumPropertyItem"),
    ("struct", "ID"),
    ("struct", "KeyBlock"),
    ("struct", "GpencilModifierData"),
    ("struct", "Main"),
    ("struct", "ModifierData"),
    ("struct", "Object"),
    ("struct", "PointerRNA"),
    ("struct", "ReportList"),
    ("struct", "Scene"),
    ("struct", "ShaderFxData"),
    ("struct", "View3D"),
    ("struct", "ViewLayer"),
    ("struct", "bConstraint"),
    ("struct", "bContext"),
    ("struct", "bPoseChannel"),
    ("struct", "wmKeyConfig"),
    ("struct", "wmOperator"),
    ("struct", "wmOperatorType"),
    ("struct", "Layout"),
    ("struct", "XFormObjectData"),
    ("struct", "XFormObjectData_Container"),
    ("struct", "XFormObjectSkipChild_Container"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "context_object", signature: "Object * context_object(const bContext *C)", category: "editor" },
    FunctionSpec { name: "context_active_object", signature: "Object * context_active_object(const bContext *C)", category: "editor" },
    FunctionSpec { name: "collection_hide_menu_draw", signature: "void collection_hide_menu_draw(const bContext *C, ui::Layout &layout)", category: "menu" },
    FunctionSpec { name: "objects_in_mode_or_selected", signature: "Vector<Object *> objects_in_mode_or_selected(bContext *C, bool (*filter_fn)(const Object *ob, void *user_data), void *filter_user_data)", category: "selection" },
    FunctionSpec { name: "material_active_index_set", signature: "bool material_active_index_set(Object *ob, int index)", category: "editor" },
    FunctionSpec { name: "shape_key_report_if_locked", signature: "bool shape_key_report_if_locked(const Object *obedit, ReportList *reports)", category: "editor" },
    FunctionSpec { name: "shape_key_report_if_active_locked", signature: "bool shape_key_report_if_active_locked(Object *ob, ReportList *reports)", category: "editor" },
    FunctionSpec { name: "shape_key_report_if_any_locked", signature: "bool shape_key_report_if_any_locked(Object *ob, ReportList *reports)", category: "editor" },
    FunctionSpec { name: "shape_key_is_selected", signature: "bool shape_key_is_selected(const Object &object, const KeyBlock &kb, int keyblock_index)", category: "selection" },
    FunctionSpec { name: "shape_key_mirror", signature: "void shape_key_mirror(Object *ob, KeyBlock *kb, bool use_topology, int &totmirr, int &totfail)", category: "editor" },
    FunctionSpec { name: "calc_active_center_for_editmode", signature: "bool calc_active_center_for_editmode(Object *obedit, bool select_only, float r_center[3])", category: "editor" },
    FunctionSpec { name: "calc_active_center_for_posemode", signature: "bool calc_active_center_for_posemode(Object *ob, bool select_only, float r_center[3])", category: "editor" },
    FunctionSpec { name: "calc_active_center", signature: "bool calc_active_center(Object *ob, bool select_only, float r_center[3])", category: "editor" },
    FunctionSpec { name: "data_xform_container_create", signature: "XFormObjectData_Container * data_xform_container_create()", category: "editor" },
    FunctionSpec { name: "data_xform_container_destroy", signature: "void data_xform_container_destroy(XFormObjectData_Container *xds)", category: "editor" },
    FunctionSpec { name: "data_xform_container_update_all", signature: "void data_xform_container_update_all(XFormObjectData_Container *xds, Main *bmain, Depsgraph *depsgraph)", category: "editor" },
    FunctionSpec { name: "data_xform_container_item_ensure", signature: "void data_xform_container_item_ensure(XFormObjectData_Container *xds, Object *ob)", category: "editor" },
    FunctionSpec { name: "xform_skip_child_container_create", signature: "XFormObjectSkipChild_Container * xform_skip_child_container_create()", category: "editor" },
    FunctionSpec { name: "xform_skip_child_container_item_ensure_from_array", signature: "void xform_skip_child_container_item_ensure_from_array(XFormObjectSkipChild_Container *xcs, const Main &bmain, const Scene *scene, ViewLayer *view_layer, Object **objects, uint objects_len)", category: "editor" },
    FunctionSpec { name: "object_xform_skip_child_container_destroy", signature: "void object_xform_skip_child_container_destroy(XFormObjectSkipChild_Container *xcs)", category: "editor" },
    FunctionSpec { name: "object_xform_skip_child_container_update_all", signature: "void object_xform_skip_child_container_update_all(XFormObjectSkipChild_Container *xcs, Main *bmain, Depsgraph *depsgraph)", category: "editor" },
    FunctionSpec { name: "object_xform_skip_child_container_item_ensure", signature: "void object_xform_skip_child_container_item_ensure(XFormObjectSkipChild_Container *xcs, Object *ob, Object *ob_parent_recurse, int mode)", category: "editor" },
    FunctionSpec { name: "object_xform_array_m4", signature: "void object_xform_array_m4(Object **objects, uint objects_len, const float matrix[4][4])", category: "editor" },
    FunctionSpec { name: "operatortypes_object", signature: "void operatortypes_object()", category: "operator-registration" },
    FunctionSpec { name: "operatormacros_object", signature: "void operatormacros_object()", category: "operator-registration" },
    FunctionSpec { name: "keymap_object", signature: "void keymap_object(wmKeyConfig *keyconf)", category: "keymap-registration" },
    FunctionSpec { name: "parent_set", signature: "bool parent_set(ReportList *reports, const bContext *C, Scene *scene, Object *const ob, Object *const par, int partype, bool xmirror, bool keep_transform, const int vert_par[3])", category: "editor" },
    FunctionSpec { name: "parent_clear", signature: "void parent_clear(Main *bmain, Object *ob, int type)", category: "editor" },
    FunctionSpec { name: "base_select", signature: "void base_select(Base *base, eObjectSelect_Mode mode)", category: "selection" },
    FunctionSpec { name: "base_activate", signature: "void base_activate(bContext *C, Base *base)", category: "editor" },
    FunctionSpec { name: "base_activate_with_mode_exit_if_needed", signature: "void base_activate_with_mode_exit_if_needed(bContext *C, Base *base)", category: "editor" },
    FunctionSpec { name: "base_active_refresh", signature: "void base_active_refresh(Main *bmain, Scene *scene, ViewLayer *view_layer)", category: "editor" },
    FunctionSpec { name: "base_free_and_unlink", signature: "void base_free_and_unlink(Main *bmain, Scene *scene, Object *ob)", category: "editor" },
    FunctionSpec { name: "base_free_and_unlink_no_indirect_check", signature: "void base_free_and_unlink_no_indirect_check(Main *bmain, Scene *scene, Object *ob)", category: "editor" },
    FunctionSpec { name: "base_deselect_all_ex", signature: "bool base_deselect_all_ex(const Main &bmain, const Scene *scene, ViewLayer *view_layer, View3D *v3d, int action, bool *r_any_visible)", category: "selection" },
    FunctionSpec { name: "base_deselect_all", signature: "bool base_deselect_all(const Main &bmain, const Scene *scene, ViewLayer *view_layer, View3D *v3d, int action)", category: "selection" },
    FunctionSpec { name: "add_duplicate", signature: "Base * add_duplicate(Main *bmain, Scene *scene, ViewLayer *view_layer, Base *base, eDupli_ID_Flags dupflag)", category: "editor" },
    FunctionSpec { name: "parent_set", signature: "void parent_set(Object *ob, Object *parent, eObject_Partype type, const char *substr)", category: "editor" },
    FunctionSpec { name: "drop_named_material_tooltip", signature: "std::string drop_named_material_tooltip(bContext *C, StringRef name, const int mval[2])", category: "editor" },
    FunctionSpec { name: "drop_geometry_nodes_tooltip", signature: "std::string drop_geometry_nodes_tooltip(bContext *C, PointerRNA *properties, const int mval[2])", category: "editor" },
    FunctionSpec { name: "editmode_exit_ex", signature: "bool editmode_exit_ex(Main *bmain, Scene *scene, Object *obedit, int flag)", category: "editor" },
    FunctionSpec { name: "editmode_exit", signature: "bool editmode_exit(bContext *C, int flag)", category: "editor" },
    FunctionSpec { name: "editmode_free_ex", signature: "bool editmode_free_ex(Main *bmain, Object *obedit)", category: "editor" },
    FunctionSpec { name: "editmode_exit_multi_ex", signature: "bool editmode_exit_multi_ex(Main *bmain, Scene *scene, ViewLayer *view_layer, int flag)", category: "editor" },
    FunctionSpec { name: "editmode_exit_multi", signature: "bool editmode_exit_multi(bContext *C, int flag)", category: "editor" },
    FunctionSpec { name: "editmode_enter_ex", signature: "bool editmode_enter_ex(Main *bmain, Scene *scene, Object *ob, int flag)", category: "editor" },
    FunctionSpec { name: "editmode_enter", signature: "bool editmode_enter(bContext *C, int flag)", category: "editor" },
    FunctionSpec { name: "editmode_load", signature: "bool editmode_load(Main *bmain, Object *obedit)", category: "editor" },
    FunctionSpec { name: "location_from_view", signature: "void location_from_view(bContext *C, float loc[3])", category: "editor" },
    FunctionSpec { name: "rotation_from_quat", signature: "void rotation_from_quat(float rot[3], const float quat[4], char align_axis)", category: "editor" },
    FunctionSpec { name: "rotation_from_view", signature: "void rotation_from_view(bContext *C, float rot[3], char align_axis)", category: "editor" },
    FunctionSpec { name: "init_transform_on_add", signature: "void init_transform_on_add(Object *object, const float loc[3], const float rot[3])", category: "editor" },
    FunctionSpec { name: "new_primitive_matrix", signature: "float new_primitive_matrix(bContext *C, Object *obedit, const float loc[3], const float rot[3], const float scale[3], float primmat[4][4])", category: "editor" },
    FunctionSpec { name: "add_unit_props_size", signature: "void add_unit_props_size(wmOperatorType *ot, float default_value = 2.0f)", category: "editor" },
    FunctionSpec { name: "add_unit_props_radius_ex", signature: "void add_unit_props_radius_ex(wmOperatorType *ot, float default_value)", category: "editor" },
    FunctionSpec { name: "add_unit_props_radius", signature: "void add_unit_props_radius(wmOperatorType *ot)", category: "editor" },
    FunctionSpec { name: "add_generic_props", signature: "void add_generic_props(wmOperatorType *ot, bool do_editmode)", category: "editor" },
    FunctionSpec { name: "add_mesh_props", signature: "void add_mesh_props(wmOperatorType *ot)", category: "editor" },
    FunctionSpec { name: "add_generic_get_opts", signature: "void add_generic_get_opts(bContext *C, wmOperator *op, char view_align_axis, float r_loc[3], float r_rot[3], float r_scale[3], bool *r_enter_editmode, unsigned short *r_local_view_bits, bool *r_is_view_aligned)", category: "editor" },
    FunctionSpec { name: "add_type_with_obdata", signature: "Object * add_type_with_obdata(bContext *C, int type, const char *name, const float loc[3], const float rot[3], bool enter_editmode, ushort local_view_bits, ID *obdata)", category: "editor" },
    FunctionSpec { name: "object_single_user_make", signature: "void object_single_user_make(Main *bmain, Scene *scene, Object *ob)", category: "editor" },
    FunctionSpec { name: "single_obdata_user_make", signature: "void single_obdata_user_make(Main *bmain, Scene *scene, Object *ob)", category: "editor" },
    FunctionSpec { name: "motion_paths_clear", signature: "void motion_paths_clear(bContext *C, bool only_selected)", category: "editor" },
    FunctionSpec { name: "motion_paths_recalc", signature: "void motion_paths_recalc(bContext *C, Scene *scene, const Span<Object *> objects)", category: "editor" },
    FunctionSpec { name: "constraint_active_list", signature: "ListBaseT<bConstraint> * constraint_active_list(Object *ob)", category: "editor" },
    FunctionSpec { name: "pose_constraint_list", signature: "ListBaseT<bConstraint> * pose_constraint_list(const bContext *C)", category: "editor" },
    FunctionSpec { name: "constraint_list_from_constraint", signature: "ListBaseT<bConstraint> * constraint_list_from_constraint(Object *ob, bConstraint *con, bPoseChannel **r_pchan)", category: "editor" },
    FunctionSpec { name: "constraint_active_get", signature: "bConstraint * constraint_active_get(Object *ob)", category: "editor" },
    FunctionSpec { name: "object_test_constraints", signature: "void object_test_constraints(Main *bmain, Object *ob)", category: "editor" },
    FunctionSpec { name: "constraint_active_set", signature: "void constraint_active_set(Object *ob, bConstraint *con)", category: "editor" },
    FunctionSpec { name: "constraint_update", signature: "void constraint_update(Main *bmain, Object *ob)", category: "editor" },
    FunctionSpec { name: "constraint_dependency_update", signature: "void constraint_dependency_update(Main *bmain, Object *ob)", category: "editor" },
    FunctionSpec { name: "constraint_tag_update", signature: "void constraint_tag_update(Main *bmain, Object *ob, bConstraint *con)", category: "editor" },
    FunctionSpec { name: "constraint_dependency_tag_update", signature: "void constraint_dependency_tag_update(Main *bmain, Object *ob, bConstraint *con)", category: "editor" },
    FunctionSpec { name: "constraint_move_to_index", signature: "bool constraint_move_to_index(Object *ob, bConstraint *con, int index)", category: "editor" },
    FunctionSpec { name: "constraint_link", signature: "void constraint_link(Main *bmain, Object *ob_dst, ListBaseT<bConstraint> *dst, ListBaseT<bConstraint> *src)", category: "editor" },
    FunctionSpec { name: "constraint_copy_for_object", signature: "void constraint_copy_for_object(Main *bmain, Object *ob_dst, bConstraint *con)", category: "editor" },
    FunctionSpec { name: "constraint_copy_for_pose", signature: "void constraint_copy_for_pose(Main *bmain, Object *ob_dst, bPoseChannel *pchan, bConstraint *con)", category: "editor" },
    FunctionSpec { name: "constraint_remove_all", signature: "void constraint_remove_all(Main *bmain, Object *ob, ListBaseT<bConstraint> *constraints)", category: "editor" },
    FunctionSpec { name: "constraint_remove", signature: "void constraint_remove(Main *bmain, Object *ob, ListBaseT<bConstraint> *constraints, ReportList *reports, Span<int> indices)", category: "editor" },
    FunctionSpec { name: "mode_compat_test", signature: "bool mode_compat_test(const Object *ob, eObjectMode mode)", category: "editor" },
    FunctionSpec { name: "mode_compat_set", signature: "bool mode_compat_set(bContext *C, Object *ob, eObjectMode mode, ReportList *reports)", category: "editor" },
    FunctionSpec { name: "mode_set_ex", signature: "bool mode_set_ex(bContext *C, eObjectMode mode, bool use_undo, ReportList *reports)", category: "editor" },
    FunctionSpec { name: "mode_set", signature: "bool mode_set(bContext *C, eObjectMode mode)", category: "editor" },
    FunctionSpec { name: "mode_generic_exit", signature: "void mode_generic_exit(Main *bmain, Depsgraph *depsgraph, Scene *scene, Object *ob)", category: "editor" },
    FunctionSpec { name: "mode_generic_has_data", signature: "bool mode_generic_has_data(Depsgraph *depsgraph, const Object *ob)", category: "editor" },
    FunctionSpec { name: "posemode_set_for_weight_paint", signature: "void posemode_set_for_weight_paint(bContext *C, Main *bmain, Object *ob, bool is_mode_set)", category: "editor" },
    FunctionSpec { name: "object_in_mode_to_index", signature: "int object_in_mode_to_index(const Main &bmain, const Scene *scene, ViewLayer *view_layer, eObjectMode mode, const Object *ob)", category: "editor" },
    FunctionSpec { name: "object_in_mode_from_index", signature: "Object * object_in_mode_from_index(const Main &bmain, const Scene *scene, ViewLayer *view_layer, eObjectMode mode, int index)", category: "editor" },
    FunctionSpec { name: "mode_transfer_overlay_current_state", signature: "Map<std::string, float, 1> mode_transfer_overlay_current_state()", category: "editor" },
    FunctionSpec { name: "modifier_add", signature: "ModifierData * modifier_add(ReportList *reports, Main *bmain, Scene *scene, Object *ob, const char *name, int type)", category: "editor" },
    FunctionSpec { name: "modifier_remove", signature: "bool modifier_remove(ReportList *reports, Main *bmain, Scene *scene, Object *ob, ModifierData *md)", category: "editor" },
    FunctionSpec { name: "modifiers_clear", signature: "void modifiers_clear(Main *bmain, Scene *scene, Object *ob)", category: "editor" },
    FunctionSpec { name: "modifier_move_down", signature: "bool modifier_move_down(ReportList *reports, eReportType error_type, Object *ob, ModifierData *md)", category: "editor" },
    FunctionSpec { name: "modifier_move_up", signature: "bool modifier_move_up(ReportList *reports, eReportType error_type, Object *ob, ModifierData *md)", category: "editor" },
    FunctionSpec { name: "modifier_move_to_index", signature: "bool modifier_move_to_index(ReportList *reports, eReportType error_type, Object *ob, ModifierData *md, int index, bool allow_partial)", category: "editor" },
    FunctionSpec { name: "convert_psys_to_mesh", signature: "bool convert_psys_to_mesh(ReportList *reports, Main *bmain, Depsgraph *depsgraph, Scene *scene, ViewLayer *view_layer, Object *ob, ModifierData *md)", category: "editor" },
    FunctionSpec { name: "modifier_apply", signature: "bool modifier_apply(Main *bmain, ReportList *reports, Depsgraph *depsgraph, Scene *scene, Object *ob, ModifierData *md, int mode, bool keep_modifier, bool do_all_keyframes)", category: "editor" },
    FunctionSpec { name: "modifier_copy", signature: "bool modifier_copy(ReportList *reports, Main *bmain, Scene *scene, Object *ob, ModifierData *md)", category: "editor" },
    FunctionSpec { name: "modifier_link", signature: "void modifier_link(bContext *C, Object *ob_dst, Object *ob_src)", category: "editor" },
    FunctionSpec { name: "modifier_copy_to_object", signature: "ModifierData * modifier_copy_to_object(Main *bmain, const Scene *scene, const Object *ob_src, const ModifierData *md, Object *ob_dst, ReportList *reports)", category: "editor" },
    FunctionSpec { name: "iter_other", signature: "bool iter_other(Main *bmain, Object *orig_ob, bool include_orig, bool (*callback)(Object *ob, void *callback_data), void *callback_data)", category: "editor" },
    FunctionSpec { name: "multires_update_totlevels", signature: "bool multires_update_totlevels(Object *ob, void *totlevel_v)", category: "editor" },
    FunctionSpec { name: "shaderfx_add", signature: "ShaderFxData * shaderfx_add(ReportList *reports, Main *bmain, Scene *scene, Object *ob, const char *name, int type)", category: "editor" },
    FunctionSpec { name: "shaderfx_remove", signature: "bool shaderfx_remove(ReportList *reports, Main *bmain, Object *ob, ShaderFxData *fx)", category: "editor" },
    FunctionSpec { name: "shaderfx_clear", signature: "void shaderfx_clear(Main *bmain, Object *ob)", category: "editor" },
    FunctionSpec { name: "shaderfx_move_down", signature: "int shaderfx_move_down(ReportList *reports, Object *ob, ShaderFxData *fx)", category: "editor" },
    FunctionSpec { name: "shaderfx_move_up", signature: "int shaderfx_move_up(ReportList *reports, Object *ob, ShaderFxData *fx)", category: "editor" },
    FunctionSpec { name: "shaderfx_move_to_index", signature: "bool shaderfx_move_to_index(ReportList *reports, Object *ob, ShaderFxData *fx, int index)", category: "editor" },
    FunctionSpec { name: "shaderfx_link", signature: "void shaderfx_link(Object *dst, Object *src)", category: "editor" },
    FunctionSpec { name: "shaderfx_copy", signature: "void shaderfx_copy(Object *dst, ShaderFxData *fx)", category: "editor" },
    FunctionSpec { name: "select_linked_by_id", signature: "void select_linked_by_id(bContext *C, ID *id)", category: "selection" },
    FunctionSpec { name: "check_force_modifiers", signature: "void check_force_modifiers(Main *bmain, Scene *scene, Object *object)", category: "editor" },
    FunctionSpec { name: "find_first_by_data_id", signature: "Base * find_first_by_data_id(const Main &bmain, const Scene *scene, ViewLayer *view_layer, ID *id)", category: "editor" },
    FunctionSpec { name: "jump_to_object", signature: "bool jump_to_object(bContext *C, Object *ob, bool reveal_hidden)", category: "editor" },
    FunctionSpec { name: "jump_to_bone", signature: "bool jump_to_bone(bContext *C, Object *ob, const char *bone_name, bool reveal_hidden)", category: "editor" },
    FunctionSpec { name: "data_xform_create", signature: "std::unique_ptr<XFormObjectData> data_xform_create(ID *id)", category: "editor" },
    FunctionSpec { name: "data_xform_create_from_edit_mode", signature: "std::unique_ptr<XFormObjectData> data_xform_create_from_edit_mode(ID *id)", category: "editor" },
    FunctionSpec { name: "data_xform_by_mat4", signature: "void data_xform_by_mat4(XFormObjectData &xod, const float4x4 &transform)", category: "editor" },
    FunctionSpec { name: "data_xform_restore", signature: "void data_xform_restore(XFormObjectData &xod)", category: "editor" },
    FunctionSpec { name: "data_xform_tag_update", signature: "void data_xform_tag_update(XFormObjectData &xod)", category: "editor" },
    FunctionSpec { name: "ui_template_modifier_asset_menu_items", signature: "void ui_template_modifier_asset_menu_items(const bContext &C, ui::Layout &layout, StringRef catalog_path, bool skip_essentials)", category: "menu" },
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectMode { Object, Edit, Pose, Sculpt, VertexPaint, WeightPaint, TexturePaint,
    ParticleEdit }
impl ObjectMode {
    pub fn supports_type(self, object_type: &str) -> bool {
        match self {
            ObjectMode::Object => true,
            ObjectMode::Edit => matches!(object_type,
                "MESH" | "CURVE" | "SURFACE" | "META" | "ARMATURE" | "LATTICE"
                | "CURVES" | "POINTCLOUD" | "GREASEPENCIL"),
            ObjectMode::Pose => object_type == "ARMATURE",
            ObjectMode::Sculpt | ObjectMode::VertexPaint | ObjectMode::WeightPaint
                | ObjectMode::TexturePaint => object_type == "MESH",
            ObjectMode::ParticleEdit => matches!(object_type, "MESH" | "CURVES"),
        }
    }
}
#[derive(Clone, Debug)]
pub struct EditorObject { pub name: String, pub object_type: String, pub selected: bool,
    pub active: bool, pub mode: ObjectMode, pub parent: Option<String>,
    pub parent_type: eParentType, pub location: [f32; 3], pub hide_viewport: bool }
impl EditorObject {
    pub fn select(&mut self, mode: eObjectSelect_Mode) {
        self.selected = match mode { eObjectSelect_Mode::BA_SELECT => true,
            eObjectSelect_Mode::BA_DESELECT => false,
            eObjectSelect_Mode::BA_INVERT => !self.selected };
    }
    pub fn clear_parent(&mut self, kind: eObClearParentTypes, parent_world: [f32; 3]) {
        if kind == eObClearParentTypes::CLEAR_PARENT_KEEP_TRANSFORM {
            for i in 0..3 { self.location[i] += parent_world[i]; }
        }
        self.parent = None;
        self.parent_type = eParentType::PAR_OBJECT;
    }
}
#[derive(Clone, Debug, Default)]
pub struct ObjectScene { pub objects: Vec<EditorObject> }
impl ObjectScene {
    pub fn active(&self) -> Option<&EditorObject> { self.objects.iter().find(|o| o.active) }
    pub fn selected(&self) -> Vec<&EditorObject> {
        self.objects.iter().filter(|o| o.selected).collect()
    }
    pub fn duplicate_selected(&mut self, linked: bool) -> Vec<String> {
        let copies: Vec<EditorObject> = self.objects.iter().filter(|o| o.selected)
            .map(|o| { let mut c = o.clone();
                c.name = self.unique_name(&o.name); c.active = false;
                if linked { c.object_type = format!("linked:{}", o.object_type); } c })
            .collect();
        let names: Vec<String> = copies.iter().map(|c| c.name.clone()).collect();
        self.objects.extend(copies);
        names
    }
    pub fn unique_name(&self, wanted: &str) -> String {
        if !self.objects.iter().any(|o| o.name == wanted) { return wanted.to_string(); }
        for i in 1..1000 {
            let candidate = format!("{wanted}.{i:03}");
            if !self.objects.iter().any(|o| o.name == candidate) { return candidate; }
        }
        wanted.to_string()
    }
    pub fn delete_selected(&mut self) -> usize {
        let before = self.objects.len();
        self.objects.retain(|o| !o.selected);
        before - self.objects.len()
    }
    pub fn children_of(&self, parent: &str) -> Vec<&EditorObject> {
        self.objects.iter().filter(|o| o.parent.as_deref() == Some(parent)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("context_object").is_some());
        assert!(find_function("__missing__").is_none());
        assert_eq!(eParentType::ALL.len(), 13);
        for v in eParentType::ALL { assert_eq!(eParentType::from_name(v.name()), Some(*v)); }
        assert_eq!(eObjectSelect_Mode::ALL.len(), 3);
        for v in eObjectSelect_Mode::ALL { assert_eq!(eObjectSelect_Mode::from_name(v.name()), Some(*v)); }
        let _ = registration_actions();
    }
}
