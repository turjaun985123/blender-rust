// RNA definitions and accessors for Pose, PoseBone, IKParam and Itasc.
//
// Property/function metadata and enum items are tabulated below; channel
// rotation conversion, constraint list operations, editability checks,
// custom-shape handling and IK update clamping run over a local model.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_pose.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 1694;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: depsgraph/notifier delivery, IK solver state and armature rename propagation are recorded as events; motion-path, curved-bone and Pose/PoseBone API common definitions come from neighbouring files; live constraint/armature storage is host state";

/// One entry of an RNA enum item table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnumItem {
    /// Numeric value from the DNA/RNA enum (None only for separator rows).
    pub value: Option<i32>,
    /// C expression the value came from, kept for traceability.
    pub value_expr: &'static str,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// RNA property (or function parameter) definition metadata.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    /// Builder kind: bool, int, float, string, enum, pointer, collection, *_array.
    pub kind: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// DNA field name, empty when the property is purely computed.
    pub sdna: &'static str,
    /// DNA flag/bit expression for boolean properties, empty otherwise.
    pub sdna_flag: &'static str,
    pub subtype: &'static str,
    /// Array dimensions as written upstream, empty for scalars.
    pub array_dims: &'static str,
    pub range: Option<(f64, f64)>,
    pub range_raw: &'static str,
    pub soft_range: Option<(f64, f64)>,
    pub soft_range_raw: &'static str,
    pub default_raw: &'static str,
    pub step: &'static str,
    pub precision: &'static str,
    pub maxlength: &'static str,
    /// Remaining builder modifiers, e.g. "editable(false)", "never_null",
    /// "function_output", "lib_overridable_define".
    pub flags: &'static [&'static str],
    /// Positional get/set/length/lookup callback names ("" = none).
    pub funcs: &'static [&'static str],
    /// Update callback arguments as written upstream.
    pub update: &'static str,
    /// Enum item table name for enum properties.
    pub enum_items: &'static str,
    pub struct_type: &'static str,
    pub translation_context: &'static str,
    pub icon: &'static str,
}

/// RNA function definition on a struct.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FuncDef {
    pub identifier: &'static str,
    pub call: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub params: &'static [PropDef],
}

/// RNA struct definition.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: Option<&'static str>,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub icon: &'static str,
    pub refine_func: &'static str,
    pub path_func: &'static str,
    pub flags: &'static [&'static str],
    /// Shared definition helpers applied to this struct, with arguments.
    pub common: &'static [&'static str],
    pub properties: &'static [PropDef],
    pub functions: &'static [FuncDef],
}

/// Look a struct definition up by RNA name.
pub fn struct_def(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

/// Look a property definition up on a struct by identifier.
pub fn property_def(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    struct_def(struct_name)?.properties.iter().find(|p| p.identifier == identifier)
}

/// Clamp `value` into a property hard range when one is defined.
pub fn clamp_to_range(prop: &PropDef, value: f64) -> f64 {
    match prop.range {
        Some((lo, hi)) => value.clamp(lo, hi),
        None => value,
    }
}

/// Find an enum item by identifier in a table.
pub fn enum_item<'a>(items: &'a [EnumItem], identifier: &str) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}

/// Enum items from `rna_enum_color_sets_items_data`.
pub const RNA_ENUM_COLOR_SETS_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "0", identifier: "DEFAULT", icon: "", name: "Default Colors", description: "" },
    EnumItem { value: Some(1), value_expr: "1", identifier: "THEME01", icon: "ICON_COLORSET_01_VEC", name: "01 - Theme Color Set", description: "" },
    EnumItem { value: Some(2), value_expr: "2", identifier: "THEME02", icon: "ICON_COLORSET_02_VEC", name: "02 - Theme Color Set", description: "" },
    EnumItem { value: Some(3), value_expr: "3", identifier: "THEME03", icon: "ICON_COLORSET_03_VEC", name: "03 - Theme Color Set", description: "" },
    EnumItem { value: Some(4), value_expr: "4", identifier: "THEME04", icon: "ICON_COLORSET_04_VEC", name: "04 - Theme Color Set", description: "" },
    EnumItem { value: Some(5), value_expr: "5", identifier: "THEME05", icon: "ICON_COLORSET_05_VEC", name: "05 - Theme Color Set", description: "" },
    EnumItem { value: Some(6), value_expr: "6", identifier: "THEME06", icon: "ICON_COLORSET_06_VEC", name: "06 - Theme Color Set", description: "" },
    EnumItem { value: Some(7), value_expr: "7", identifier: "THEME07", icon: "ICON_COLORSET_07_VEC", name: "07 - Theme Color Set", description: "" },
    EnumItem { value: Some(8), value_expr: "8", identifier: "THEME08", icon: "ICON_COLORSET_08_VEC", name: "08 - Theme Color Set", description: "" },
    EnumItem { value: Some(9), value_expr: "9", identifier: "THEME09", icon: "ICON_COLORSET_09_VEC", name: "09 - Theme Color Set", description: "" },
    EnumItem { value: Some(10), value_expr: "10", identifier: "THEME10", icon: "ICON_COLORSET_10_VEC", name: "10 - Theme Color Set", description: "" },
    EnumItem { value: Some(11), value_expr: "11", identifier: "THEME11", icon: "ICON_COLORSET_11_VEC", name: "11 - Theme Color Set", description: "" },
    EnumItem { value: Some(12), value_expr: "12", identifier: "THEME12", icon: "ICON_COLORSET_12_VEC", name: "12 - Theme Color Set", description: "" },
    EnumItem { value: Some(13), value_expr: "13", identifier: "THEME13", icon: "ICON_COLORSET_13_VEC", name: "13 - Theme Color Set", description: "" },
    EnumItem { value: Some(14), value_expr: "14", identifier: "THEME14", icon: "ICON_COLORSET_14_VEC", name: "14 - Theme Color Set", description: "" },
    EnumItem { value: Some(15), value_expr: "15", identifier: "THEME15", icon: "ICON_COLORSET_15_VEC", name: "15 - Theme Color Set", description: "" },
    EnumItem { value: Some(16), value_expr: "16", identifier: "THEME16", icon: "ICON_COLORSET_16_VEC", name: "16 - Theme Color Set", description: "" },
    EnumItem { value: Some(17), value_expr: "17", identifier: "THEME17", icon: "ICON_COLORSET_17_VEC", name: "17 - Theme Color Set", description: "" },
    EnumItem { value: Some(18), value_expr: "18", identifier: "THEME18", icon: "ICON_COLORSET_18_VEC", name: "18 - Theme Color Set", description: "" },
    EnumItem { value: Some(19), value_expr: "19", identifier: "THEME19", icon: "ICON_COLORSET_19_VEC", name: "19 - Theme Color Set", description: "" },
    EnumItem { value: Some(20), value_expr: "20", identifier: "THEME20", icon: "ICON_COLORSET_20_VEC", name: "20 - Theme Color Set", description: "" },
    EnumItem { value: Some(-1), value_expr: "-1", identifier: "CUSTOM", icon: "", name: "Custom Color Set", description: "" },
];

/// Enum items from `prop_iksolver_items`.
pub const PROP_IKSOLVER_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "IKSOLVER_STANDARD", identifier: "LEGACY", icon: "", name: "Standard", description: "Original IK solver" },
    EnumItem { value: Some(1), value_expr: "IKSOLVER_ITASC", identifier: "ITASC", icon: "", name: "iTaSC", description: "Multi constraint, stateful IK solver" },
];

/// Enum items from `prop_solver_items`.
pub const PROP_SOLVER_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "ITASC_SOLVER_SDLS", identifier: "SDLS", icon: "", name: "SDLS", description: "Selective Damped Least Square" },
    EnumItem { value: Some(1), value_expr: "ITASC_SOLVER_DLS", identifier: "DLS", icon: "", name: "DLS", description: "Damped Least Square with Numerical Filtering" },
];

/// Enum items from `prop_itasc_mode_items`.
pub const PROP_ITASC_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "0", identifier: "ANIMATION", icon: "", name: "Animation", description: "Stateless solver computing pose starting from current action and non-IK constraints" },
    EnumItem { value: Some(8), value_expr: "ITASC_SIMULATION", identifier: "SIMULATION", icon: "", name: "Simulation", description: "State-full solver running in real-time context and ignoring actions and non-IK constraints" },
];

/// Enum items from `prop_itasc_reiteration_items`.
pub const PROP_ITASC_REITERATION_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "0", identifier: "NEVER", icon: "", name: "Never", description: "The solver does not reiterate, not even on first frame (starts from rest pose)" },
    EnumItem { value: Some(2), value_expr: "ITASC_INITIAL_REITERATION", identifier: "INITIAL", icon: "", name: "Initial", description: "The solver reiterates (converges) on the first frame but not on subsequent frame" },
    EnumItem { value: Some(6), value_expr: "ITASC_INITIAL_REITERATION | ITASC_REITERATION", identifier: "ALWAYS", icon: "", name: "Always", description: "The solver reiterates (converges) on all frames" },
];

