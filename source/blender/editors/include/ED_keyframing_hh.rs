//! Keyframing: inserting/deleting keyframes, keying sets and autokey handling.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_keyframing.hh";
pub const ORIGINAL_LINES: u32 = 307;
pub const STATUS: &str = "written-partial: keyframe insert/delete planning over stand-ins; RNA keyframe insertion recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eCreateDriverFlags {
    CREATEDRIVER_WITH_DEFAULT_DVAR = 1 << 0,
}
impl eCreateDriverFlags {
    pub const ALL: &[eCreateDriverFlags] = &[
        eCreateDriverFlags::CREATEDRIVER_WITH_DEFAULT_DVAR,
    ];
    pub fn name(self) -> &'static str { match self {
        eCreateDriverFlags::CREATEDRIVER_WITH_DEFAULT_DVAR => "CREATEDRIVER_WITH_DEFAULT_DVAR",
    } }
    pub fn from_name(name: &str) -> Option<eCreateDriverFlags> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eCreateDriver_MappingTypes {
    CREATEDRIVER_MAPPING_1_N = 0,
    CREATEDRIVER_MAPPING_1_1 = 1,
    CREATEDRIVER_MAPPING_N_N = 2,
    CREATEDRIVER_MAPPING_NONE = 3,
    CREATEDRIVER_MAPPING_NONE_ALL = 4,
}
impl eCreateDriver_MappingTypes {
    pub const ALL: &[eCreateDriver_MappingTypes] = &[
        eCreateDriver_MappingTypes::CREATEDRIVER_MAPPING_1_N,
        eCreateDriver_MappingTypes::CREATEDRIVER_MAPPING_1_1,
        eCreateDriver_MappingTypes::CREATEDRIVER_MAPPING_N_N,
        eCreateDriver_MappingTypes::CREATEDRIVER_MAPPING_NONE,
        eCreateDriver_MappingTypes::CREATEDRIVER_MAPPING_NONE_ALL,
    ];
    pub fn name(self) -> &'static str { match self {
        eCreateDriver_MappingTypes::CREATEDRIVER_MAPPING_1_N => "CREATEDRIVER_MAPPING_1_N",
        eCreateDriver_MappingTypes::CREATEDRIVER_MAPPING_1_1 => "CREATEDRIVER_MAPPING_1_1",
        eCreateDriver_MappingTypes::CREATEDRIVER_MAPPING_N_N => "CREATEDRIVER_MAPPING_N_N",
        eCreateDriver_MappingTypes::CREATEDRIVER_MAPPING_NONE => "CREATEDRIVER_MAPPING_NONE",
        eCreateDriver_MappingTypes::CREATEDRIVER_MAPPING_NONE_ALL => "CREATEDRIVER_MAPPING_NONE_ALL",
    } }
    pub fn from_name(name: &str) -> Option<eCreateDriver_MappingTypes> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eDriverFCurveCreationMode {
    DRIVER_FCURVE_LOOKUP_ONLY = 0,
    DRIVER_FCURVE_KEYFRAMES = 1,
    DRIVER_FCURVE_EMPTY = 3,
}
impl eDriverFCurveCreationMode {
    pub const ALL: &[eDriverFCurveCreationMode] = &[
        eDriverFCurveCreationMode::DRIVER_FCURVE_LOOKUP_ONLY,
        eDriverFCurveCreationMode::DRIVER_FCURVE_KEYFRAMES,
        eDriverFCurveCreationMode::DRIVER_FCURVE_EMPTY,
    ];
    pub fn name(self) -> &'static str { match self {
        eDriverFCurveCreationMode::DRIVER_FCURVE_LOOKUP_ONLY => "DRIVER_FCURVE_LOOKUP_ONLY",
        eDriverFCurveCreationMode::DRIVER_FCURVE_KEYFRAMES => "DRIVER_FCURVE_KEYFRAMES",
        eDriverFCurveCreationMode::DRIVER_FCURVE_EMPTY => "DRIVER_FCURVE_EMPTY",
    } }
    pub fn from_name(name: &str) -> Option<eDriverFCurveCreationMode> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "ID"),
    ("struct", "Main"),
    ("struct", "Scene"),
    ("struct", "KeyingSet"),
    ("struct", "AnimationEvalContext"),
    ("struct", "FCurve"),
    ("struct", "ReportList"),
    ("struct", "bContext"),
    ("struct", "EnumPropertyItem"),
    ("struct", "PointerRNA"),
    ("struct", "PropertyRNA"),
    ("class", "ModifyKeyReturn"),
    ("class", "ModifyKeyMode"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "update_autoflags_fcurve", signature: "void update_autoflags_fcurve(FCurve *fcu, bContext *C, ReportList *reports, PointerRNA *ptr)", category: "editor" },
    FunctionSpec { name: "ED_keyframes_add", signature: "void ED_keyframes_add(FCurve *fcu, int num_keys_to_add)", category: "editor" },
    FunctionSpec { name: "ANIM_scene_get_keyingset_index", signature: "int ANIM_scene_get_keyingset_index(Scene *scene, KeyingSet *keyingset)", category: "editor" },
    FunctionSpec { name: "ANIM_keyingset_visit_for_search", signature: "void ANIM_keyingset_visit_for_search(const bContext *C, PointerRNA *ptr, PropertyRNA *prop, const char *edit_text, FunctionRef<void(StringPropertySearchVisitParams)> visit_fn)", category: "editor" },
    FunctionSpec { name: "ANIM_keyingset_visit_for_search_no_poll", signature: "void ANIM_keyingset_visit_for_search_no_poll(const bContext *C, PointerRNA *ptr, PropertyRNA *prop, const char *edit_text, FunctionRef<void(StringPropertySearchVisitParams)> visit_fn)", category: "poll" },
    FunctionSpec { name: "ANIM_keying_sets_enum_itemf", signature: "Span<EnumPropertyItem> ANIM_keying_sets_enum_itemf(bContext *C, PointerRNA *ptr, PropertyRNA *prop, Vector<EnumPropertyItem> &r_items)", category: "editor" },
    FunctionSpec { name: "ANIM_keyingset_get_from_enum_type", signature: "KeyingSet * ANIM_keyingset_get_from_enum_type(Scene *scene, int type)", category: "editor" },
    FunctionSpec { name: "ANIM_keyingset_get_from_idname", signature: "KeyingSet * ANIM_keyingset_get_from_idname(Scene *scene, const char *idname)", category: "editor" },
    FunctionSpec { name: "ANIM_keyingset_context_ok_poll", signature: "bool ANIM_keyingset_context_ok_poll(bContext *C, KeyingSet *keyingset)", category: "poll" },
    FunctionSpec { name: "verify_driver_fcurve", signature: "FCurve * verify_driver_fcurve(ID *id, const char rna_path[], int array_index, eDriverFCurveCreationMode creation_mode)", category: "editor" },
    FunctionSpec { name: "alloc_driver_fcurve", signature: "FCurve * alloc_driver_fcurve(const char rna_path[], int array_index, eDriverFCurveCreationMode creation_mode)", category: "editor" },
    FunctionSpec { name: "ANIM_add_driver_with_target", signature: "int ANIM_add_driver_with_target(ReportList *reports, ID *dst_id, const char dst_path[], int dst_index, ID *src_id, const char src_path[], int src_index, short flag, eDriver_Types driver_type, short mapping_type)", category: "editor" },
    FunctionSpec { name: "ANIM_add_driver", signature: "int ANIM_add_driver(ReportList *reports, ID *id, const char rna_path[], int array_index, short flag, eDriver_Types type)", category: "editor" },
    FunctionSpec { name: "ANIM_remove_driver", signature: "bool ANIM_remove_driver(ID *id, const char rna_path[], int array_index)", category: "editor" },
    FunctionSpec { name: "ANIM_drivers_copybuf_free", signature: "void ANIM_drivers_copybuf_free()", category: "editor" },
    FunctionSpec { name: "ANIM_driver_vars_copybuf_free", signature: "void ANIM_driver_vars_copybuf_free()", category: "editor" },
    FunctionSpec { name: "ANIM_driver_can_paste", signature: "bool ANIM_driver_can_paste()", category: "editor" },
    FunctionSpec { name: "ANIM_copy_driver", signature: "bool ANIM_copy_driver(ReportList *reports, ID *id, const char rna_path[], int array_index, short flag)", category: "editor" },
    FunctionSpec { name: "ANIM_paste_driver", signature: "bool ANIM_paste_driver(ReportList *reports, ID *id, const char rna_path[], int array_index, short flag)", category: "editor" },
    FunctionSpec { name: "ANIM_driver_vars_can_paste", signature: "bool ANIM_driver_vars_can_paste()", category: "editor" },
    FunctionSpec { name: "ANIM_driver_vars_copy", signature: "bool ANIM_driver_vars_copy(ReportList *reports, FCurve *fcu)", category: "editor" },
    FunctionSpec { name: "ANIM_driver_vars_paste", signature: "bool ANIM_driver_vars_paste(ReportList *reports, FCurve *fcu, bool replace)", category: "editor" },
    FunctionSpec { name: "ANIM_copy_as_driver", signature: "void ANIM_copy_as_driver(ID *target_id, const char *target_path, const char *var_name)", category: "editor" },
    FunctionSpec { name: "fcurve_is_changed", signature: "bool fcurve_is_changed(PointerRNA ptr, PropertyRNA *prop, FCurve *fcu, const AnimationEvalContext *anim_eval_context)", category: "editor" },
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