/// Shared property definitions from `actionbone_group_common` (applied to other structs).
pub const ACTIONBONE_GROUP_COMMON: &[PropDef] = &[
    PropDef {
        identifier: "color_set",
        kind: "enum",
        label: "Color Set",
        description: "Custom color set to use",
        sdna: "customCol",
        sdna_flag: "",
        subtype: "",
        array_dims: "",
        range: None,
        range_raw: "",
        soft_range: None,
        soft_range_raw: "",
        default_raw: "",
        step: "",
        precision: "",
        maxlength: "",
        flags: &[],
        funcs: &["", "rna_ActionGroup_colorset_set"],
        update: "update_flag, update_cb",
        enum_items: "rna_enum_color_sets_items",
        struct_type: "",
        translation_context: "",
        icon: "",
    },
    PropDef {
        identifier: "is_custom_color_set",
        kind: "bool",
        label: "Custom Color Set",
        description: "Color set is user-defined instead of a fixed theme color set",
        sdna: "",
        sdna_flag: "",
        subtype: "",
        array_dims: "",
        range: None,
        range_raw: "",
        soft_range: None,
        soft_range_raw: "",
        default_raw: "",
        step: "",
        precision: "",
        maxlength: "",
        flags: &["editable(false)"],
        funcs: &["rna_ActionGroup_is_custom_colorset_get"],
        update: "",
        enum_items: "",
        struct_type: "",
        translation_context: "",
        icon: "",
    },
    PropDef {
        identifier: "colors",
        kind: "pointer",
        label: "Colors",
        description: "Copy of the colors associated with the group's color set",
        sdna: "cs",
        sdna_flag: "",
        subtype: "",
        array_dims: "",
        range: None,
        range_raw: "",
        soft_range: None,
        soft_range_raw: "",
        default_raw: "",
        step: "",
        precision: "",
        maxlength: "",
        flags: &["never_null"],
        funcs: &[],
        update: "update_flag, update_cb",
        enum_items: "",
        struct_type: "ThemeBoneColorSet",
        translation_context: "",
        icon: "",
    },
];

/// All RNA structs defined by this file, in source order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "PoseBone",
        base: None,
        label: "Pose Bone",
        description: "Channel defining pose data for a bone in a Pose",
        sdna: "bPoseChannel",
        icon: "ICON_BONE_DATA",
        refine_func: "",
        path_func: "rna_PoseBone_path",
        flags: &["idprops_func(rna_PoseBone_idprops)", "system_idprops_func(rna_PoseBone_system_idprops)"],
        common: &["rna_def_motionpath_common(srna)", "rna_def_bone_curved_common(srna, true, false)", "RNA_api_pose_channel(srna)"],
        properties: &[
            PropDef {
                identifier: "constraints",
                kind: "collection",
                label: "Constraints",
                description: "Constraints that act on this pose channel",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["overridable_library", "override_library_insertion", "override_funcs(nullptr, nullptr, rna_PoseChannel_constraints_override_apply)", "srna:PoseBoneConstraints"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "Constraint",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "name",
                kind: "string",
                label: "Name",
                description: "",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)", "name_property"],
                funcs: &["", "", "rna_PoseChannel_name_set"],
                update: "rna_PoseChannel_name_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "bone",
                kind: "pointer",
                label: "Bone",
                description: "Bone associated with this PoseBone",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["never_null", "no_ownership", "editable(false)"],
                funcs: &["rna_PoseChannel_bone_get"],
                update: "",
                enum_items: "",
                struct_type: "Bone",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "parent",
                kind: "pointer",
                label: "Parent",
                description: "Parent of this pose bone",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["no_ownership", "editable(false)"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "PoseBone",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "child",
                kind: "pointer",
                label: "Child",
                description: "Child of this pose bone",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["no_ownership", "editable(false)"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "PoseBone",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "location",
                kind: "float_array",
                label: "Location",
                description: "",
                sdna: "loc",
                sdna_flag: "",
                subtype: "PROP_TRANSLATION",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "-FLT_MAX, FLT_MAX",
                default_raw: "",
                step: "1",
                precision: "RNA_TRANSLATION_PREC_DEFAULT",
                maxlength: "",
                flags: &["overridable_library", "editable_item_func(rna_PoseChannel_location_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "scale",
                kind: "float_array",
                label: "Scale",
                description: "",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_XYZ",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["proportional", "overridable_library", "editable_item_func(rna_PoseChannel_scale_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "rotation_quaternion",
                kind: "float_array",
                label: "Quaternion Rotation",
                description: "Rotation in Quaternions",
                sdna: "quat",
                sdna_flag: "",
                subtype: "PROP_QUATERNION",
                array_dims: "4",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["overridable_library", "editable_item_func(rna_PoseChannel_rotation_4d_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "rotation_axis_angle",
                kind: "float_array",
                label: "Axis-Angle Rotation",
                description: "Angle of Rotation for Axis-Angle rotation representation",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_AXISANGLE",
                array_dims: "4",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "rna_default_axis_angle",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["overridable_library", "editable_item_func(rna_PoseChannel_rotation_4d_editable)"],
                funcs: &["rna_PoseChannel_rotation_axis_angle_get", "rna_PoseChannel_rotation_axis_angle_set"],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "rotation_euler",
                kind: "float_array",
                label: "Euler Rotation",
                description: "Rotation in Eulers",
                sdna: "eul",
                sdna_flag: "",
                subtype: "PROP_EULER",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "-FLT_MAX, FLT_MAX",
                default_raw: "",
                step: "100",
                precision: "RNA_TRANSLATION_PREC_DEFAULT",
                maxlength: "",
                flags: &["overridable_library", "editable_item_func(rna_PoseChannel_rotation_euler_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "rotation_mode",
                kind: "enum",
                label: "Rotation Mode",
                description: "The kind of rotation to apply, values from other rotation modes are not used",
                sdna: "rotmode",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["overridable_library", "editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &["", "rna_PoseChannel_rotation_mode_set"],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "rna_enum_object_rotation_mode_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "bbone_custom_handle_start",
                kind: "pointer",
                label: "B-Bone Start Handle",
                description: "Bone that serves as the start handle for the B-Bone curve",
                sdna: "bbone_prev",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["no_ownership", "override_no_comparison"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_dependency_update",
                enum_items: "",
                struct_type: "PoseBone",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "bbone_custom_handle_end",
                kind: "pointer",
                label: "B-Bone End Handle",
                description: "Bone that serves as the end handle for the B-Bone curve",
                sdna: "bbone_next",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["no_ownership", "override_no_comparison"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_dependency_update",
                enum_items: "",
                struct_type: "PoseBone",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "matrix_channel",
                kind: "float_array",
                label: "Channel Matrix",
                description: "\"4\" BLI_STR_UTF8_MULTIPLICATION_SIGN\n                   \"4 matrix of the bone's location/rotation/scale channels (including \"\n                   \"animation and drivers) and the effect of bone constraints\"",
                sdna: "chan_mat",
                sdna_flag: "",
                subtype: "PROP_MATRIX",
                array_dims: "{4, 4}",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "matrix_basis",
                kind: "float_array",
                label: "Basis Matrix",
                description: "Alternative access to location/scale/rotation relative to the parent and own rest bone",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_MATRIX",
                array_dims: "{4, 4}",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["animatable(false)"],
                funcs: &["rna_PoseChannel_matrix_basis_get", "rna_PoseChannel_matrix_basis_set"],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "matrix",
                kind: "float_array",
                label: "Pose Matrix",
                description: "\"Final 4\" BLI_STR_UTF8_MULTIPLICATION_SIGN\n                   \"4 matrix after constraints and drivers are applied, in \"\n                   \"the armature object space\"",
                sdna: "pose_mat",
                sdna_flag: "",
                subtype: "PROP_MATRIX",
                array_dims: "{4, 4}",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_PoseChannel_matrix_set"],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "head",
                kind: "float_array",
                label: "Pose Head Position",
                description: "Location of head of the channel's bone",
                sdna: "pose_head",
                sdna_flag: "",
                subtype: "PROP_TRANSLATION",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "-FLT_MAX, FLT_MAX",
                default_raw: "",
                step: "1",
                precision: "RNA_TRANSLATION_PREC_DEFAULT",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "tail",
                kind: "float_array",
                label: "Pose Tail Position",
                description: "Location of tail of the channel's bone",
                sdna: "pose_tail",
                sdna_flag: "",
                subtype: "PROP_TRANSLATION",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "-FLT_MAX, FLT_MAX",
                default_raw: "",
                step: "1",
                precision: "RNA_TRANSLATION_PREC_DEFAULT",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "length",
                kind: "float",
                label: "Length",
                description: "Length of the bone",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_DISTANCE",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_PoseChannel_length_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_in_ik_chain",
                kind: "bool",
                label: "Has IK",
                description: "Is part of an IK chain",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)", "override_no_comparison"],
                funcs: &["rna_PoseChannel_has_ik_get"],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "lock_ik_x",
                kind: "bool",
                label: "IK X Lock",
                description: "Disallow movement around the X axis",
                sdna: "ikflag",
                sdna_flag: "BONE_IK_NO_XDOF",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "ICON_UNLOCKED, true",
            },
            PropDef {
                identifier: "lock_ik_y",
                kind: "bool",
                label: "IK Y Lock",
                description: "Disallow movement around the Y axis",
                sdna: "ikflag",
                sdna_flag: "BONE_IK_NO_YDOF",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "ICON_UNLOCKED, true",
            },
            PropDef {
                identifier: "lock_ik_z",
                kind: "bool",
                label: "IK Z Lock",
                description: "Disallow movement around the Z axis",
                sdna: "ikflag",
                sdna_flag: "BONE_IK_NO_ZDOF",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "ICON_UNLOCKED, true",
            },
            PropDef {
                identifier: "use_ik_limit_x",
                kind: "bool",
                label: "IK X Limit",
                description: "Limit movement around the X axis",
                sdna: "ikflag",
                sdna_flag: "BONE_IK_XLIMIT",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_ik_limit_y",
                kind: "bool",
                label: "IK Y Limit",
                description: "Limit movement around the Y axis",
                sdna: "ikflag",
                sdna_flag: "BONE_IK_YLIMIT",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_ik_limit_z",
                kind: "bool",
                label: "IK Z Limit",
                description: "Limit movement around the Z axis",
                sdna: "ikflag",
                sdna_flag: "BONE_IK_ZLIMIT",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_ik_rotation_control",
                kind: "bool",
                label: "IK Rotation Control",
                description: "Apply channel rotation as IK constraint",
                sdna: "ikflag",
                sdna_flag: "BONE_IK_ROTCTL",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_ik_linear_control",
                kind: "bool",
                label: "IK Linear Control",
                description: "Apply channel size as IK constraint if stretching is enabled",
                sdna: "ikflag",
                sdna_flag: "BONE_IK_LINCTL",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "ik_min_x",
                kind: "float",
                label: "IK X Minimum",
                description: "Minimum angles for IK Limit",
                sdna: "limitmin[0]",
                sdna_flag: "",
                subtype: "PROP_ANGLE",
                array_dims: "",
                range: None,
                range_raw: "-M_PI, 0.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "-M_PI",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "ik_max_x",
                kind: "float",
                label: "IK X Maximum",
                description: "Maximum angles for IK Limit",
                sdna: "limitmax[0]",
                sdna_flag: "",
                subtype: "PROP_ANGLE",
                array_dims: "",
                range: None,
                range_raw: "0.0f, M_PI",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "M_PI",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "ik_min_y",
                kind: "float",
                label: "IK Y Minimum",
                description: "Minimum angles for IK Limit",
                sdna: "limitmin[1]",
                sdna_flag: "",
                subtype: "PROP_ANGLE",
                array_dims: "",
                range: None,
                range_raw: "-M_PI, 0.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "-M_PI",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "ik_max_y",
                kind: "float",
                label: "IK Y Maximum",
                description: "Maximum angles for IK Limit",
                sdna: "limitmax[1]",
                sdna_flag: "",
                subtype: "PROP_ANGLE",
                array_dims: "",
                range: None,
                range_raw: "0.0f, M_PI",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "M_PI",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "ik_min_z",
                kind: "float",
                label: "IK Z Minimum",
                description: "Minimum angles for IK Limit",
                sdna: "limitmin[2]",
                sdna_flag: "",
                subtype: "PROP_ANGLE",
                array_dims: "",
                range: None,
                range_raw: "-M_PI, 0.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "-M_PI",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "ik_max_z",
                kind: "float",
                label: "IK Z Maximum",
                description: "Maximum angles for IK Limit",
                sdna: "limitmax[2]",
                sdna_flag: "",
                subtype: "PROP_ANGLE",
                array_dims: "",
                range: None,
                range_raw: "0.0f, M_PI",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "M_PI",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "ik_stiffness_x",
                kind: "float",
                label: "IK X Stiffness",
                description: "IK stiffness around the X axis",
                sdna: "stiffness[0]",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((0.0, 0.99)),
                range_raw: "0.0f, 0.99f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "ik_stiffness_y",
                kind: "float",
                label: "IK Y Stiffness",
                description: "IK stiffness around the Y axis",
                sdna: "stiffness[1]",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((0.0, 0.99)),
                range_raw: "0.0f, 0.99f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "ik_stiffness_z",
                kind: "float",
                label: "IK Z Stiffness",
                description: "IK stiffness around the Z axis",
                sdna: "stiffness[2]",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((0.0, 0.99)),
                range_raw: "0.0f, 0.99f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "ik_stretch",
                kind: "float",
                label: "IK Stretch",
                description: "Allow scaling of the bone for IK",
                sdna: "ikstretch",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 1.0)),
                range_raw: "0.0f, 1.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_IK_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "ik_rotation_weight",
                kind: "float",
                label: "IK Rotation Weight",
                description: "Weight of rotation constraint for IK",
                sdna: "ikrotweight",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 1.0)),
                range_raw: "0.0f, 1.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "ik_linear_weight",
                kind: "float",
                label: "IK Lin Weight",
                description: "Weight of scale constraint for IK",
                sdna: "iklinweight",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 1.0)),
                range_raw: "0.0f, 1.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "custom_shape",
                kind: "pointer",
                label: "Custom Object",
                description: "Object that defines custom display shape for this bone",
                sdna: "custom",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(true)", "id_refcount", "overridable_library", "editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &["", "rna_Pose_custom_shape_set", "", "rna_Pose_custom_shape_object_poll"],
                update: "NC_OBJECT | ND_POSE, rna_Pose_dependency_update",
                enum_items: "",
                struct_type: "Object",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "custom_shape_scale_xyz",
                kind: "float_array",
                label: "Custom Shape Scale",
                description: "Adjust the size of the custom shape",
                sdna: "custom_scale_xyz",
                sdna_flag: "",
                subtype: "PROP_XYZ",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["proportional"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "custom_shape_translation",
                kind: "float_array",
                label: "Custom Shape Translation",
                description: "Adjust the location of the custom shape",
                sdna: "custom_translation",
                sdna_flag: "",
                subtype: "PROP_XYZ",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "-FLT_MAX, FLT_MAX",
                default_raw: "",
                step: "1",
                precision: "RNA_TRANSLATION_PREC_DEFAULT",
                maxlength: "",
                flags: &["proportional"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "custom_shape_rotation_euler",
                kind: "float_array",
                label: "Custom Shape Rotation",
                description: "Adjust the rotation of the custom shape",
                sdna: "custom_rotation_euler",
                sdna_flag: "",
                subtype: "PROP_EULER",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "-FLT_MAX, FLT_MAX",
                default_raw: "",
                step: "100",
                precision: "RNA_TRANSLATION_PREC_DEFAULT",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_transform_at_custom_shape",
                kind: "bool",
                label: "Affect Gizmo",
                description: "The location and orientation of the Custom Shape Transform bone will be used for transform gizmos and for other transform operators in the 3D Viewport. When disabled, the 3D Viewport will still use the actual bone transform for these, even when the custom bone shape transform is overridden.",
                sdna: "flag",
                sdna_flag: "POSE_TRANSFORM_AT_CUSTOM_TX",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_transform_around_custom_shape",
                kind: "bool",
                label: "Use As Pivot",
                description: "Transform the bone as if it was a child of the Custom Shape Transform bone. This can be useful when combining shape-key and armature deformations.",
                sdna: "flag",
                sdna_flag: "POSE_TRANSFORM_AROUND_CUSTOM_TX",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_custom_shape_bone_size",
                kind: "bool",
                label: "Scale to Bone Length",
                description: "Scale the custom object by the bone length",
                sdna: "drawflag",
                sdna_flag: "PCHAN_DRAW_NO_CUSTOM_BONE_SIZE",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["sdna_negative"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "hide",
                kind: "bool",
                label: "Hide",
                description: "Bone is not visible except for Edit Mode",
                sdna: "drawflag",
                sdna_flag: "PCHAN_DRAW_HIDDEN",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["overridable_library"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_PoseBone_visibility_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "ICON_RESTRICT_VIEW_OFF, -1",
            },
            PropDef {
                identifier: "select",
                kind: "bool",
                label: "Select",
                description: "Bone is selected in Pose Mode",
                sdna: "flag",
                sdna_flag: "POSE_SELECTED",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["overridable_library", "animatable(false)"],
                funcs: &[],
                update: "rna_Pose_select_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "ICON_RESTRICT_VIEW_OFF, -1",
            },
            PropDef {
                identifier: "custom_shape_transform",
                kind: "pointer",
                label: "Custom Shape Transform",
                description: "Bone that defines the display transform of this custom shape",
                sdna: "custom_tx",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(true)", "no_ownership", "override_no_comparison", "editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &["", "rna_PoseChannel_custom_shape_transform_set"],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "PoseBone",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "custom_shape_wire_width",
                kind: "float",
                label: "Wire Width",
                description: "Adjust the line thickness of custom shapes",
                sdna: "custom_shape_wire_width",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((1.0, 16.0)),
                range_raw: "1.0f, 16.0f",
                soft_range: Some((1.0, 10.0)),
                soft_range_raw: "1.0f, 10.0f",
                default_raw: "",
                step: "1",
                precision: "2",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "color",
                kind: "pointer",
                label: "",
                description: "",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["never_null", "editable(false)", "overridable_library"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "BoneColor",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "lock_location",
                kind: "bool_array",
                label: "Lock Location",
                description: "Lock editing of location when transforming",
                sdna: "protectflag",
                sdna_flag: "OB_LOCK_LOCX",
                subtype: "",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["sdna_bitset", "overridable_library", "editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "ICON_UNLOCKED, 1",
            },
            PropDef {
                identifier: "lock_rotation",
                kind: "bool_array",
                label: "Lock Rotation",
                description: "Lock editing of rotation when transforming",
                sdna: "protectflag",
                sdna_flag: "OB_LOCK_ROTX",
                subtype: "",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["sdna_bitset", "overridable_library", "editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "ICON_UNLOCKED, 1",
            },
            PropDef {
                identifier: "lock_rotation_w",
                kind: "bool",
                label: "Lock Rotation (4D Angle)",
                description: "Lock editing of 'angle' component of four-component rotations when transforming",
                sdna: "protectflag",
                sdna_flag: "OB_LOCK_ROTW",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["overridable_library", "editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "ICON_UNLOCKED, 1",
            },
            PropDef {
                identifier: "lock_rotations_4d",
                kind: "bool",
                label: "Lock Rotations (4D)",
                description: "Lock editing of four component rotations by components (instead of as Eulers)",
                sdna: "protectflag",
                sdna_flag: "OB_LOCK_ROT4D",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["overridable_library", "editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "lock_scale",
                kind: "bool_array",
                label: "Lock Scale",
                description: "Lock editing of scale when transforming",
                sdna: "protectflag",
                sdna_flag: "OB_LOCK_SCALEX",
                subtype: "",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["sdna_bitset", "overridable_library", "editable_func(rna_PoseChannel_proxy_editable)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "ICON_UNLOCKED, 1",
            },
        ],
        functions: &[
            FuncDef {
                identifier: "convert_rotation_mode",
                call: "rna_PoseChannel_convert_rotation_mode",
                description: "Changes the rotation mode and converts all actions used by that bone to match that new mode",
                flags: &["use_context", "use_self_id"],
                params: &[
                    PropDef {
                        identifier: "rotation_mode",
                        kind: "enum",
                        label: "Rotation Mode",
                        description: "The rotation mode to change to",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "ROT_MODE_XYZ",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["required"],
                        funcs: &[],
                        update: "",
                        enum_items: "rna_enum_object_rotation_mode_items",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "bake",
                        kind: "bool",
                        label: "Bake",
                        description: "Insert a key on every frame to ensure interpolation is preserved",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &[],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
        ],
    },
    StructDef {
        name: "PoseBoneConstraints",
        base: None,
        label: "PoseBone Constraints",
        description: "Collection of pose bone constraints",
        sdna: "bPoseChannel",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "active",
                kind: "pointer",
                label: "Active Constraint",
                description: "Active PoseChannel constraint",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(true)"],
                funcs: &["rna_PoseChannel_active_constraint_get", "rna_PoseChannel_active_constraint_set"],
                update: "",
                enum_items: "",
                struct_type: "Constraint",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
            FuncDef {
                identifier: "new",
                call: "rna_PoseChannel_constraints_new",
                description: "Add a constraint to this object",
                flags: &["use_main", "use_self_id"],
                params: &[
                    PropDef {
                        identifier: "constraint",
                        kind: "pointer",
                        label: "",
                        description: "New constraint",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["never_null", "function_return"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "Constraint",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "type",
                        kind: "enum",
                        label: "",
                        description: "Constraint type to add",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "1",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["required"],
                        funcs: &[],
                        update: "",
                        enum_items: "rna_enum_constraint_type_items",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "name",
                        kind: "string",
                        label: "",
                        description: "Name of the new constraint. If empty, the name of the constraint type is used",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &[],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
            FuncDef {
                identifier: "remove",
                call: "rna_PoseChannel_constraints_remove",
                description: "Remove a constraint from this object",
                flags: &["use_self_id", "use_main", "use_reports"],
                params: &[
                    PropDef {
                        identifier: "constraint",
                        kind: "pointer",
                        label: "",
                        description: "Removed constraint",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["never_null", "required", "rna_pointer_ref"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "Constraint",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
            FuncDef {
                identifier: "remove_constraints",
                call: "rna_PoseChannel_constraints_remove_constraints",
                description: "Remove multiple constraints from this object specified by indices. If no indices are provided, remove all constraints.",
                flags: &["use_self_id", "use_main", "use_reports"],
                params: &[
                    PropDef {
                        identifier: "indices",
                        kind: "int_array",
                        label: "Indices",
                        description: "The indices of the constraints to remove",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "1",
                        range: None,
                        range_raw: "INT_MIN, INT_MAX",
                        soft_range: None,
                        soft_range_raw: "0, INT_MAX",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["dynamic"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
            FuncDef {
                identifier: "move",
                call: "rna_PoseChannel_constraints_move",
                description: "Move a constraint to a different position",
                flags: &["use_self_id", "use_main", "use_reports"],
                params: &[
                    PropDef {
                        identifier: "from_index",
                        kind: "int",
                        label: "From Index",
                        description: "Index to move",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "INT_MIN, INT_MAX",
                        soft_range: Some((0.0, 10000.0)),
                        soft_range_raw: "0, 10000",
                        default_raw: "-1",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["required"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "to_index",
                        kind: "int",
                        label: "To Index",
                        description: "Target index",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "INT_MIN, INT_MAX",
                        soft_range: Some((0.0, 10000.0)),
                        soft_range_raw: "0, 10000",
                        default_raw: "-1",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["required"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
            FuncDef {
                identifier: "copy",
                call: "rna_PoseChannel_constraints_copy",
                description: "Add a new constraint that is a copy of the given one",
                flags: &["use_main", "use_self_id"],
                params: &[
                    PropDef {
                        identifier: "constraint",
                        kind: "pointer",
                        label: "",
                        description: "Constraint to copy - may belong to a different object",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["never_null", "required", "rna_pointer_ref"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "Constraint",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "new_constraint",
                        kind: "pointer",
                        label: "",
                        description: "New constraint",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["never_null", "function_return"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "Constraint",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
        ],
    },
    StructDef {
        name: "Itasc",
        base: Some("IKParam"),
        label: "bItasc",
        description: "Parameters for the iTaSC IK solver",
        sdna: "bItasc",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "precision",
                kind: "float",
                label: "Precision",
                description: "Precision of convergence in case of reiteration",
                sdna: "precision",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((0.0, 0.1)),
                range_raw: "0.0f, 0.1f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Itasc_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "iterations",
                kind: "int",
                label: "Iterations",
                description: "Maximum number of iterations for convergence in case of reiteration",
                sdna: "numiter",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((0.0, 1000.0)),
                range_raw: "0, 1000",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Itasc_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "step_count",
                kind: "int",
                label: "Num Steps",
                description: "Divide the frame interval into this many steps",
                sdna: "numstep",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((1.0, 50.0)),
                range_raw: "1.0f, 50.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Itasc_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "translate_root_bones",
                kind: "bool",
                label: "Translate Roots",
                description: "Translate root (i.e. parentless) bones to the armature origin",
                sdna: "flag",
                sdna_flag: "ITASC_TRANSLATE_ROOT_BONES",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Itasc_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "mode",
                kind: "enum",
                label: "Mode",
                description: "",
                sdna: "flag",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["sdna_bitflag"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Itasc_update_rebuild",
                enum_items: "prop_itasc_mode_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "reiteration_method",
                kind: "enum",
                label: "Reiteration",
                description: "Defines if the solver is allowed to reiterate (converge until precision is met) on none, first or all frames",
                sdna: "flag",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "ITASC_INITIAL_REITERATION",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["sdna_bitflag"],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Itasc_update",
                enum_items: "prop_itasc_reiteration_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_auto_step",
                kind: "bool",
                label: "Auto Step",
                description: "Automatically determine the optimal number of steps for best performance/accuracy trade off",
                sdna: "flag",
                sdna_flag: "ITASC_AUTO_STEP",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Itasc_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "step_min",
                kind: "float",
                label: "Min Step",
                description: "Lower bound for timestep in second in case of automatic substeps",
                sdna: "minstep",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 0.1)),
                range_raw: "0.0f, 0.1f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Itasc_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "step_max",
                kind: "float",
                label: "Max Step",
                description: "Higher bound for timestep in second in case of automatic substeps",
                sdna: "maxstep",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 1.0)),
                range_raw: "0.0f, 1.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Itasc_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "feedback",
                kind: "float",
                label: "Feedback",
                description: "Feedback coefficient for error correction, average response time is 1/feedback",
                sdna: "feedback",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((0.0, 100.0)),
                range_raw: "0.0f, 100.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Itasc_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "velocity_max",
                kind: "float",
                label: "Max Velocity",
                description: "Maximum joint velocity in radians/second",
                sdna: "maxvel",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((0.0, 100.0)),
                range_raw: "0.0f, 100.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Itasc_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "solver",
                kind: "enum",
                label: "Solver",
                description: "Solving method selection: automatic damping or manual damping",
                sdna: "solver",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Itasc_update_rebuild",
                enum_items: "prop_solver_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "damping_max",
                kind: "float",
                label: "Damp",
                description: "Maximum damping coefficient when singular value is nearly 0 (higher values produce results with more stability, less reactivity)",
                sdna: "dampmax",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 1.0)),
                range_raw: "0.0f, 1.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Itasc_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "damping_epsilon",
                kind: "float",
                label: "Epsilon",
                description: "Singular value under which damping is progressively applied (higher values produce results with more stability, less reactivity)",
                sdna: "dampeps",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 1.0)),
                range_raw: "0.0f, 1.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_POSE, rna_Itasc_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "IKParam",
        base: None,
        label: "IKParam",
        description: "Base type for IK solver parameters",
        sdna: "bIKParam",
        icon: "",
        refine_func: "rna_IKParam_refine",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "ik_solver",
                kind: "enum",
                label: "IK Solver",
                description: "IK solver for which these parameters are defined",
                sdna: "iksolver",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &[],
                update: "",
                enum_items: "prop_iksolver_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "Pose",
        base: None,
        label: "Pose",
        description: "A collection of pose channels, including settings for animating bones",
        sdna: "bPose",
        icon: "",
        refine_func: "",
        path_func: "rna_Pose_path",
        flags: &[],
        common: &["rna_def_animviz_common(srna)", "RNA_api_pose(srna)"],
        properties: &[
            PropDef {
                identifier: "bones",
                kind: "collection",
                label: "Pose Bones",
                description: "Individual pose bones for the armature",
                sdna: "chanbase",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["overridable_library"],
                funcs: &["", "", "", "", "", "", "rna_PoseBones_lookup_string"],
                update: "",
                enum_items: "",
                struct_type: "PoseBone",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "ik_solver",
                kind: "enum",
                label: "IK Solver",
                description: "Selection of IK solver for IK chain",
                sdna: "iksolver",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_Pose_ik_solver_set"],
                update: "NC_OBJECT | ND_POSE, rna_Pose_ik_solver_update",
                enum_items: "prop_iksolver_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "ik_param",
                kind: "pointer",
                label: "IK Param",
                description: "Parameters for IK solver",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Pose_ikparam_get", "", "rna_Pose_ikparam_typef"],
                update: "",
                enum_items: "",
                struct_type: "IKParam",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_mirror_x",
                kind: "bool",
                label: "X-Axis Mirror",
                description: "Apply changes to matching bone on opposite side of X-Axis",
                sdna: "flag",
                sdna_flag: "POSE_MIRROR_EDIT",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["lib_overridable_define", "library_editable"],
                funcs: &[],
                update: "rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_mirror_relative",
                kind: "bool",
                label: "Relative Mirror",
                description: "Apply relative transformations in X-mirror mode (not supported with Auto IK)",
                sdna: "flag",
                sdna_flag: "POSE_MIRROR_RELATIVE",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["lib_overridable_define", "library_editable"],
                funcs: &[],
                update: "rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_auto_ik",
                kind: "bool",
                label: "Auto IK",
                description: "Add temporary IK constraints while grabbing bones in Pose Mode",
                sdna: "flag",
                sdna_flag: "POSE_AUTO_IK",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["lib_overridable_define", "library_editable"],
                funcs: &[],
                update: "rna_Pose_update",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
];

// ---------------------------------------------------------------------------
// Local stand-in model for Pose / PoseBone / IKParam / Itasc.
// Depsgraph tagging, notifiers, IK solver data and armature rename
// propagation are host effects recorded as events; channel state,
// rotation-mode conversion, constraint list operations, editability
// checks and update-callback value clamping are implemented here.
// ---------------------------------------------------------------------------

/// Rotation modes (`eRotationModes`, DNA_action_types.h).
pub const ROT_MODE_AXISANGLE: i32 = -1;
pub const ROT_MODE_QUAT: i32 = 0;
pub const ROT_MODE_XYZ: i32 = 1;
pub const ROT_MODE_XZY: i32 = 2;
pub const ROT_MODE_YXZ: i32 = 3;
pub const ROT_MODE_YZX: i32 = 4;
pub const ROT_MODE_ZXY: i32 = 5;
pub const ROT_MODE_ZYX: i32 = 6;
pub const ROT_MODE_MIN: i32 = ROT_MODE_AXISANGLE;
pub const ROT_MODE_MAX: i32 = ROT_MODE_ZYX;

/// IK solvers (`ePose_IKSolverType`).
pub const IKSOLVER_STANDARD: i32 = 0;
pub const IKSOLVER_ITASC: i32 = 1;
/// iTaSC solver types.
pub const ITASC_SOLVER_SDLS: i32 = 0;
pub const ITASC_SOLVER_DLS: i32 = 1;

/// Pose flags (DNA_action_types.h).
pub const POSE_AUTO_IK: i32 = 1 << 8;
pub const POSE_MIRROR_EDIT: i32 = 1 << 9;
pub const POSE_MIRROR_RELATIVE: i32 = 1 << 10;
/// `ARM_HAS_VIZ_DEPS` (DNA_armature_types.h).
pub const ARM_HAS_VIZ_DEPS: i32 = 1 << 14;

/// Transform lock bits (`protectflag`, DNA_object_types.h).
pub const OB_LOCK_LOCX: i32 = 1 << 0;
pub const OB_LOCK_LOCY: i32 = 1 << 1;
pub const OB_LOCK_LOCZ: i32 = 1 << 2;
pub const OB_LOCK_ROTX: i32 = 1 << 3;
pub const OB_LOCK_ROTY: i32 = 1 << 4;
pub const OB_LOCK_ROTZ: i32 = 1 << 5;
pub const OB_LOCK_SCALEX: i32 = 1 << 6;
pub const OB_LOCK_SCALEY: i32 = 1 << 7;
pub const OB_LOCK_SCALEZ: i32 = 1 << 8;
pub const OB_LOCK_ROTW: i32 = 1 << 9;
pub const OB_LOCK_ROT4D: i32 = 1 << 10;

/// Constraint types referenced by the runtime code.
pub const CONSTRAINT_TYPE_KINEMATIC: i32 = 3;
pub const CONSTRAINT_TYPE_SPLINEIK: i32 = 22;
/// `CONSTRAINT_OVERRIDE_LIBRARY_LOCAL`.
pub const CONSTRAINT_OVERRIDE_LIBRARY_LOCAL: i32 = 1 << 11;
/// `PROP_EDITABLE` return value of the editable callbacks.
pub const PROP_EDITABLE: i32 = 1 << 0;
/// Object type that may not be a custom bone shape (`OB_ARMATURE`).
pub const OB_ARMATURE: i32 = 25;

// --- small rotation helpers (quaternion is w, x, y, z as in DNA) ---

fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

fn quat_normalize(q: [f32; 4]) -> [f32; 4] {
    let len = q.iter().map(|v| v * v).sum::<f32>().sqrt();
    if len > 0.0 {
        [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
    } else {
        [1.0, 0.0, 0.0, 0.0]
    }
}

fn axis_quat(axis: usize, angle: f32) -> [f32; 4] {
    let half = angle * 0.5;
    let mut q = [half.cos(), 0.0, 0.0, 0.0];
    q[1 + axis] = half.sin();
    q
}

/// Axis order for an euler rotation mode, e.g. XYZ -> [0, 1, 2] meaning
/// the rotation applies X first, then Y, then Z (intrinsic), matching
/// Blender's euler convention via quaternion composition q = qz*qy*qx
/// for XYZ.
fn euler_axes(mode: i32) -> [usize; 3] {
    match mode {
        ROT_MODE_XZY => [0, 2, 1],
        ROT_MODE_YXZ => [1, 0, 2],
        ROT_MODE_YZX => [1, 2, 0],
        ROT_MODE_ZXY => [2, 0, 1],
        ROT_MODE_ZYX => [2, 1, 0],
        _ => [0, 1, 2],
    }
}

pub fn euler_to_quat(eul: [f32; 3], mode: i32) -> [f32; 4] {
    let axes = euler_axes(mode);
    let mut q = [1.0, 0.0, 0.0, 0.0];
    // Compose so the first named axis is applied first.
    for axis in axes {
        q = quat_mul(axis_quat(axis, eul[axis]), q);
    }
    quat_normalize(q)
}

pub fn quat_to_matrix(q: [f32; 4]) -> [[f32; 3]; 3] {
    let [w, x, y, z] = quat_normalize(q);
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - w * z), 2.0 * (x * z + w * y)],
        [2.0 * (x * y + w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - w * x)],
        [2.0 * (x * z - w * y), 2.0 * (y * z + w * x), 1.0 - 2.0 * (x * x + y * y)],
    ]
}

pub fn matrix_to_quat(m: [[f32; 3]; 3]) -> [f32; 4] {
    let trace = m[0][0] + m[1][1] + m[2][2];
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [s / 4.0, (m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s]
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
        [(m[2][1] - m[1][2]) / s, s / 4.0, (m[0][1] + m[1][0]) / s, (m[0][2] + m[2][0]) / s]
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
        [(m[0][2] - m[2][0]) / s, (m[0][1] + m[1][0]) / s, s / 4.0, (m[1][2] + m[2][1]) / s]
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
        [(m[1][0] - m[0][1]) / s, (m[0][2] + m[2][0]) / s, (m[1][2] + m[2][1]) / s, s / 4.0]
    };
    quat_normalize(q)
}

/// Extract euler angles for `mode` from a rotation matrix. The middle
/// axis angle comes from the appropriate matrix element; gimbal-lock
/// cases fold the remaining rotation into the first axis.
pub fn matrix_to_euler(m: [[f32; 3]; 3], mode: i32) -> [f32; 3] {
    let [a, b, c] = euler_axes(mode);
    // Sign of the permutation (a, b, c).
    let even = (a + 1) % 3 == b;
    let sign = if even { 1.0 } else { -1.0 };
    // `m` is the row-major rotation matrix from `quat_to_matrix`, and
    // `euler_to_quat` composes q = q_c * q_b * q_a, so for XYZ
    // R = Rz*Ry*Rx and R[2][0] = -sin(y): every sign below is the
    // negation of the column-major (Blender `mat[3][3]`) form.
    let sin_b = (-sign * m[c][a]).clamp(-1.0, 1.0);
    let angle_b = sin_b.asin();
    let mut eul = [0.0; 3];
    eul[b] = angle_b;
    if angle_b.cos().abs() > 1e-6 {
        eul[a] = (sign * m[c][b]).atan2(m[c][c]);
        eul[c] = (sign * m[b][a]).atan2(m[a][a]);
    } else {
        eul[a] = (-sign * m[b][c]).atan2(m[b][b]);
        eul[c] = 0.0;
    }
    eul
}

pub fn quat_to_euler(q: [f32; 4], mode: i32) -> [f32; 3] {
    matrix_to_euler(quat_to_matrix(q), mode)
}

pub fn axis_angle_to_quat(angle: f32, axis: [f32; 3]) -> [f32; 4] {
    let len = axis.iter().map(|v| v * v).sum::<f32>().sqrt();
    if len == 0.0 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    let half = angle * 0.5;
    let s = half.sin() / len;
    quat_normalize([half.cos(), axis[0] * s, axis[1] * s, axis[2] * s])
}

pub fn quat_to_axis_angle(q: [f32; 4]) -> (f32, [f32; 3]) {
    let q = quat_normalize(q);
    let w = q[0].clamp(-1.0, 1.0);
    let angle = 2.0 * w.acos();
    let s = (1.0 - w * w).sqrt();
    if s < 1e-6 {
        (angle, [1.0, 0.0, 0.0])
    } else {
        (angle, [q[1] / s, q[2] / s, q[3] / s])
    }
}

/// One constraint on a pose channel.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Constraint {
    pub name: String,
    pub constraint_type: i32,
    pub flag: i32,
    pub active: bool,
}

/// Stand-in for a DNA `bPoseChannel`.
#[derive(Debug, Clone, PartialEq)]
pub struct PoseChannel {
    pub name: String,
    pub bone_name: String,
    pub location: [f32; 3],
    pub scale: [f32; 3],
    pub quat: [f32; 4],
    pub eul: [f32; 3],
    pub rot_axis: [f32; 3],
    pub rot_angle: f32,
    pub rotmode: i32,
    pub protectflag: i32,
    pub pose_head: [f32; 3],
    pub pose_tail: [f32; 3],
    pub constraints: Vec<Constraint>,
    /// Custom shape object (name, object type) and its user count delta
    /// bookkeeping is the host's; the name/type pair is kept here.
    pub custom_shape: Option<(String, i32)>,
    /// Name of the channel whose transform drives the custom shape.
    pub custom_shape_transform: Option<String>,
    pub has_ik: bool,
    /// Custom / system IDProperty names.
    pub idprops: Vec<String>,
    pub system_idprops: Vec<String>,
    pub events: Vec<String>,
}

impl Default for PoseChannel {
    fn default() -> Self {
        Self {
            name: String::new(),
            bone_name: String::new(),
            location: [0.0; 3],
            scale: [1.0; 3],
            quat: [1.0, 0.0, 0.0, 0.0],
            eul: [0.0; 3],
            rot_axis: [0.0, 1.0, 0.0],
            rot_angle: 0.0,
            rotmode: ROT_MODE_QUAT,
            protectflag: 0,
            pose_head: [0.0; 3],
            pose_tail: [0.0, 1.0, 0.0],
            constraints: Vec::new(),
            custom_shape: None,
            custom_shape_transform: None,
            has_ik: false,
            idprops: Vec::new(),
            system_idprops: Vec::new(),
            events: Vec::new(),
        }
    }
}

impl PoseChannel {
    /// `rna_PoseBone_path`: `pose.bones["<name>"]` with escaping.
    pub fn path(&self) -> String {
        let escaped = self.name.replace('\\', "\\\\").replace('"', "\\\"");
        format!("pose.bones[\"{escaped}\"]")
    }

    /// `rna_PoseChannel_rotation_axis_angle_get`: (angle, axis...).
    pub fn rotation_axis_angle(&self) -> [f32; 4] {
        [self.rot_angle, self.rot_axis[0], self.rot_axis[1], self.rot_axis[2]]
    }

    /// `rna_PoseChannel_rotation_axis_angle_set`.
    pub fn set_rotation_axis_angle(&mut self, value: [f32; 4]) {
        self.rot_angle = value[0];
        self.rot_axis = [value[1], value[2], value[3]];
    }

    /// Current rotation as a quaternion, from whichever representation
    /// the rotation mode selects.
    pub fn rotation_quat(&self) -> [f32; 4] {
        match self.rotmode {
            ROT_MODE_AXISANGLE => axis_angle_to_quat(self.rot_angle, self.rot_axis),
            ROT_MODE_QUAT => quat_normalize(self.quat),
            mode => euler_to_quat(self.eul, mode),
        }
    }

    fn store_rotation_quat(&mut self, q: [f32; 4]) {
        match self.rotmode {
            ROT_MODE_AXISANGLE => {
                let (angle, axis) = quat_to_axis_angle(q);
                self.rot_angle = angle;
                self.rot_axis = axis;
            }
            ROT_MODE_QUAT => self.quat = quat_normalize(q),
            mode => self.eul = quat_to_euler(q, mode),
        }
        // Keep the other representations in sync, as the DNA fields are
        // all read by different consumers.
        self.quat = quat_normalize(q);
        if self.rotmode != ROT_MODE_AXISANGLE {
            let (angle, axis) = quat_to_axis_angle(q);
            self.rot_angle = angle;
            self.rot_axis = axis;
        }
        if !(ROT_MODE_XYZ..=ROT_MODE_ZYX).contains(&self.rotmode) {
            self.eul = quat_to_euler(q, ROT_MODE_XYZ);
        }
    }

    /// `rna_PoseChannel_rotation_mode_set`: convert the rotation values
    /// to the new mode, then store the clamped mode.
    pub fn set_rotation_mode(&mut self, value: i32) {
        let q = self.rotation_quat();
        self.rotmode = value.clamp(ROT_MODE_MIN, ROT_MODE_MAX);
        self.store_rotation_quat(q);
    }

    /// `rna_PoseChannel_convert_rotation_mode`: out-of-range modes are
    /// ignored; baking is a host (animation) effect.
    pub fn convert_rotation_mode(&mut self, rotation_mode: i32, bake: bool) -> bool {
        if !(ROT_MODE_MIN..=ROT_MODE_MAX).contains(&rotation_mode) {
            return false;
        }
        self.set_rotation_mode(rotation_mode);
        if bake {
            self.events.push("convert_to_rotation_mode(bake=true)".to_string());
        }
        true
    }

    /// `rna_PoseChannel_length_get`: head-to-tail distance in pose space.
    pub fn length(&self) -> f32 {
        let d = [
            self.pose_tail[0] - self.pose_head[0],
            self.pose_tail[1] - self.pose_head[1],
            self.pose_tail[2] - self.pose_head[2],
        ];
        d.iter().map(|v| v * v).sum::<f32>().sqrt()
    }

    /// `rna_PoseChannel_name_set` + update: rename is propagated by the
    /// host (armature rename); the notifiers are recorded here. Without
    /// a Main database upstream does nothing.
    pub fn set_name(&mut self, value: &str, has_main: bool) {
        if !has_main {
            return;
        }
        let old = std::mem::replace(&mut self.name, value.to_string());
        self.events.push(format!("ED_armature_bone_rename({old} -> {value})"));
        self.events.push("WM_main_add_notifier(NC_GEOM|ND_DATA|NA_RENAME)".to_string());
        self.events.push("WM_main_add_notifier(NC_ANIMATION|ND_ANIMCHAN)".to_string());
    }

    /// `rna_PoseChannel_bone_get`: the armature bone of the same name.
    pub fn bone(&self) -> &str {
        &self.bone_name
    }

    /// `rna_PoseChannel_has_ik_get`.
    pub fn has_ik(&self) -> bool {
        self.has_ik
    }

    /// `rna_PoseChannel_active_constraint_get/set`.
    pub fn active_constraint(&self) -> Option<&Constraint> {
        self.constraints.iter().find(|c| c.active)
    }
    pub fn set_active_constraint(&mut self, name: Option<&str>) {
        for con in &mut self.constraints {
            con.active = Some(con.name.as_str()) == name;
        }
    }

    fn unique_constraint_name(&self, base: &str) -> String {
        if !self.constraints.iter().any(|c| c.name == base) {
            return base.to_string();
        }
        for i in 1.. {
            let candidate = format!("{base}.{i:03}");
            if !self.constraints.iter().any(|c| c.name == candidate) {
                return candidate;
            }
        }
        unreachable!()
    }

    /// `rna_PoseChannel_constraints_new`.
    pub fn constraints_new(&mut self, constraint_type: i32, name: &str) -> String {
        let name = self.unique_constraint_name(if name.is_empty() { "Constraint" } else { name });
        self.constraints.push(Constraint {
            name: name.clone(),
            constraint_type,
            flag: 0,
            active: false,
        });
        self.events.push("constraint_dependency_tag_update".to_string());
        self.events.push("WM_main_add_notifier(NC_OBJECT|ND_CONSTRAINT|NA_ADDED)".to_string());
        name
    }

    /// `rna_PoseChannel_constraints_remove`: unknown constraints report
    /// an error; removing IK clears solver data; the active constraint
    /// is reset either way on success.
    pub fn constraints_remove(&mut self, name: &str) -> Result<(), String> {
        let Some(index) = self.constraints.iter().position(|c| c.name == name) else {
            return Err(format!("Constraint '{name}' not found in pose bone '{}'", self.name));
        };
        let con = self.constraints.remove(index);
        let is_ik = con.constraint_type == CONSTRAINT_TYPE_KINEMATIC
            || con.constraint_type == CONSTRAINT_TYPE_SPLINEIK;
        self.events.push("constraint_update".to_string());
        self.events.push("DEG_relations_tag_update".to_string());
        self.set_active_constraint(None);
        self.events.push("WM_main_add_notifier(NC_OBJECT|ND_CONSTRAINT|NA_REMOVED)".to_string());
        if is_ik {
            self.events.push("BIK_clear_data".to_string());
        }
        Ok(())
    }

    /// `rna_PoseChannel_constraints_remove_constraints`: no indices
    /// removes all; otherwise the listed indices (invalid ones are
    /// reported by the host and skipped here).
    pub fn constraints_remove_constraints(&mut self, indices: Option<&[i32]>) {
        match indices {
            None | Some([]) => {
                self.constraints.clear();
                self.events.push("constraint_remove_all".to_string());
            }
            Some(indices) => {
                let mut sorted: Vec<usize> = indices
                    .iter()
                    .filter(|i| **i >= 0 && (**i as usize) < self.constraints.len())
                    .map(|i| *i as usize)
                    .collect();
                sorted.sort_unstable();
                sorted.dedup();
                for index in sorted.into_iter().rev() {
                    self.constraints.remove(index);
                }
                self.events.push("constraint_remove(indices)".to_string());
            }
        }
    }

    /// `rna_PoseChannel_constraints_move`.
    pub fn constraints_move(&mut self, from: i32, to: i32) -> Result<(), String> {
        if from == to {
            return Ok(());
        }
        let len = self.constraints.len() as i32;
        if from < 0 || from >= len || to < 0 || to >= len {
            return Err(format!("Could not move constraint from index '{from}' to '{to}'"));
        }
        let con = self.constraints.remove(from as usize);
        self.constraints.insert(to as usize, con);
        self.events.push("constraint_tag_update".to_string());
        self.events.push("WM_main_add_notifier(NC_OBJECT|ND_CONSTRAINT)".to_string());
        Ok(())
    }

    /// `rna_PoseChannel_constraints_copy`: the copy is marked as a
    /// library-override-local constraint.
    pub fn constraints_copy(&mut self, name: &str) -> Option<String> {
        let source = self.constraints.iter().find(|c| c.name == name)?.clone();
        let new_name = self.unique_constraint_name(&source.name);
        self.constraints.push(Constraint {
            name: new_name.clone(),
            flag: source.flag | CONSTRAINT_OVERRIDE_LIBRARY_LOCAL,
            active: false,
            ..source
        });
        self.events.push("constraint_dependency_tag_update".to_string());
        self.events.push("WM_main_add_notifier(NC_OBJECT|ND_CONSTRAINT|NA_ADDED)".to_string());
        Some(new_name)
    }

    /// `rna_PoseChannel_constraints_override_apply`: insert a copy of
    /// the source channel's constraint after the named/indexed anchor
    /// (at the head when there is no anchor), with a unique name.
    pub fn constraints_override_insert_after(
        &mut self,
        source: &PoseChannel,
        anchor_name: Option<&str>,
        anchor_index: i32,
        local_name: Option<&str>,
        local_index: i32,
    ) -> bool {
        let find = |channel: &PoseChannel, name: Option<&str>, index: i32| -> Option<usize> {
            if let Some(name) = name {
                if let Some(pos) = channel.constraints.iter().position(|c| c.name == name) {
                    return Some(pos);
                }
            }
            if index >= 0 && (index as usize) < channel.constraints.len() {
                Some(index as usize)
            } else {
                None
            }
        };
        let Some(src_index) = find(source, local_name, local_index) else {
            return false;
        };
        let mut con = source.constraints[src_index].clone();
        con.name = self.unique_constraint_name(&con.name);
        let insert_at = find(self, anchor_name, anchor_index).map(|i| i + 1).unwrap_or(0);
        self.constraints.insert(insert_at, con);
        self.events.push("RNA_property_update_main(constraints)".to_string());
        true
    }

    /// Editable callbacks: locked axes are not editable.
    pub fn location_editable(&self, index: i32) -> i32 {
        let locked = [OB_LOCK_LOCX, OB_LOCK_LOCY, OB_LOCK_LOCZ];
        if (0..3).contains(&index) && self.protectflag & locked[index as usize] != 0 {
            0
        } else {
            PROP_EDITABLE
        }
    }
    pub fn scale_editable(&self, index: i32) -> i32 {
        let locked = [OB_LOCK_SCALEX, OB_LOCK_SCALEY, OB_LOCK_SCALEZ];
        if (0..3).contains(&index) && self.protectflag & locked[index as usize] != 0 {
            0
        } else {
            PROP_EDITABLE
        }
    }
    pub fn rotation_euler_editable(&self, index: i32) -> i32 {
        let locked = [OB_LOCK_ROTX, OB_LOCK_ROTY, OB_LOCK_ROTZ];
        if (0..3).contains(&index) && self.protectflag & locked[index as usize] != 0 {
            0
        } else {
            PROP_EDITABLE
        }
    }
    pub fn rotation_4d_editable(&self, index: i32) -> i32 {
        if self.protectflag & OB_LOCK_ROT4D != 0 {
            let locked = [OB_LOCK_ROTW, OB_LOCK_ROTX, OB_LOCK_ROTY, OB_LOCK_ROTZ];
            if (0..4).contains(&index) && self.protectflag & locked[index as usize] != 0 {
                return 0;
            }
        }
        PROP_EDITABLE
    }
    /// `rna_PoseChannel_proxy_editable`: always editable (the protected
    /// layer check is disabled upstream).
    pub fn proxy_editable(&self) -> i32 {
        PROP_EDITABLE
    }

    /// `rna_PoseChannel_matrix_basis_get`: compose location, rotation
    /// and scale into a column-major 4x4 matrix.
    pub fn matrix_basis(&self) -> [f32; 16] {
        let r = quat_to_matrix(self.rotation_quat());
        let mut m = [0.0; 16];
        for col in 0..3 {
            for row in 0..3 {
                m[col * 4 + row] = r[row][col] * self.scale[col];
            }
        }
        m[12] = self.location[0];
        m[13] = self.location[1];
        m[14] = self.location[2];
        m[15] = 1.0;
        m
    }

    /// `rna_PoseChannel_matrix_basis_set` / `matrix_set` decomposition
    /// (the pose-to-bone space conversion of `matrix_set` is the
    /// host's; both end in the same apply step).
    pub fn set_matrix_basis(&mut self, m: [f32; 16]) {
        self.location = [m[12], m[13], m[14]];
        let mut r = [[0.0; 3]; 3];
        for col in 0..3 {
            let len = (m[col * 4].powi(2) + m[col * 4 + 1].powi(2) + m[col * 4 + 2].powi(2)).sqrt();
            self.scale[col] = len;
            for row in 0..3 {
                r[row][col] = if len > 0.0 { m[col * 4 + row] / len } else { 0.0 };
            }
        }
        let q = matrix_to_quat(r);
        self.store_rotation_quat(q);
    }

    /// `rna_Pose_custom_shape_set` + poll: armature objects are
    /// rejected; clearing drops the shape.
    pub fn set_custom_shape(&mut self, shape: Option<(String, i32)>) -> Result<(), String> {
        match shape {
            None => {
                self.custom_shape = None;
                Ok(())
            }
            Some((_, object_type)) if object_type == OB_ARMATURE => {
                Err("Cannot use armature object as custom bone shape".to_string())
            }
            Some(shape) => {
                self.custom_shape = Some(shape);
                Ok(())
            }
        }
    }
    pub fn custom_shape_object_poll(object_type: i32) -> bool {
        object_type != OB_ARMATURE
    }

    /// `rna_Pose_select_update`.
    pub fn select_update(&mut self, armature_flag: i32) {
        if armature_flag & ARM_HAS_VIZ_DEPS != 0 {
            self.events.push("DEG_id_tag_update(ID_RECALC_GEOMETRY)".to_string());
        }
        self.events.push("DEG_id_tag_update(armature, ID_RECALC_SYNC_TO_EVAL)".to_string());
        self.events.push("WM_main_add_notifier(NC_GEOM|ND_DATA)".to_string());
        self.events.push("WM_main_add_notifier(NC_ANIMATION|ND_ANIMCHAN)".to_string());
    }
}

/// Bone/action group color set state (`rna_def_actionbone_group_common`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ActionGroup {
    /// -1 = custom, 0 = default, 1..=20 = theme sets.
    pub custom_col: i32,
    /// Whether the stored colors were synced from the theme.
    pub colors_synced: bool,
}

/// `rna_bone_group_poll`: library overrides cannot edit bone groups.
pub fn bone_group_poll(is_override_library: bool) -> Result<(), String> {
    if is_override_library {
        Err("Cannot edit bone groups for library overrides".to_string())
    } else {
        Ok(())
    }
}

impl ActionGroup {
    /// `rna_ActionGroup_colorset_set`: only -1..=20 are accepted.
    pub fn set_color_set(&mut self, value: i32, is_override_library: bool) {
        if bone_group_poll(is_override_library).is_err() {
            return;
        }
        if (-1..21).contains(&value) {
            self.custom_col = value;
            self.colors_synced = true;
        }
    }
    /// `rna_ActionGroup_is_custom_colorset_get`.
    pub fn is_custom_color_set(&self) -> bool {
        self.custom_col < 0
    }
}

/// iTaSC IK parameters (`bItasc`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Itasc {
    pub iksolver: i32,
    pub solver: i32,
    pub precision: f32,
    pub minstep: f32,
    pub maxstep: f32,
    pub feedback: f32,
    pub maxvel: f32,
}

impl Default for Itasc {
    fn default() -> Self {
        Self {
            iksolver: IKSOLVER_ITASC,
            solver: ITASC_SOLVER_SDLS,
            precision: 0.001,
            minstep: 0.01,
            maxstep: 0.05,
            feedback: 1.0,
            maxvel: 1.0,
        }
    }
}

impl Itasc {
    /// `rna_Itasc_update`: clamp values into their valid ranges, then
    /// push them to the solver and tag the object.
    pub fn update(&mut self, events: &mut Vec<String>) {
        self.precision = self.precision.max(0.0001);
        self.minstep = self.minstep.max(0.001);
        self.maxstep = self.maxstep.max(self.minstep);
        self.feedback = self.feedback.clamp(0.01, 100.0);
        self.maxvel = self.maxvel.clamp(0.01, 100.0);
        events.push("BIK_update_param".to_string());
        events.push("DEG_id_tag_update(ID_RECALC_GEOMETRY)".to_string());
    }
}

/// Stand-in for a DNA `bPose`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pose {
    pub channels: Vec<PoseChannel>,
    pub iksolver: i32,
    pub ikparam: Option<Itasc>,
    pub flag: i32,
    pub events: Vec<String>,
}

impl Pose {
    /// `rna_Pose_path`.
    pub fn path() -> &'static str {
        "pose"
    }

    /// `rna_PoseBones_lookup_string`.
    pub fn bone_lookup(&self, key: &str) -> Option<usize> {
        self.channels.iter().position(|c| c.name == key)
    }

    /// `rna_Pose_update`.
    pub fn update(&mut self) {
        self.events.push("DEG_id_tag_update(ID_RECALC_GEOMETRY)".to_string());
        self.events.push("WM_main_add_notifier(NC_OBJECT|ND_POSE)".to_string());
    }

    /// `rna_PoseBone_visibility_update`.
    pub fn bone_visibility_update(&mut self) {
        self.events.push("DEG_id_tag_update(ID_RECALC_GEOMETRY)".to_string());
        self.events.push("WM_main_add_notifier(NC_OBJECT|ND_BONE_SELECT)".to_string());
    }

    /// `rna_Pose_dependency_update`.
    pub fn dependency_update(&mut self) {
        self.events.push("DEG_relations_tag_update".to_string());
        self.update();
    }

    /// `rna_Pose_IK_update`.
    pub fn ik_update(&mut self) {
        self.update();
        self.events.push("BIK_clear_data".to_string());
    }

    /// `rna_Pose_ik_solver_set`: changing the solver clears IK data and
    /// re-initializes the parameters for the new solver.
    pub fn set_ik_solver(&mut self, value: i32) {
        if self.iksolver != value {
            self.events.push("BIK_clear_data".to_string());
            self.ikparam = None;
            self.iksolver = value;
            self.ikparam = if value == IKSOLVER_ITASC { Some(Itasc::default()) } else { None };
            self.events.push("BKE_pose_ikparam_init".to_string());
        }
    }

    /// `rna_Pose_ik_solver_update`.
    pub fn ik_solver_update(&mut self) {
        self.events.push("BKE_pose_tag_recalc".to_string());
        self.events.push("DEG_relations_tag_update".to_string());
        self.events.push("BKE_pose_update_constraint_flags".to_string());
        self.events.push("object_test_constraints".to_string());
        self.events.push("DEG_id_tag_update(ID_RECALC_GEOMETRY|ID_RECALC_TRANSFORM)".to_string());
    }

    /// `rna_IKParam_refine` / `rna_Pose_ikparam_typef`: the refined
    /// struct name for the current solver.
    pub fn ikparam_type_name(&self) -> &'static str {
        if self.iksolver == IKSOLVER_ITASC {
            "Itasc"
        } else {
            "IKParam"
        }
    }

    /// `rna_PoseChannel_ensure_own_pchan` +
    /// `rna_PoseChannel_custom_shape_transform_set`: a channel from
    /// another object is matched by name in this pose, or dropped.
    pub fn set_custom_shape_transform(
        &mut self,
        channel_name: &str,
        source_is_same_object: bool,
        source_channel: Option<&str>,
    ) {
        let resolved = match source_channel {
            None => None,
            Some(name) if source_is_same_object => Some(name.to_string()),
            Some(name) => self
                .channels
                .iter()
                .find(|c| c.name == name)
                .map(|c| c.name.clone()),
        };
        if let Some(channel) = self.channels.iter_mut().find(|c| c.name == channel_name) {
            channel.custom_shape_transform = resolved;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definitions_and_enums() {
        let names: Vec<&str> = STRUCTS.iter().map(|s| s.name).collect();
        assert_eq!(names, ["PoseBone", "PoseBoneConstraints", "Itasc", "IKParam", "Pose"]);
        assert_eq!(enum_item(RNA_ENUM_COLOR_SETS_ITEMS_DATA, "CUSTOM").unwrap().value, Some(-1));
        assert_eq!(enum_item(RNA_ENUM_COLOR_SETS_ITEMS_DATA, "THEME20").unwrap().value, Some(20));
        assert_eq!(enum_item(PROP_IKSOLVER_ITEMS, "ITASC").unwrap().value, Some(IKSOLVER_ITASC));
        assert_eq!(enum_item(PROP_SOLVER_ITEMS, "DLS").unwrap().value, Some(ITASC_SOLVER_DLS));
        let pose = struct_def("Pose").unwrap();
        assert_eq!(pose.path_func, "rna_Pose_path");
        let mirror = property_def("Pose", "use_mirror_x").unwrap();
        assert_eq!(mirror.sdna_flag, "POSE_MIRROR_EDIT");
        assert!(mirror.flags.contains(&"lib_overridable_define"));
        assert_eq!(ACTIONBONE_GROUP_COMMON.len(), 3);
        assert_eq!(ACTIONBONE_GROUP_COMMON[0].identifier, "color_set");
    }

    #[test]
    fn rotation_mode_conversion_round_trip() {
        let mut chan = PoseChannel::default();
        chan.eul = [0.3, -0.5, 1.0];
        chan.rotmode = ROT_MODE_XYZ;
        let q = chan.rotation_quat();
        chan.set_rotation_mode(ROT_MODE_QUAT);
        for i in 0..4 {
            assert!((chan.quat[i].abs() - q[i].abs()).abs() < 1e-5);
        }
        chan.set_rotation_mode(ROT_MODE_ZYX);
        let q2 = chan.rotation_quat();
        for i in 0..4 {
            assert!((q2[i].abs() - q[i].abs()).abs() < 1e-4, "component {i}");
        }
        chan.set_rotation_mode(ROT_MODE_AXISANGLE);
        let q3 = chan.rotation_quat();
        for i in 0..4 {
            assert!((q3[i].abs() - q[i].abs()).abs() < 1e-4, "component {i}");
        }
        // Out-of-range convert is ignored; set clamps.
        assert!(!chan.convert_rotation_mode(99, false));
        chan.set_rotation_mode(99);
        assert_eq!(chan.rotmode, ROT_MODE_MAX);
    }

    #[test]
    fn channel_basics() {
        let mut chan = PoseChannel { name: "root".to_string(), ..Default::default() };
        assert_eq!(chan.path(), "pose.bones[\"root\"]");
        chan.pose_head = [0.0, 0.0, 0.0];
        chan.pose_tail = [0.0, 3.0, 4.0];
        assert_eq!(chan.length(), 5.0);
        chan.set_rotation_axis_angle([1.5, 0.0, 0.0, 1.0]);
        assert_eq!(chan.rotation_axis_angle(), [1.5, 0.0, 0.0, 1.0]);
        chan.protectflag = OB_LOCK_LOCX | OB_LOCK_ROT4D | OB_LOCK_ROTW;
        assert_eq!(chan.location_editable(0), 0);
        assert_eq!(chan.location_editable(1), PROP_EDITABLE);
        assert_eq!(chan.rotation_4d_editable(0), 0);
        assert_eq!(chan.rotation_4d_editable(1), PROP_EDITABLE);
        chan.set_name("spine", false);
        assert_eq!(chan.name, "root");
        chan.set_name("spine", true);
        assert_eq!(chan.name, "spine");
        assert!(chan.set_custom_shape(Some(("Arm".to_string(), OB_ARMATURE))).is_err());
        assert!(chan.set_custom_shape(Some(("Cube".to_string(), 1))).is_ok());
        assert!(chan.set_custom_shape(None).is_ok());
    }

    #[test]
    fn constraint_list_operations() {
        let mut chan = PoseChannel { name: "root".to_string(), ..Default::default() };
        assert_eq!(chan.constraints_new(1, "Copy"), "Copy");
        assert_eq!(chan.constraints_new(CONSTRAINT_TYPE_KINEMATIC, "IK"), "IK");
        assert_eq!(chan.constraints_copy("Copy").unwrap(), "Copy.001");
        assert!(chan.constraints_copy("Copy.001").unwrap().starts_with("Copy"));
        chan.set_active_constraint(Some("IK"));
        assert_eq!(chan.active_constraint().unwrap().name, "IK");
        assert!(chan.constraints_move(0, 1).is_ok());
        assert!(chan.constraints_move(0, 99).is_err());
        assert!(chan.constraints_remove("Missing").is_err());
        assert!(chan.constraints_remove("IK").is_ok());
        assert!(chan.events.iter().any(|e| e == "BIK_clear_data"));
        assert!(chan.active_constraint().is_none());
        chan.constraints_remove_constraints(Some(&[0]));
        assert!(!chan.constraints.is_empty());
        chan.constraints_remove_constraints(None);
        assert!(chan.constraints.is_empty());
    }

    #[test]
    fn override_insert_after_anchor() {
        let mut dst = PoseChannel { name: "root".to_string(), ..Default::default() };
        dst.constraints_new(1, "A");
        dst.constraints_new(1, "C");
        let mut src = PoseChannel { name: "root".to_string(), ..Default::default() };
        src.constraints_new(2, "B");
        assert!(dst.constraints_override_insert_after(&src, Some("A"), -1, Some("B"), -1));
        let names: Vec<&str> = dst.constraints.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["A", "B", "C"]);
        assert!(!dst.constraints_override_insert_after(&src, None, -1, Some("Nope"), -1));
    }

    #[test]
    fn matrix_basis_round_trip() {
        let mut chan = PoseChannel::default();
        chan.location = [1.0, 2.0, 3.0];
        chan.scale = [2.0, 1.0, 1.0];
        chan.eul = [0.0, 0.0, std::f32::consts::FRAC_PI_2];
        chan.rotmode = ROT_MODE_XYZ;
        let m = chan.matrix_basis();
        let mut other = PoseChannel::default();
        other.set_matrix_basis(m);
        assert_eq!(other.location, [1.0, 2.0, 3.0]);
        assert!((other.scale[0] - 2.0).abs() < 1e-5);
        let q = chan.rotation_quat();
        for i in 0..4 {
            assert!((other.quat[i].abs() - q[i].abs()).abs() < 1e-4);
        }
    }

    #[test]
    fn pose_solver_and_groups() {
        let mut pose = Pose::default();
        pose.channels.push(PoseChannel { name: "root".to_string(), ..Default::default() });
        assert_eq!(pose.bone_lookup("root"), Some(0));
        assert_eq!(pose.bone_lookup("nope"), None);
        assert_eq!(pose.ikparam_type_name(), "IKParam");
        pose.set_ik_solver(IKSOLVER_ITASC);
        assert!(pose.ikparam.is_some());
        assert_eq!(pose.ikparam_type_name(), "Itasc");
        pose.set_ik_solver(IKSOLVER_ITASC);
        assert_eq!(pose.events.iter().filter(|e| *e == "BIK_clear_data").count(), 1);
        let mut itasc = Itasc { precision: 0.0, minstep: 0.0, maxstep: 0.0, feedback: 1000.0, maxvel: 0.0, ..Default::default() };
        let mut events = Vec::new();
        itasc.update(&mut events);
        assert_eq!(itasc.precision, 0.0001);
        assert_eq!(itasc.minstep, 0.001);
        assert_eq!(itasc.maxstep, 0.001);
        assert_eq!(itasc.feedback, 100.0);
        assert_eq!(itasc.maxvel, 0.01);
        let mut group = ActionGroup::default();
        group.set_color_set(-1, false);
        assert!(group.is_custom_color_set());
        group.set_color_set(21, false);
        assert_eq!(group.custom_col, -1);
        group.set_color_set(5, true);
        assert_eq!(group.custom_col, -1);
    }
}