#[derive(Clone, Debug, PartialEq)]
pub struct KeyframeInsert { pub data_path: String, pub index: i32, pub frame: f32,
    pub value: f32, pub group: String }
#[derive(Clone, Debug, Default)]
pub struct KeyingSet { pub name: String, pub paths: Vec<(String, i32, String)> }
impl KeyingSet {
    pub fn plan_inserts(&self, frame: f32, values: &dyn Fn(&str, i32) -> Option<f32>)
        -> Vec<KeyframeInsert> {
        self.paths.iter().filter_map(|(path, index, group)| {
            values(path, *index).map(|value| KeyframeInsert {
                data_path: path.clone(), index: *index, frame, value, group: group.clone() })
        }).collect()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutokeyMode { Off, Replace, InsertAvailable }
pub fn autokey_should_insert(mode: AutokeyMode, has_fcurve: bool, value_changed: bool) -> bool {
    match mode { AutokeyMode::Off => false,
        AutokeyMode::Replace => has_fcurve && value_changed,
        AutokeyMode::InsertAvailable => value_changed }
}
pub fn driver_mapping_pairs(mode: eCreateDriver_MappingTypes, sources: usize, targets: usize)
    -> Vec<(usize, usize)> {
    match mode {
        eCreateDriver_MappingTypes::CREATEDRIVER_MAPPING_1_N =>
            (0..targets).map(|t| (0, t)).collect(),
        eCreateDriver_MappingTypes::CREATEDRIVER_MAPPING_1_1
            | eCreateDriver_MappingTypes::CREATEDRIVER_MAPPING_N_N =>
            (0..sources.min(targets)).map(|i| (i, i)).collect(),
        eCreateDriver_MappingTypes::CREATEDRIVER_MAPPING_NONE
            | eCreateDriver_MappingTypes::CREATEDRIVER_MAPPING_NONE_ALL => Vec::new(),
    }
}
pub fn delete_keyframe_plan(keys: &[(String, f32)], frame: f32) -> Vec<String> {
    keys.iter().filter(|(_, f)| *f == frame).map(|(p, _)| p.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("update_autoflags_fcurve").is_some());
        assert!(find_function("__missing__").is_none());
        assert_eq!(eCreateDriverFlags::ALL.len(), 1);
        for v in eCreateDriverFlags::ALL { assert_eq!(eCreateDriverFlags::from_name(v.name()), Some(*v)); }
        assert_eq!(eCreateDriver_MappingTypes::ALL.len(), 5);
        for v in eCreateDriver_MappingTypes::ALL { assert_eq!(eCreateDriver_MappingTypes::from_name(v.name()), Some(*v)); }
        let _ = registration_actions();
    }
}
