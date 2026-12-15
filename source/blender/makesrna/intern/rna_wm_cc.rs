// Rust port of upstream Blender file `source/blender/makesrna/intern/rna_wm.cc`.
//
// Core window-manager RNA types: Operator/Macro and their options and properties, Event and NDOF motion data, Timer, popup-menu wrappers, Stereo3dDisplay, Window, WindowManager, Report, and the KeyConfig/KeyMap/KeyMapItem hierarchy, with the full event-type enum tables.
//
// Upstream commit: 7d892b4e. Write-only conversion phase: this file is
// self-contained, neighbouring types are duplicated locally, and module
// wiring/deduplication happens in a later phase.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_wm.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 3399;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Python class callbacks (operator/macro/keyconfig-prefs poll/execute/invoke/modal/draw/cancel/description), real event/UI/layout system, depsgraph and notifier delivery, and RNA runtime registration not wired; callback slots, validation and accessor behaviour modelled over stand-ins";

// ---------------------------------------------------------------------------
// Local stand-in model of the RNA definition surface.
//
// The upstream file registers structs, properties and functions with the
// RNA builder API. Until the real RNA runtime is wired up (a later phase),
// those registrations are represented here as plain data tables plus the
// accessor behaviour that operates on local DNA stand-in structs below.
// Builder calls that do not map onto a named field are kept verbatim in
// `flags` (for example `editable(false)` or `never_null`), so no part of a
// definition is silently dropped.
// ---------------------------------------------------------------------------

/// One `add_struct` registration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructDef {
    pub name: &'static str,
    pub parent: Option<&'static str>,
    pub label: &'static str,
    pub description: &'static str,
    /// DNA struct this RNA struct is backed by, when declared.
    pub sdna: Option<&'static str>,
    /// Nested-struct declaration arguments, when declared.
    pub nested: Option<&'static str>,
    pub icon: Option<&'static str>,
    /// Remaining builder calls, in declaration order.
    pub flags: &'static [&'static str],
}

/// One property definition, or one function parameter (same builder shape).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropertyDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    /// Builder kind without the `add_` prefix: `bool`, `float`, `enum`, ...
    pub kind: &'static str,
    /// Extra builder arguments after the identifier (subtype, array length).
    pub extra_args: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// SDNA member (and optional flag) the property maps onto.
    pub sdna: Option<&'static str>,
    pub range: Option<(&'static str, &'static str)>,
    pub soft_range: Option<(&'static str, &'static str)>,
    pub step: Option<&'static str>,
    pub precision: Option<&'static str>,
    pub default_value: Option<&'static str>,
    /// Name of the enum item table, when the property is an enum.
    pub enum_items: Option<&'static str>,
    /// Getter/setter/item-function callback names, in builder order.
    pub funcs: &'static [&'static str],
    pub update: Option<&'static str>,
    pub struct_type: Option<&'static str>,
    /// Remaining builder calls, in declaration order.
    pub flags: &'static [&'static str],
}

impl PropertyDef {
    pub fn has_flag(&self, flag: &str) -> bool {
        self.flags.contains(&flag)
    }
    /// `editable(false)` in the builder chain makes a property read-only.
    pub fn is_editable(&self) -> bool {
        !self.has_flag("editable(false)")
    }
    pub fn is_required(&self) -> bool {
        self.has_flag("required")
    }
    pub fn is_function_return(&self) -> bool {
        self.has_flag("function_return") || self.has_flag("function_output")
    }
    pub fn is_animatable(&self) -> bool {
        !self.has_flag("animatable(false)")
    }
    /// Parse a declared hard range bound. Symbolic bounds such as
    /// `FLT_MAX` map to the corresponding float extreme; anything else
    /// unparseable yields `None` rather than a guessed number.
    pub fn range_bounds(&self) -> Option<(f64, f64)> {
        let (lo, hi) = self.range?;
        Some((parse_bound(lo)?, parse_bound(hi)?))
    }
    /// Clamp `value` into the declared hard range, if one is parseable.
    pub fn clamp_to_range(&self, value: f64) -> f64 {
        match self.range_bounds() {
            Some((lo, hi)) => value.clamp(lo, hi),
            None => value,
        }
    }
}

fn parse_bound(text: &str) -> Option<f64> {
    let t = text.trim().trim_end_matches('f');
    match t {
        "FLT_MAX" => Some(f32::MAX as f64),
        "-FLT_MAX" => Some(f32::MIN as f64),
        "INT_MAX" | "float(INT_MAX)" => Some(i32::MAX as f64),
        "INT_MIN" | "float(INT_MIN)" => Some(i32::MIN as f64),
        _ => {
            if let Some(inner) = t
                .strip_prefix("DEG2RADF(")
                .and_then(|s| s.strip_suffix(')'))
            {
                return inner
                    .trim()
                    .trim_end_matches('f')
                    .parse::<f64>()
                    .ok()
                    .map(|deg| deg.to_radians());
            }
            t.parse::<f64>().ok()
        }
    }
}

/// One `add_function` registration with its parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    /// Name of the C callback the function dispatches to.
    pub callback: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub parameters: &'static [PropertyDef],
}

impl FunctionDef {
    pub fn has_flag(&self, flag: &str) -> bool {
        self.flags.contains(&flag)
    }
    pub fn parameter(&self, identifier: &str) -> Option<&'static PropertyDef> {
        self.parameters.iter().find(|p| p.identifier == identifier)
    }
    /// Parameters the caller must supply (not returns, not optional).
    pub fn required_parameters(&self) -> impl Iterator<Item = &'static PropertyDef> {
        self.parameters
            .iter()
            .filter(|p| p.is_required() && !p.is_function_return())
    }
    pub fn return_parameter(&self) -> Option<&'static PropertyDef> {
        self.parameters.iter().find(|p| p.is_function_return())
    }
}

/// One enum item. `value` is resolved from the DNA/RNA headers;
/// `value_expr` keeps the original constant name for traceability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: Option<i64>,
    pub value_expr: &'static str,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

pub fn find_struct(name: &str) -> Option<&'static StructDef> {
    STRUCT_DEFS.iter().find(|s| s.name == name)
}

pub fn properties_of<'a>(struct_name: &'a str) -> impl Iterator<Item = &'static PropertyDef> + 'a {
    PROPERTY_DEFS
        .iter()
        .filter(move |p| p.struct_name == struct_name)
}

pub fn find_property(struct_name: &str, identifier: &str) -> Option<&'static PropertyDef> {
    PROPERTY_DEFS
        .iter()
        .find(|p| p.struct_name == struct_name && p.identifier == identifier)
}

pub fn find_function(struct_name: &str, identifier: &str) -> Option<&'static FunctionDef> {
    FUNCTION_DEFS
        .iter()
        .find(|f| f.struct_name == struct_name && f.identifier == identifier)
}

pub fn enum_item_by_identifier<'a>(items: &'a [EnumItem], identifier: &str) -> Option<&'a EnumItem> {
    items.iter().find(|item| item.identifier == identifier)
}

pub fn enum_item_by_value<'a>(items: &'a [EnumItem], value: i64) -> Option<&'a EnumItem> {
    items.iter().find(|item| item.value == Some(value))
}

/// Truncate to at most `max_bytes` including the NUL terminator, without
/// splitting a UTF-8 sequence. Mirrors the fixed-buffer string copies the
/// runtime callbacks use for `bl_idname`-style fields.
pub fn truncate_utf8(value: &str, max_bytes: usize) -> String {
    if max_bytes == 0 {
        return String::new();
    }
    let limit = max_bytes - 1;
    if value.len() <= limit {
        return value.to_string();
    }
    let mut end = limit;
    while end > 0 && !value.is_char_boundary(end) {
        end -= 1;
    }
    value[..end].to_string()
}

/// Set or clear `flag` in a bitfield according to `test`.
pub fn set_flag_from_test(bits: &mut i32, test: bool, flag: i32) {
    if test {
        *bits |= flag;
    } else {
        *bits &= !flag;
    }
}


// ---------------------------------------------------------------------------
// Registered definitions (struct/property/function tables and enum items).
// ---------------------------------------------------------------------------

pub static STRUCT_DEFS: &[StructDef] = &[
    StructDef { name: "OperatorOptions", parent: None, label: "Operator Options", description: "Runtime options", sdna: Some("wmOperator"), nested: None, icon: None, flags: &[] },
    StructDef { name: "Operator", parent: None, label: "Operator", description: "Storage of an operator being executed, or registered after execution", sdna: Some("wmOperator"), nested: None, icon: None, flags: &["refine_func(\"rna_Operator_refine\")", "register_funcs(\"rna_Operator_register\", \"rna_Operator_unregister\", \"rna_Operator_instance\")", "translation_context(BLT_I18NCONTEXT_OPERATOR_DEFAULT)", "public_namespace_inherit"] },
    StructDef { name: "OperatorProperties", parent: None, label: "Operator Properties", description: "Input properties of an operator", sdna: None, nested: None, icon: None, flags: &["refine_func(\"rna_OperatorProperties_refine\")", "idprops_func(\"rna_OperatorProperties_idprops\")", "system_idprops_func(\"rna_OperatorProperties_idprops\")", "property_tags(rna_enum_operator_property_tag_items)", "no_datablock_idproperties", "no_dnastruct_idproperties", "no_context_without_owner_id"] },
    StructDef { name: "Macro", parent: None, label: "Macro Operator", description: "Storage of a macro operator being executed, or registered after execution", sdna: Some("wmOperator"), nested: None, icon: None, flags: &["refine_func(\"rna_MacroOperator_refine\")", "register_funcs(\"rna_MacroOperator_register\", \"rna_Operator_unregister\", \"rna_Operator_instance\")", "translation_context(BLT_I18NCONTEXT_OPERATOR_DEFAULT)", "public_namespace_inherit"] },
    StructDef { name: "OperatorMacro", parent: None, label: "Operator Macro", description: "Storage of a sub operator in a macro after it has been added", sdna: Some("wmOperatorTypeMacro"), nested: None, icon: None, flags: &[] },
    StructDef { name: "OperatorMousePath", parent: Some("PropertyGroup"), label: "Operator Mouse Path", description: "Mouse path values for operators that record such paths", sdna: None, nested: None, icon: None, flags: &[] },
    StructDef { name: "OperatorFileListElement", parent: Some("PropertyGroup"), label: "Operator File List Element", description: "", sdna: None, nested: None, icon: None, flags: &[] },
    StructDef { name: "NDOFMotionEventData", parent: None, label: "NDOF Motion Data", description: "NDOF motion data for window manager events", sdna: None, nested: None, icon: None, flags: &[] },
    StructDef { name: "Event", parent: None, label: "Event", description: "Window Manager Event", sdna: Some("wmEvent"), nested: None, icon: None, flags: &[] },
    StructDef { name: "Timer", parent: None, label: "Timer", description: "Window event timer", sdna: Some("wmTimer"), nested: None, icon: None, flags: &[] },
    StructDef { name: "(dynamic:rna_type)", parent: None, label: "", description: "", sdna: Some("c_type"), nested: None, icon: None, flags: &[] },
    StructDef { name: "Stereo3dDisplay", parent: None, label: "Stereo 3D Display", description: "Settings for stereo 3D display", sdna: Some("Stereo3dFormat"), nested: None, icon: None, flags: &[] },
    StructDef { name: "Window", parent: None, label: "Window", description: "Open window", sdna: Some("wmWindow"), nested: None, icon: None, flags: &[] },
    StructDef { name: "Windows", parent: None, label: "Windows", description: "Collection of windows", sdna: Some("wmWindowManager"), nested: None, icon: None, flags: &[] },
    StructDef { name: "KeyConfigurations", parent: None, label: "KeyConfigs", description: "Collection of KeyConfigs", sdna: Some("wmWindowManager"), nested: None, icon: None, flags: &[] },
    StructDef { name: "Report", parent: None, label: "Report", description: "Report entry", sdna: Some("Report"), nested: None, icon: None, flags: &[] },
    StructDef { name: "WindowManager", parent: Some("ID"), label: "Window Manager", description: "Window manager data-block defining open windows and other user interface data", sdna: Some("wmWindowManager"), nested: None, icon: None, flags: &["id_refcount(false)"] },
    StructDef { name: "KeyMapItems", parent: None, label: "KeyMap Items", description: "Collection of keymap items", sdna: Some("wmKeyMap"), nested: None, icon: None, flags: &[] },
    StructDef { name: "KeyMaps", parent: None, label: "Key Maps", description: "Collection of keymaps", sdna: Some("wmKeyConfig"), nested: None, icon: None, flags: &[] },
    StructDef { name: "KeyConfigPreferences", parent: None, label: "Key-Config Preferences", description: "", sdna: Some("wmKeyConfigPref"), nested: None, icon: None, flags: &["refine_func(\"rna_wmKeyConfigPref_refine\")", "register_funcs(\"rna_wmKeyConfigPref_register\", \"rna_wmKeyConfigPref_unregister\", nullptr)", "system_idprops_func(\"rna_wmKeyConfigPref_idprops\")", "no_datablock_idproperties"] },
    StructDef { name: "KeyConfig", parent: None, label: "Key Configuration", description: "Input configuration, including keymaps", sdna: Some("wmKeyConfig"), nested: None, icon: None, flags: &[] },
    StructDef { name: "KeyMap", parent: None, label: "Key Map", description: "Input configuration, including keymaps", sdna: Some("wmKeyMap"), nested: None, icon: None, flags: &[] },
    StructDef { name: "KeyMapItem", parent: None, label: "Key Map Item", description: "Item in a Key Map", sdna: Some("wmKeyMapItem"), nested: None, icon: None, flags: &[] },
];

pub static PROPERTY_DEFS: &[PropertyDef] = &[
    PropertyDef { struct_name: "OperatorOptions", identifier: "is_grab_cursor", kind: "bool", extra_args: "", label: "Grab Cursor", description: "True when the cursor is grabbed", sdna: Some("flag, OP_IS_MODAL_GRAB_CURSOR"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "OperatorOptions", identifier: "is_invoke", kind: "bool", extra_args: "", label: "Invoke", description: "True when invoked (even if only the execute callbacks available)", sdna: Some("flag, OP_IS_INVOKE"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "OperatorOptions", identifier: "is_repeat", kind: "bool", extra_args: "", label: "Repeat", description: "True when run from the 'Adjust Last Operation' panel", sdna: Some("flag, OP_IS_REPEAT"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "OperatorOptions", identifier: "is_repeat_last", kind: "bool", extra_args: "", label: "Repeat Call", description: "True when run from the operator 'Repeat Last'", sdna: Some("flag, OP_IS_REPEAT_LAST"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "OperatorOptions", identifier: "use_cursor_region", kind: "bool", extra_args: "", label: "Focus Region", description: "Enable to use the region under the cursor for modal execution", sdna: Some("flag, OP_IS_MODAL_CURSOR_REGION"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Operator+Macro (shared)", identifier: "name", kind: "string", extra_args: "", label: "Name", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Operator_name_get", "rna_Operator_name_length"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Operator+Macro (shared)", identifier: "properties", kind: "pointer", extra_args: "", label: "Properties", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Operator_properties_get"], update: None, struct_type: Some("OperatorProperties"), flags: &["never_null"] },
    PropertyDef { struct_name: "Operator+Macro (shared)", identifier: "has_reports", kind: "bool", extra_args: "", label: "Has Reports", description: "Operator has a set of reports (warnings and errors) from last execution", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Operator_has_reports_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Operator+Macro (shared)", identifier: "bl_idname", kind: "string", extra_args: "", label: "", description: "", sdna: Some("type->idname"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["nullptr", "nullptr", "rna_Operator_bl_idname_set"], update: None, struct_type: None, flags: &["maxlength(OP_MAX_TYPENAME)", "registerable", "name_property"] },
    PropertyDef { struct_name: "Operator+Macro (shared)", identifier: "bl_label", kind: "string", extra_args: "", label: "", description: "", sdna: Some("type->name"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["nullptr", "nullptr", "rna_Operator_bl_label_set"], update: None, struct_type: None, flags: &["maxlength(OP_MAX_TYPENAME)", "registerable"] },
    PropertyDef { struct_name: "Operator+Macro (shared)", identifier: "bl_translation_context", kind: "string", extra_args: "", label: "", description: "", sdna: Some("type->translation_context"), range: None, soft_range: None, step: None, precision: None, default_value: Some("BLT_I18NCONTEXT_OPERATOR_DEFAULT"), enum_items: None, funcs: &["rna_Operator_bl_translation_context_get", "rna_Operator_bl_translation_context_length", "rna_Operator_bl_translation_context_set"], update: None, struct_type: None, flags: &["maxlength(BKE_ST_MAXNAME)", "registerable_optional"] },
    PropertyDef { struct_name: "Operator+Macro (shared)", identifier: "bl_description", kind: "string", extra_args: "", label: "", description: "", sdna: Some("type->description"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Operator_bl_description_get", "rna_Operator_bl_description_length", "rna_Operator_bl_description_set"], update: None, struct_type: None, flags: &["maxlength(RNA_DYN_DESCR_MAX)", "registerable_optional"] },
    PropertyDef { struct_name: "Operator+Macro (shared)", identifier: "bl_undo_group", kind: "string", extra_args: "", label: "", description: "", sdna: Some("type->undo_group"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Operator_bl_undo_group_get", "rna_Operator_bl_undo_group_length", "rna_Operator_bl_undo_group_set"], update: None, struct_type: None, flags: &["maxlength(OP_MAX_TYPENAME)", "registerable_optional"] },
    PropertyDef { struct_name: "Operator+Macro (shared)", identifier: "bl_options", kind: "enum_flag", extra_args: "", label: "Options", description: "Options for this operator type", sdna: Some("type->flag"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_operator_type_flag_items"), funcs: &[], update: None, struct_type: None, flags: &["registerable_optional"] },
    PropertyDef { struct_name: "Operator+Macro (shared)", identifier: "bl_cursor_pending", kind: "enum", extra_args: "", label: "Idle Cursor", description: "Cursor to use when waiting for the user to select a location to activate the operator (when ``bl_options`` has ``DEPENDS_ON_CURSOR`` set)", sdna: Some("type->cursor_pending"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_window_cursor_items"), funcs: &[], update: None, struct_type: None, flags: &["registerable_optional"] },
    PropertyDef { struct_name: "Operator", identifier: "layout", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Operator_layout_get"], update: None, struct_type: Some("UILayout"), flags: &[] },
    PropertyDef { struct_name: "Operator", identifier: "options", kind: "pointer", extra_args: "", label: "Options", description: "Runtime options", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Operator_options_get"], update: None, struct_type: Some("OperatorOptions"), flags: &["never_null"] },
    PropertyDef { struct_name: "Operator", identifier: "macros", kind: "collection", extra_args: "", label: "Macros", description: "", sdna: Some("macro"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Macro"), flags: &[] },
    PropertyDef { struct_name: "OperatorMacro", identifier: "properties", kind: "pointer", extra_args: "", label: "Properties", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_OperatorMacro_properties_get"], update: None, struct_type: Some("OperatorProperties"), flags: &["never_null"] },
    PropertyDef { struct_name: "OperatorMousePath", identifier: "loc", kind: "float_array", extra_args: "2, PROP_XYZ", label: "Location", description: "Mouse location", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["idproperty"] },
    PropertyDef { struct_name: "OperatorMousePath", identifier: "time", kind: "float", extra_args: "", label: "Time", description: "Time of mouse location", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["idproperty"] },
    PropertyDef { struct_name: "OperatorFileListElement", identifier: "name", kind: "string", extra_args: "PROP_FILENAME", label: "Name", description: "Name of a file or directory within a file list", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(FILE_MAX)", "idproperty"] },
    PropertyDef { struct_name: "NDOFMotionEventData", identifier: "translation", kind: "float_array", extra_args: "3, PROP_XYZ", label: "Translation", description: "The translation of this motion event. The range on each axis is [-1 to 1], before being multiplied by the sensitivity preference. This is typically scaled by the time-delta before use.", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_NDOFMotionEventData_translation_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "NDOFMotionEventData", identifier: "rotation", kind: "float_array", extra_args: "3, PROP_XYZ", label: "Rotation", description: "Axis-angle rotation of this motion event. The vector magnitude is the angle where 1.0 represents 360 degrees. The angle is typically scaled by the time-delta before use.", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_NDOFMotionEventData_rotation_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "NDOFMotionEventData", identifier: "progress", kind: "enum", extra_args: "", label: "Progress", description: "Indicates the gesture phase", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_ndof_motion_progress_items"), funcs: &["rna_NDOFMotionEventData_progress_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "NDOFMotionEventData", identifier: "time_delta", kind: "float", extra_args: "PROP_TIME", label: "Time Delta", description: "Time since previous motion event (in seconds)", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_NDOFMotionEventData_time_delta_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "ascii", kind: "string", extra_args: "", label: "ASCII", description: "Single ASCII character for this event", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Event_ascii_get", "rna_Event_ascii_length"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "unicode", kind: "string", extra_args: "", label: "Unicode", description: "Single unicode character for this event", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Event_unicode_get", "rna_Event_unicode_length"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "value", kind: "enum", extra_args: "", label: "Value", description: "The type of event, only applies to some", sdna: Some("val"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_event_value_items"), funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "value_prev", kind: "enum", extra_args: "", label: "Previous Value", description: "The type of event, only applies to some", sdna: Some("prev_val"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_event_value_items"), funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "type", kind: "enum", extra_args: "", label: "Type", description: "", sdna: Some("type"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_event_type_items"), funcs: &[], update: None, struct_type: None, flags: &["translation_context(BLT_I18NCONTEXT_UI_EVENTS)", "editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "type_prev", kind: "enum", extra_args: "", label: "Previous Type", description: "", sdna: Some("prev_type"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_event_type_items"), funcs: &[], update: None, struct_type: None, flags: &["translation_context(BLT_I18NCONTEXT_UI_EVENTS)", "editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "direction", kind: "enum", extra_args: "", label: "Direction", description: "The direction (only applies to drag events)", sdna: Some("direction"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_event_direction_items"), funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "is_repeat", kind: "bool", extra_args: "", label: "Is Repeat", description: "The event is generated by holding a key down", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Event_is_repeat_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "is_consecutive", kind: "bool", extra_args: "", label: "Is Consecutive", description: "Part of a trackpad or NDOF motion, interrupted by cursor motion, button or key press events", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Event_is_consecutive_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "mouse_x", kind: "int", extra_args: "", label: "Mouse X Position", description: "The window relative horizontal location of the mouse", sdna: Some("xy[0]"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "mouse_y", kind: "int", extra_args: "", label: "Mouse Y Position", description: "The window relative vertical location of the mouse", sdna: Some("xy[1]"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "mouse_region_x", kind: "int", extra_args: "", label: "Mouse X Position", description: "The region relative horizontal location of the mouse", sdna: Some("mval[0]"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "mouse_region_y", kind: "int", extra_args: "", label: "Mouse Y Position", description: "The region relative vertical location of the mouse", sdna: Some("mval[1]"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "mouse_prev_x", kind: "int", extra_args: "", label: "Mouse Previous X Position", description: "The window relative horizontal location of the mouse", sdna: Some("prev_xy[0]"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "mouse_prev_y", kind: "int", extra_args: "", label: "Mouse Previous Y Position", description: "The window relative vertical location of the mouse", sdna: Some("prev_xy[1]"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "mouse_prev_press_x", kind: "int", extra_args: "", label: "Mouse Previous X Press Position", description: "The window relative horizontal location of the last press event", sdna: Some("prev_press_xy[0]"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "mouse_prev_press_y", kind: "int", extra_args: "", label: "Mouse Previous Y Press Position", description: "The window relative vertical location of the last press event", sdna: Some("prev_press_xy[1]"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "pressure", kind: "float", extra_args: "PROP_FACTOR", label: "Tablet Pressure", description: "The pressure of the tablet or 1.0 if no tablet present", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("1.0f"), enum_items: None, funcs: &["rna_Event_pressure_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "tilt", kind: "float_array", extra_args: "2, PROP_XYZ_LENGTH", label: "Tablet Tilt", description: "The pressure of the tablet or zeroes if no tablet present", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Event_tilt_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "is_tablet", kind: "bool", extra_args: "", label: "Is Tablet", description: "The event has tablet data", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Event_is_tablet_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "is_mouse_absolute", kind: "bool", extra_args: "", label: "Absolute Motion", description: "The last motion event was an absolute input", sdna: Some("tablet.is_motion_absolute, 1"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "ndof_motion", kind: "pointer", extra_args: "", label: "NDOF motion", description: "NDOF motion event data", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Event_ndof_motion_get"], update: None, struct_type: Some("NDOFMotionEventData"), flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "xr", kind: "pointer", extra_args: "", label: "XR", description: "XR event data", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Event_xr_get"], update: None, struct_type: Some("XrEventData"), flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "shift", kind: "bool", extra_args: "", label: "Shift", description: "True when the Shift key is held", sdna: Some("modifier, KM_SHIFT"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)", "translation_context(BLT_I18NCONTEXT_ID_WINDOWMANAGER)"] },
    PropertyDef { struct_name: "Event", identifier: "ctrl", kind: "bool", extra_args: "", label: "Ctrl", description: "True when the Ctrl key is held", sdna: Some("modifier, KM_CTRL"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "alt", kind: "bool", extra_args: "", label: "Alt", description: "True when the Alt/Option key is held", sdna: Some("modifier, KM_ALT"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "oskey", kind: "bool", extra_args: "", label: "OS Key", description: "True when the Cmd key is held", sdna: Some("modifier, KM_OSKEY"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Event", identifier: "hyper", kind: "bool", extra_args: "", label: "Hyper", description: "True when the Hyper key is held", sdna: Some("modifier, KM_HYPER"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Timer", identifier: "time_step", kind: "float", extra_args: "", label: "Time Step", description: "", sdna: Some("time_step"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Timer", identifier: "time_delta", kind: "float", extra_args: "", label: "Delta", description: "Time since last step in seconds", sdna: Some("time_delta"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Timer", identifier: "time_duration", kind: "float", extra_args: "", label: "Delta", description: "Time since the timer started seconds", sdna: Some("time_duration"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "(dynamic:rna_type)", identifier: "layout", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["layout_get_fn"], update: None, struct_type: Some("UILayout"), flags: &[] },
    PropertyDef { struct_name: "Stereo3dDisplay", identifier: "display_mode", kind: "enum", extra_args: "", label: "Display Mode", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_stereo3d_display_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Stereo3dDisplay", identifier: "anaglyph_type", kind: "enum", extra_args: "", label: "Anaglyph Type", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_stereo3d_anaglyph_type_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Stereo3dDisplay", identifier: "interlace_type", kind: "enum", extra_args: "", label: "Interlace Type", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_stereo3d_interlace_type_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Stereo3dDisplay", identifier: "use_interlace_swap", kind: "bool", extra_args: "", label: "Swap Left/Right", description: "Swap left and right stereo channels", sdna: Some("flag, S3D_INTERLACE_SWAP"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Stereo3dDisplay", identifier: "use_sidebyside_crosseyed", kind: "bool", extra_args: "", label: "Cross-Eyed", description: "Right eye should see left image and vice versa", sdna: Some("flag, S3D_SIDEBYSIDE_CROSSEYED"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Window", identifier: "parent", kind: "pointer", extra_args: "", label: "Parent Window", description: "Active workspace and scene follow this window", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Window", identifier: "scene", kind: "pointer", extra_args: "", label: "Scene", description: "Active scene to be edited in the window", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["nullptr", "rna_Window_scene_set"], update: Some("rna_Window_scene_update"), struct_type: None, flags: &["editable", "never_null", "context_update"] },
    PropertyDef { struct_name: "Window", identifier: "global_areas", kind: "collection", extra_args: "", label: "Areas", description: "Areas at the edges of the window that are not part of the flexible screen layout (such as top and status bar)", sdna: Some("global_areas.areabase"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Area"), flags: &[] },
    PropertyDef { struct_name: "Window", identifier: "workspace", kind: "pointer", extra_args: "", label: "Workspace", description: "Active workspace showing in the window", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Window_workspace_get", "rna_Window_workspace_set"], update: Some("rna_Window_workspace_update"), struct_type: Some("WorkSpace"), flags: &["never_null", "editable", "context_update"] },
    PropertyDef { struct_name: "Window", identifier: "screen", kind: "pointer", extra_args: "", label: "Screen", description: "Active workspace screen showing in the window", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Window_screen_get", "rna_Window_screen_set", "nullptr", "rna_Window_screen_assign_poll"], update: Some("rna_workspace_screen_update"), struct_type: Some("Screen"), flags: &["translation_context(BLT_I18NCONTEXT_ID_SCREEN)", "never_null", "editable", "context_update"] },
    PropertyDef { struct_name: "Window", identifier: "view_layer", kind: "pointer", extra_args: "", label: "Active View Layer", description: "The active workspace view layer showing in the window", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Window_view_layer_get", "rna_Window_view_layer_set"], update: Some("NC_SCREEN | ND_LAYER"), struct_type: Some("ViewLayer"), flags: &["editable", "never_null"] },
    PropertyDef { struct_name: "Window", identifier: "x", kind: "int", extra_args: "", label: "X Position", description: "Horizontal location of the window", sdna: Some("posx"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Window", identifier: "y", kind: "int", extra_args: "", label: "Y Position", description: "Vertical location of the window", sdna: Some("posy"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Window", identifier: "width", kind: "int", extra_args: "PROP_UNSIGNED", label: "Width", description: "Window width", sdna: Some("sizex"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Window", identifier: "height", kind: "int", extra_args: "PROP_UNSIGNED", label: "Height", description: "Window height", sdna: Some("sizey"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Window", identifier: "stereo_3d_display", kind: "pointer", extra_args: "", label: "Stereo 3D Display", description: "Settings for stereo 3D display", sdna: Some("stereo3d_format"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Stereo3dDisplay"), flags: &["never_null"] },
    PropertyDef { struct_name: "Window", identifier: "support_hdr_color", kind: "bool", extra_args: "", label: "Support HDR Color", description: "The window has a HDR graphics buffer that wide gamut and high dynamic range colors can be written to, in extended sRGB color space.", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Window_support_hdr_color_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Window", identifier: "modal_operators", kind: "collection", extra_args: "", label: "Modal Operators", description: "A list of currently running modal operators", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Window_modal_operators_begin", "rna_iterator_listbase_next", "rna_iterator_listbase_end", "rna_Window_modal_operators_get"], update: None, struct_type: Some("Operator"), flags: &["editable(false)"] },
    PropertyDef { struct_name: "KeyConfigurations", identifier: "active", kind: "pointer", extra_args: "", label: "Active KeyConfig", description: "Active key configuration (preset)", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_WindowManager_active_keyconfig_get", "rna_WindowManager_active_keyconfig_set"], update: None, struct_type: Some("KeyConfig"), flags: &["editable"] },
    PropertyDef { struct_name: "KeyConfigurations", identifier: "default", kind: "pointer", extra_args: "", label: "Default Key Configuration", description: "Default builtin key configuration", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_WindowManager_default_keyconfig_get"], update: None, struct_type: Some("KeyConfig"), flags: &[] },
    PropertyDef { struct_name: "KeyConfigurations", identifier: "addon", kind: "pointer", extra_args: "", label: "Add-on Key Configuration", description: "Key configuration that can be extended by add-ons, and is added to the active configuration when handling events", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_WindowManager_addon_keyconfig_get"], update: None, struct_type: Some("KeyConfig"), flags: &[] },
    PropertyDef { struct_name: "KeyConfigurations", identifier: "user", kind: "pointer", extra_args: "", label: "User Key Configuration", description: "Final key configuration that combines keymaps from the active and add-on configurations, and can be edited by the user", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_WindowManager_user_keyconfig_get"], update: None, struct_type: Some("KeyConfig"), flags: &[] },
    PropertyDef { struct_name: "Report", identifier: "session_uid", kind: "int", extra_args: "", label: "Session UID", description: "Unique per-session report identifier", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Report_session_uid_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Report", identifier: "type", kind: "enum", extra_args: "", label: "Type", description: "Report type (severity)", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_wm_report_items"), funcs: &["rna_Report_type_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Report", identifier: "message", kind: "string", extra_args: "", label: "Message", description: "Report message text", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Report_message_get", "rna_Report_message_length"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "WindowManager", identifier: "operators", kind: "collection", extra_args: "", label: "Operators", description: "Operator registry", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_WindowManager_operators_begin", "rna_iterator_listbase_next", "rna_iterator_listbase_end", "rna_iterator_listbase_get"], update: None, struct_type: Some("Operator"), flags: &[] },
    PropertyDef { struct_name: "WindowManager", identifier: "reports", kind: "collection", extra_args: "", label: "Reports", description: "Collection of reports", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_WindowManager_reports_begin", "rna_iterator_listbase_next", "rna_iterator_listbase_end", "rna_iterator_listbase_get"], update: None, struct_type: Some("Report"), flags: &[] },
    PropertyDef { struct_name: "WindowManager", identifier: "windows", kind: "collection", extra_args: "", label: "Windows", description: "Open windows", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Window"), flags: &[] },
    PropertyDef { struct_name: "WindowManager", identifier: "keyconfigs", kind: "collection", extra_args: "", label: "Key Configurations", description: "Registered key configurations", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_WindowManager_keyconfigs_begin", "rna_iterator_listbase_next", "rna_iterator_listbase_end", "rna_iterator_listbase_get"], update: None, struct_type: Some("KeyConfig"), flags: &[] },
    PropertyDef { struct_name: "WindowManager", identifier: "undo_stack", kind: "pointer", extra_args: "", label: "Undo Stack", description: "Read-only access to the undo stack", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_WindowManager_undo_stack_get"], update: None, struct_type: Some("UndoStack"), flags: &["editable(false)"] },
    PropertyDef { struct_name: "WindowManager", identifier: "xr_session_settings", kind: "pointer", extra_args: "", label: "XR Session Settings", description: "", sdna: Some("xr.session_settings"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["never_null"] },
    PropertyDef { struct_name: "WindowManager", identifier: "xr_session_state", kind: "pointer", extra_args: "", label: "XR Session State", description: "Runtime state information about the VR session", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_WindowManager_xr_session_state_get"], update: None, struct_type: Some("XrSessionState"), flags: &["editable(false)"] },
    PropertyDef { struct_name: "WindowManager", identifier: "extensions_updates", kind: "int", extra_args: "", label: "Extensions Updates", description: "Number of extensions with available update", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_WindowManager_extensions_statusbar_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "WindowManager", identifier: "extensions_blocked", kind: "int", extra_args: "", label: "Extensions Blocked", description: "Number of installed extensions which are blocked", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_WindowManager_extensions_statusbar_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "WindowManager", identifier: "is_event_handling_break", kind: "bool", extra_args: "", label: "Event Handling Break", description: "Remaining events in the queue are delayed until the next main loop iteration", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_WindowManager_is_event_handling_break_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "KeyConfigPreferences", identifier: "bl_idname", kind: "string", extra_args: "", label: "", description: "", sdna: Some("idname"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["registerable"] },
    PropertyDef { struct_name: "KeyConfig", identifier: "name", kind: "string", extra_args: "", label: "Name", description: "Name of the key configuration", sdna: Some("idname"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["name_property"] },
    PropertyDef { struct_name: "KeyConfig", identifier: "keymaps", kind: "collection", extra_args: "", label: "Key Maps", description: "Key maps configured as part of this configuration", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMap"), flags: &[] },
    PropertyDef { struct_name: "KeyConfig", identifier: "is_user_defined", kind: "bool", extra_args: "", label: "User Defined", description: "Indicates that a keyconfig was defined by the user", sdna: Some("flag, KEYCONF_USER"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "KeyConfig", identifier: "preferences", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_wmKeyConfig_preferences_get"], update: None, struct_type: Some("KeyConfigPreferences"), flags: &[] },
    PropertyDef { struct_name: "KeyMap", identifier: "name", kind: "string", extra_args: "", label: "Name", description: "Name of the key map", sdna: Some("idname"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)", "name_property"] },
    PropertyDef { struct_name: "KeyMap", identifier: "bl_owner_id", kind: "string", extra_args: "", label: "Owner", description: "Internal owner", sdna: Some("owner_id"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "KeyMap", identifier: "space_type", kind: "enum", extra_args: "", label: "Space Type", description: "Optional space type keymap is associated with", sdna: Some("spaceid"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_space_type_items"), funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "KeyMap", identifier: "region_type", kind: "enum", extra_args: "", label: "Region Type", description: "Optional region type keymap is associated with", sdna: Some("regionid"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_region_type_items"), funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "KeyMap", identifier: "keymap_items", kind: "collection", extra_args: "", label: "Items", description: "Items in the keymap, linking an operator to an input event", sdna: Some("items"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMapItem"), flags: &[] },
    PropertyDef { struct_name: "KeyMap", identifier: "is_user_modified", kind: "bool", extra_args: "", label: "User Defined", description: "Keymap is defined by the user", sdna: Some("flag, KEYMAP_USER_MODIFIED"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "KeyMap", identifier: "is_modal", kind: "bool", extra_args: "", label: "Modal Keymap", description: "Indicates that a keymap is used for translate modal events for an operator", sdna: Some("flag, KEYMAP_MODAL"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "KeyMap", identifier: "show_expanded_items", kind: "bool", extra_args: "", label: "Items Expanded", description: "Expanded in the user interface", sdna: Some("flag, KEYMAP_EXPANDED"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "KeyMap", identifier: "show_expanded_children", kind: "bool", extra_args: "", label: "Children Expanded", description: "Children expanded in the user interface", sdna: Some("flag, KEYMAP_CHILDREN_EXPANDED"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "KeyMap", identifier: "modal_event_values", kind: "collection", extra_args: "", label: "Modal Events", description: "Give access to the possible event values of this modal keymap's items (#KeyMapItem.propvalue), for API introspection", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_KeyMap_modal_event_values_items_begin", "rna_iterator_array_next", "rna_iterator_array_end", "rna_iterator_array_get"], update: None, struct_type: Some("EnumPropertyItem"), flags: &["editable(false)"] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "idname", kind: "string", extra_args: "", label: "Identifier", description: "Identifier of operator to call on input event", sdna: Some("idname"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_wmKeyMapItem_idname_get", "rna_wmKeyMapItem_idname_length", "rna_wmKeyMapItem_idname_set"], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &["search_func(\"WM_operatortype_idname_visit_for_search\", PROP_STRING_SEARCH_SORT | PROP_STRING_SEARCH_SUGGESTION)", "name_property"] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "name", kind: "string", extra_args: "", label: "Name", description: "Name of operator (translated) to call on input event", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_wmKeyMapItem_name_get", "rna_wmKeyMapItem_name_length"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "properties", kind: "pointer", extra_args: "", label: "Properties", description: "Properties to set when the operator is called", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_KeyMapItem_properties_get"], update: Some("rna_KeyMapItem_update"), struct_type: Some("OperatorProperties"), flags: &[] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "map_type", kind: "enum", extra_args: "", label: "Map Type", description: "Type of event mapping", sdna: Some("maptype"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("map_type_items"), funcs: &["rna_wmKeyMapItem_map_type_get", "rna_wmKeyMapItem_map_type_set"], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "type", kind: "enum", extra_args: "", label: "Type", description: "Type of event", sdna: Some("type"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_event_type_items"), funcs: &["nullptr", "nullptr", "rna_KeyMapItem_type_itemf"], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &["translation_context(BLT_I18NCONTEXT_UI_EVENTS)"] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "value", kind: "enum", extra_args: "", label: "Value", description: "", sdna: Some("val"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_event_value_items"), funcs: &[], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &["translation_context(BLT_I18NCONTEXT_UI_EVENTS)"] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "direction", kind: "enum", extra_args: "", label: "Direction", description: "The direction (only applies to drag events)", sdna: Some("direction"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_event_direction_items"), funcs: &[], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "id", kind: "int", extra_args: "", label: "ID", description: "ID of the item", sdna: Some("id"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "any", kind: "bool", extra_args: "", label: "Any", description: "Any modifier keys pressed", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_KeyMapItem_any_get", "rna_KeyMapItem_any_set"], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "shift", kind: "int", extra_args: "", label: "Shift", description: "Shift key pressed, -1 for any state", sdna: Some("shift"), range: Some(("KM_ANY", "KM_MOD_HELD")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &["translation_context(BLT_I18NCONTEXT_ID_WINDOWMANAGER)"] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "ctrl", kind: "int", extra_args: "", label: "Ctrl", description: "Control key pressed, -1 for any state", sdna: Some("ctrl"), range: Some(("KM_ANY", "KM_MOD_HELD")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "alt", kind: "int", extra_args: "", label: "Alt", description: "Alt key pressed, -1 for any state", sdna: Some("alt"), range: Some(("KM_ANY", "KM_MOD_HELD")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "oskey", kind: "int", extra_args: "", label: "OS Key", description: "Operating system key pressed, -1 for any state", sdna: Some("oskey"), range: Some(("KM_ANY", "KM_MOD_HELD")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "hyper", kind: "int", extra_args: "", label: "Hyper", description: "Hyper key pressed, -1 for any state", sdna: Some("hyper"), range: Some(("KM_ANY", "KM_MOD_HELD")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "shift_ui", kind: "bool", extra_args: "", label: "Shift", description: "Shift key pressed", sdna: Some("shift"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_KeyMapItem_shift_get"], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &["translation_context(BLT_I18NCONTEXT_ID_WINDOWMANAGER)"] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "ctrl_ui", kind: "bool", extra_args: "", label: "Ctrl", description: "Control key pressed", sdna: Some("ctrl"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_KeyMapItem_ctrl_get"], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "alt_ui", kind: "bool", extra_args: "", label: "Alt", description: "Alt key pressed", sdna: Some("alt"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_KeyMapItem_alt_get"], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "oskey_ui", kind: "bool", extra_args: "", label: "OS Key", description: "Operating system key pressed", sdna: Some("oskey"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_KeyMapItem_oskey_get"], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "hyper_ui", kind: "bool", extra_args: "", label: "Hyper", description: "Hyper key pressed. An additional modifier which can be configured on Linux, typically replacing CapsLock", sdna: Some("hyper"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_KeyMapItem_hyper_get"], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "key_modifier", kind: "enum", extra_args: "", label: "Key Modifier", description: "Regular key pressed as a modifier", sdna: Some("keymodifier"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_event_type_items"), funcs: &["nullptr", "rna_wmKeyMapItem_keymodifier_set"], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &["translation_context(BLT_I18NCONTEXT_UI_EVENTS)"] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "repeat", kind: "bool", extra_args: "", label: "Repeat", description: "Active on key-repeat events (when a key is held)", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &["no_deg_update", "sdna_negative(\"flag\", KMI_REPEAT_IGNORE)"] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "show_expanded", kind: "bool", extra_args: "", label: "Expanded", description: "Show key map event and property details in the user interface", sdna: Some("flag, KMI_EXPANDED"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["no_deg_update"] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "propvalue", kind: "enum", extra_args: "", label: "Property Value", description: "The value this event translates to in a modal keymap", sdna: Some("propvalue"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_keymap_propvalue_items"), funcs: &["nullptr", "nullptr", "rna_KeyMapItem_propvalue_itemf"], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &["translation_context(BLT_I18NCONTEXT_ID_WINDOWMANAGER)"] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "active", kind: "bool", extra_args: "", label: "Active", description: "Activate or deactivate item", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_KeyMapItem_update"), struct_type: None, flags: &["sdna_negative(\"flag\", KMI_INACTIVE)"] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "is_user_modified", kind: "bool", extra_args: "", label: "User Modified", description: "Is this keymap item modified by the user", sdna: Some("flag, KMI_USER_MODIFIED"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "KeyMapItem", identifier: "is_user_defined", kind: "bool", extra_args: "", label: "User Defined", description: "Is this keymap item user defined (does not just replace a builtin item)", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_KeyMapItem_userdefined_get"], update: None, struct_type: None, flags: &["editable(false)"] },
];

pub static FUNCTION_DEFS: &[FunctionDef] = &[
];

/// Enum items from `event_mouse_type_items` (value resolved from DNA/RNA headers where possible).
pub static ENUM_EVENT_MOUSE_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(1), value_expr: "LEFTMOUSE", identifier: "LEFTMOUSE", icon: "0", name: "", description: "" },
    EnumItem { value: Some(2), value_expr: "MIDDLEMOUSE", identifier: "MIDDLEMOUSE", icon: "0", name: "", description: "" },
    EnumItem { value: Some(3), value_expr: "RIGHTMOUSE", identifier: "RIGHTMOUSE", icon: "0", name: "", description: "" },
    EnumItem { value: Some(7), value_expr: "BUTTON4MOUSE", identifier: "BUTTON4MOUSE", icon: "0", name: "", description: "" },
    EnumItem { value: Some(8), value_expr: "BUTTON5MOUSE", identifier: "BUTTON5MOUSE", icon: "0", name: "", description: "" },
    EnumItem { value: Some(18), value_expr: "BUTTON6MOUSE", identifier: "BUTTON6MOUSE", icon: "0", name: "", description: "" },
    EnumItem { value: Some(19), value_expr: "BUTTON7MOUSE", identifier: "BUTTON7MOUSE", icon: "0", name: "", description: "" },
    EnumItem { value: Some(26), value_expr: "TABLET_STYLUS", identifier: "PEN", icon: "0", name: "", description: "" },
    EnumItem { value: Some(27), value_expr: "TABLET_ERASER", identifier: "ERASER", icon: "0", name: "", description: "" },
    EnumItem { value: Some(4), value_expr: "MOUSEMOVE", identifier: "MOUSEMOVE", icon: "0", name: "", description: "" },
    EnumItem { value: Some(14), value_expr: "MOUSEPAN", identifier: "TRACKPADPAN", icon: "0", name: "", description: "" },
    EnumItem { value: Some(0), value_expr: "MOUSEZOOM", identifier: "TRACKPADZOOM", icon: "0", name: "", description: "" },
    EnumItem { value: Some(16), value_expr: "MOUSEROTATE", identifier: "MOUSEROTATE", icon: "0", name: "", description: "" },
    EnumItem { value: Some(23), value_expr: "MOUSESMARTZOOM", identifier: "MOUSESMARTZOOM", icon: "0", name: "", description: "" },
    EnumItem { value: Some(10), value_expr: "WHEELUPMOUSE", identifier: "WHEELUPMOUSE", icon: "0", name: "", description: "" },
    EnumItem { value: Some(11), value_expr: "WHEELDOWNMOUSE", identifier: "WHEELDOWNMOUSE", icon: "0", name: "", description: "" },
    EnumItem { value: Some(12), value_expr: "WHEELINMOUSE", identifier: "WHEELINMOUSE", icon: "0", name: "", description: "" },
    EnumItem { value: Some(13), value_expr: "WHEELOUTMOUSE", identifier: "WHEELOUTMOUSE", icon: "0", name: "", description: "" },
    EnumItem { value: Some(20), value_expr: "WHEELLEFTMOUSE", identifier: "WHEELLEFTMOUSE", icon: "0", name: "", description: "" },
    EnumItem { value: Some(21), value_expr: "WHEELRIGHTMOUSE", identifier: "WHEELRIGHTMOUSE", icon: "0", name: "", description: "" },
];

/// Enum items from `event_timer_type_items` (value resolved from DNA/RNA headers where possible).
pub static ENUM_EVENT_TIMER_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(272), value_expr: "TIMER", identifier: "TIMER", icon: "0", name: "Timer", description: "" },
    EnumItem { value: Some(273), value_expr: "TIMER0", identifier: "TIMER0", icon: "0", name: "Timer 0", description: "" },
    EnumItem { value: Some(274), value_expr: "TIMER1", identifier: "TIMER1", icon: "0", name: "Timer 1", description: "" },
    EnumItem { value: Some(275), value_expr: "TIMER2", identifier: "TIMER2", icon: "0", name: "Timer 2", description: "" },
    EnumItem { value: Some(276), value_expr: "TIMERJOBS", identifier: "TIMER_JOBS", icon: "0", name: "Timer Jobs", description: "" },
    EnumItem { value: Some(277), value_expr: "TIMERAUTOSAVE", identifier: "TIMER_AUTOSAVE", icon: "0", name: "Timer Autosave", description: "" },
    EnumItem { value: Some(278), value_expr: "TIMERREPORT", identifier: "TIMER_REPORT", icon: "0", name: "Timer Report", description: "" },
    EnumItem { value: Some(279), value_expr: "TIMERREGION", identifier: "TIMERREGION", icon: "0", name: "Timer Region", description: "" },
];

/// Enum items from `event_textinput_type_items` (value resolved from DNA/RNA headers where possible).
pub static ENUM_EVENT_TEXTINPUT_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(-2), value_expr: "KM_TEXTINPUT", identifier: "TEXTINPUT", icon: "0", name: "Text Input", description: "" },
];

/// Enum items from `event_ndof_type_items` (value resolved from DNA/RNA headers where possible).
pub static ENUM_EVENT_NDOF_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(400), value_expr: "NDOF_MOTION", identifier: "NDOF_MOTION", icon: "0", name: "", description: "" },
    EnumItem { value: Some(401), value_expr: "NDOF_BUTTON_MENU", identifier: "NDOF_BUTTON_MENU", icon: "0", name: "", description: "" },
    EnumItem { value: Some(402), value_expr: "NDOF_BUTTON_FIT", identifier: "NDOF_BUTTON_FIT", icon: "0", name: "", description: "" },
    EnumItem { value: Some(403), value_expr: "NDOF_BUTTON_TOP", identifier: "NDOF_BUTTON_TOP", icon: "0", name: "", description: "" },
    EnumItem { value: Some(404), value_expr: "NDOF_BUTTON_BOTTOM", identifier: "NDOF_BUTTON_BOTTOM", icon: "0", name: "", description: "" },
    EnumItem { value: Some(405), value_expr: "NDOF_BUTTON_LEFT", identifier: "NDOF_BUTTON_LEFT", icon: "0", name: "", description: "" },
    EnumItem { value: Some(406), value_expr: "NDOF_BUTTON_RIGHT", identifier: "NDOF_BUTTON_RIGHT", icon: "0", name: "", description: "" },
    EnumItem { value: Some(407), value_expr: "NDOF_BUTTON_FRONT", identifier: "NDOF_BUTTON_FRONT", icon: "0", name: "", description: "" },
    EnumItem { value: Some(408), value_expr: "NDOF_BUTTON_BACK", identifier: "NDOF_BUTTON_BACK", icon: "0", name: "", description: "" },
    EnumItem { value: Some(409), value_expr: "NDOF_BUTTON_ISO1", identifier: "NDOF_BUTTON_ISO1", icon: "0", name: "", description: "" },
    EnumItem { value: Some(410), value_expr: "NDOF_BUTTON_ISO2", identifier: "NDOF_BUTTON_ISO2", icon: "0", name: "", description: "" },
    EnumItem { value: Some(411), value_expr: "NDOF_BUTTON_ROLL_CW", identifier: "NDOF_BUTTON_ROLL_CW", icon: "0", name: "", description: "" },
    EnumItem { value: Some(412), value_expr: "NDOF_BUTTON_ROLL_CCW", identifier: "NDOF_BUTTON_ROLL_CCW", icon: "0", name: "", description: "" },
    EnumItem { value: Some(413), value_expr: "NDOF_BUTTON_SPIN_CW", identifier: "NDOF_BUTTON_SPIN_CW", icon: "0", name: "", description: "" },
    EnumItem { value: Some(414), value_expr: "NDOF_BUTTON_SPIN_CCW", identifier: "NDOF_BUTTON_SPIN_CCW", icon: "0", name: "", description: "" },
    EnumItem { value: Some(25), value_expr: "NDOF_BUTTON_TILT_CW", identifier: "NDOF_BUTTON_TILT_CW", icon: "0", name: "", description: "" },
    EnumItem { value: Some(416), value_expr: "NDOF_BUTTON_TILT_CCW", identifier: "NDOF_BUTTON_TILT_CCW", icon: "0", name: "", description: "" },
    EnumItem { value: Some(417), value_expr: "NDOF_BUTTON_ROTATE", identifier: "NDOF_BUTTON_ROTATE", icon: "0", name: "", description: "" },
    EnumItem { value: Some(418), value_expr: "NDOF_BUTTON_PANZOOM", identifier: "NDOF_BUTTON_PANZOOM", icon: "0", name: "", description: "" },
    EnumItem { value: Some(419), value_expr: "NDOF_BUTTON_DOMINANT", identifier: "NDOF_BUTTON_DOMINANT", icon: "0", name: "", description: "" },
    EnumItem { value: Some(420), value_expr: "NDOF_BUTTON_PLUS", identifier: "NDOF_BUTTON_PLUS", icon: "0", name: "", description: "" },
    EnumItem { value: Some(421), value_expr: "NDOF_BUTTON_MINUS", identifier: "NDOF_BUTTON_MINUS", icon: "0", name: "", description: "" },
    EnumItem { value: Some(422), value_expr: "NDOF_BUTTON_V1", identifier: "NDOF_BUTTON_V1", icon: "0", name: "", description: "" },
    EnumItem { value: Some(423), value_expr: "NDOF_BUTTON_V2", identifier: "NDOF_BUTTON_V2", icon: "0", name: "", description: "" },
    EnumItem { value: Some(424), value_expr: "NDOF_BUTTON_V3", identifier: "NDOF_BUTTON_V3", icon: "0", name: "", description: "" },
    EnumItem { value: Some(426), value_expr: "NDOF_BUTTON_1", identifier: "NDOF_BUTTON_1", icon: "0", name: "", description: "" },
    EnumItem { value: Some(427), value_expr: "NDOF_BUTTON_2", identifier: "NDOF_BUTTON_2", icon: "0", name: "", description: "" },
    EnumItem { value: Some(428), value_expr: "NDOF_BUTTON_3", identifier: "NDOF_BUTTON_3", icon: "0", name: "", description: "" },
    EnumItem { value: Some(429), value_expr: "NDOF_BUTTON_4", identifier: "NDOF_BUTTON_4", icon: "0", name: "", description: "" },
    EnumItem { value: Some(430), value_expr: "NDOF_BUTTON_5", identifier: "NDOF_BUTTON_5", icon: "0", name: "", description: "" },
    EnumItem { value: Some(431), value_expr: "NDOF_BUTTON_6", identifier: "NDOF_BUTTON_6", icon: "0", name: "", description: "" },
    EnumItem { value: Some(432), value_expr: "NDOF_BUTTON_7", identifier: "NDOF_BUTTON_7", icon: "0", name: "", description: "" },
    EnumItem { value: Some(433), value_expr: "NDOF_BUTTON_8", identifier: "NDOF_BUTTON_8", icon: "0", name: "", description: "" },
    EnumItem { value: Some(434), value_expr: "NDOF_BUTTON_9", identifier: "NDOF_BUTTON_9", icon: "0", name: "", description: "" },
    EnumItem { value: Some(435), value_expr: "NDOF_BUTTON_10", identifier: "NDOF_BUTTON_10", icon: "0", name: "", description: "" },
    EnumItem { value: Some(436), value_expr: "NDOF_BUTTON_11", identifier: "NDOF_BUTTON_11", icon: "0", name: "", description: "" },
    EnumItem { value: Some(437), value_expr: "NDOF_BUTTON_12", identifier: "NDOF_BUTTON_12", icon: "0", name: "", description: "" },
];

/// Enum items from `rna_enum_wm_job_type_items_data` (value resolved from DNA/RNA headers where possible).
pub static ENUM_RNA_ENUM_WM_JOB_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(2), value_expr: "WM_JOB_TYPE_RENDER", identifier: "RENDER", icon: "0", name: "Regular rendering", description: "" },
    EnumItem { value: Some(3), value_expr: "WM_JOB_TYPE_RENDER_PREVIEW", identifier: "RENDER_PREVIEW", icon: "0", name: "Rendering previews", description: "" },
    EnumItem { value: Some(8), value_expr: "WM_JOB_TYPE_OBJECT_BAKE", identifier: "OBJECT_BAKE", icon: "0", name: "Object Baking", description: "" },
    EnumItem { value: Some(1), value_expr: "WM_JOB_TYPE_COMPOSITE", identifier: "COMPOSITE", icon: "0", name: "Compositing", description: "" },
    EnumItem { value: Some(24), value_expr: "WM_JOB_TYPE_SHADER_COMPILATION", identifier: "SHADER_COMPILATION", icon: "0", name: "Shader compilation", description: "" },
];

/// Enum items from `rna_enum_event_type_items_data` (value resolved from DNA/RNA headers where possible).
pub static ENUM_RNA_ENUM_EVENT_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "0", identifier: "NONE", icon: "0", name: "", description: "" },
    EnumItem { value: Some(1), value_expr: "LEFTMOUSE", identifier: "LEFTMOUSE", icon: "0", name: "Left Mouse", description: "LMB" },
    EnumItem { value: Some(2), value_expr: "MIDDLEMOUSE", identifier: "MIDDLEMOUSE", icon: "0", name: "Middle Mouse", description: "MMB" },
    EnumItem { value: Some(3), value_expr: "RIGHTMOUSE", identifier: "RIGHTMOUSE", icon: "0", name: "Right Mouse", description: "RMB" },
    EnumItem { value: Some(7), value_expr: "BUTTON4MOUSE", identifier: "BUTTON4MOUSE", icon: "0", name: "Button4 Mouse", description: "MB4" },
    EnumItem { value: Some(8), value_expr: "BUTTON5MOUSE", identifier: "BUTTON5MOUSE", icon: "0", name: "Button5 Mouse", description: "MB5" },
    EnumItem { value: Some(18), value_expr: "BUTTON6MOUSE", identifier: "BUTTON6MOUSE", icon: "0", name: "Button6 Mouse", description: "MB6" },
    EnumItem { value: Some(19), value_expr: "BUTTON7MOUSE", identifier: "BUTTON7MOUSE", icon: "0", name: "Button7 Mouse", description: "MB7" },
    EnumItem { value: Some(26), value_expr: "TABLET_STYLUS", identifier: "PEN", icon: "0", name: "Pen", description: "" },
    EnumItem { value: Some(27), value_expr: "TABLET_ERASER", identifier: "ERASER", icon: "0", name: "Eraser", description: "" },
    EnumItem { value: Some(4), value_expr: "MOUSEMOVE", identifier: "MOUSEMOVE", icon: "0", name: "Mouse Move", description: "MsMov" },
    EnumItem { value: Some(17), value_expr: "INBETWEEN_MOUSEMOVE", identifier: "INBETWEEN_MOUSEMOVE", icon: "0", name: "In-between Move", description: "MsSubMov" },
    EnumItem { value: Some(14), value_expr: "MOUSEPAN", identifier: "TRACKPADPAN", icon: "0", name: "Mouse/Trackpad Pan", description: "MsPan" },
    EnumItem { value: Some(0), value_expr: "MOUSEZOOM", identifier: "TRACKPADZOOM", icon: "0", name: "Mouse/Trackpad Zoom", description: "MsZoom" },
    EnumItem { value: Some(16), value_expr: "MOUSEROTATE", identifier: "MOUSEROTATE", icon: "0", name: "Mouse/Trackpad Rotate", description: "MsRot" },
    EnumItem { value: Some(23), value_expr: "MOUSESMARTZOOM", identifier: "MOUSESMARTZOOM", icon: "0", name: "Mouse/Trackpad Smart Zoom", description: "MsSmartZoom" },
    EnumItem { value: Some(10), value_expr: "WHEELUPMOUSE", identifier: "WHEELUPMOUSE", icon: "0", name: "Wheel Up", description: "WhUp" },
    EnumItem { value: Some(11), value_expr: "WHEELDOWNMOUSE", identifier: "WHEELDOWNMOUSE", icon: "0", name: "Wheel Down", description: "WhDown" },
    EnumItem { value: Some(12), value_expr: "WHEELINMOUSE", identifier: "WHEELINMOUSE", icon: "0", name: "Wheel In", description: "WhIn" },
    EnumItem { value: Some(13), value_expr: "WHEELOUTMOUSE", identifier: "WHEELOUTMOUSE", icon: "0", name: "Wheel Out", description: "WhOut" },
    EnumItem { value: Some(20), value_expr: "WHEELLEFTMOUSE", identifier: "WHEELLEFTMOUSE", icon: "0", name: "Wheel Left", description: "WhLeft" },
    EnumItem { value: Some(21), value_expr: "WHEELRIGHTMOUSE", identifier: "WHEELRIGHTMOUSE", icon: "0", name: "Wheel Right", description: "WhRight" },
    EnumItem { value: Some(97), value_expr: "EVT_AKEY", identifier: "A", icon: "0", name: "A", description: "" },
    EnumItem { value: Some(98), value_expr: "EVT_BKEY", identifier: "B", icon: "0", name: "B", description: "" },
    EnumItem { value: Some(99), value_expr: "EVT_CKEY", identifier: "C", icon: "0", name: "C", description: "" },
    EnumItem { value: Some(100), value_expr: "EVT_DKEY", identifier: "D", icon: "0", name: "D", description: "" },
    EnumItem { value: Some(101), value_expr: "EVT_EKEY", identifier: "E", icon: "0", name: "E", description: "" },
    EnumItem { value: Some(102), value_expr: "EVT_FKEY", identifier: "F", icon: "0", name: "F", description: "" },
    EnumItem { value: Some(103), value_expr: "EVT_GKEY", identifier: "G", icon: "0", name: "G", description: "" },
    EnumItem { value: Some(104), value_expr: "EVT_HKEY", identifier: "H", icon: "0", name: "H", description: "" },
    EnumItem { value: Some(105), value_expr: "EVT_IKEY", identifier: "I", icon: "0", name: "I", description: "" },
    EnumItem { value: Some(106), value_expr: "EVT_JKEY", identifier: "J", icon: "0", name: "J", description: "" },
    EnumItem { value: Some(107), value_expr: "EVT_KKEY", identifier: "K", icon: "0", name: "K", description: "" },
    EnumItem { value: Some(108), value_expr: "EVT_LKEY", identifier: "L", icon: "0", name: "L", description: "" },
    EnumItem { value: Some(109), value_expr: "EVT_MKEY", identifier: "M", icon: "0", name: "M", description: "" },
    EnumItem { value: Some(110), value_expr: "EVT_NKEY", identifier: "N", icon: "0", name: "N", description: "" },
    EnumItem { value: Some(6), value_expr: "EVT_OKEY", identifier: "O", icon: "0", name: "O", description: "" },
    EnumItem { value: Some(112), value_expr: "EVT_PKEY", identifier: "P", icon: "0", name: "P", description: "" },
    EnumItem { value: Some(113), value_expr: "EVT_QKEY", identifier: "Q", icon: "0", name: "Q", description: "" },
    EnumItem { value: Some(114), value_expr: "EVT_RKEY", identifier: "R", icon: "0", name: "R", description: "" },
    EnumItem { value: Some(115), value_expr: "EVT_SKEY", identifier: "S", icon: "0", name: "S", description: "" },
    EnumItem { value: Some(116), value_expr: "EVT_TKEY", identifier: "T", icon: "0", name: "T", description: "" },
    EnumItem { value: Some(117), value_expr: "EVT_UKEY", identifier: "U", icon: "0", name: "U", description: "" },
    EnumItem { value: Some(118), value_expr: "EVT_VKEY", identifier: "V", icon: "0", name: "V", description: "" },
    EnumItem { value: Some(119), value_expr: "EVT_WKEY", identifier: "W", icon: "0", name: "W", description: "" },
    EnumItem { value: Some(120), value_expr: "EVT_XKEY", identifier: "X", icon: "0", name: "X", description: "" },
    EnumItem { value: Some(121), value_expr: "EVT_YKEY", identifier: "Y", icon: "0", name: "Y", description: "" },
    EnumItem { value: Some(122), value_expr: "EVT_ZKEY", identifier: "Z", icon: "0", name: "Z", description: "" },
    EnumItem { value: Some(48), value_expr: "EVT_ZEROKEY", identifier: "ZERO", icon: "0", name: "0", description: "" },
    EnumItem { value: Some(49), value_expr: "EVT_ONEKEY", identifier: "ONE", icon: "0", name: "1", description: "" },
    EnumItem { value: Some(50), value_expr: "EVT_TWOKEY", identifier: "TWO", icon: "0", name: "2", description: "" },
    EnumItem { value: Some(51), value_expr: "EVT_THREEKEY", identifier: "THREE", icon: "0", name: "3", description: "" },
    EnumItem { value: Some(52), value_expr: "EVT_FOURKEY", identifier: "FOUR", icon: "0", name: "4", description: "" },
    EnumItem { value: Some(53), value_expr: "EVT_FIVEKEY", identifier: "FIVE", icon: "0", name: "5", description: "" },
    EnumItem { value: Some(54), value_expr: "EVT_SIXKEY", identifier: "SIX", icon: "0", name: "6", description: "" },
    EnumItem { value: Some(55), value_expr: "EVT_SEVENKEY", identifier: "SEVEN", icon: "0", name: "7", description: "" },
    EnumItem { value: Some(56), value_expr: "EVT_EIGHTKEY", identifier: "EIGHT", icon: "0", name: "8", description: "" },
    EnumItem { value: Some(57), value_expr: "EVT_NINEKEY", identifier: "NINE", icon: "0", name: "9", description: "" },
    EnumItem { value: Some(212), value_expr: "EVT_LEFTCTRLKEY", identifier: "LEFT_CTRL", icon: "0", name: "Left Ctrl", description: "CtrlL" },
    EnumItem { value: Some(213), value_expr: "EVT_LEFTALTKEY", identifier: "LEFT_ALT", icon: "0", name: "Left Alt", description: "AltL" },
    EnumItem { value: Some(217), value_expr: "EVT_LEFTSHIFTKEY", identifier: "LEFT_SHIFT", icon: "0", name: "Left Shift", description: "ShiftL" },
    EnumItem { value: Some(214), value_expr: "EVT_RIGHTALTKEY", identifier: "RIGHT_ALT", icon: "0", name: "Right Alt", description: "AltR" },
    EnumItem { value: Some(215), value_expr: "EVT_RIGHTCTRLKEY", identifier: "RIGHT_CTRL", icon: "0", name: "Right Ctrl", description: "CtrlR" },
    EnumItem { value: Some(216), value_expr: "EVT_RIGHTSHIFTKEY", identifier: "RIGHT_SHIFT", icon: "0", name: "Right Shift", description: "ShiftR" },
    EnumItem { value: Some(172), value_expr: "EVT_OSKEY", identifier: "OSKEY", icon: "0", name: "OS Key", description: "Cmd" },
    EnumItem { value: Some(179), value_expr: "EVT_HYPER", identifier: "HYPER", icon: "0", name: "Hyper", description: "Hyp" },
    EnumItem { value: Some(178), value_expr: "EVT_APPKEY", identifier: "APP", icon: "0", name: "Application", description: "App" },
    EnumItem { value: Some(173), value_expr: "EVT_GRLESSKEY", identifier: "GRLESS", icon: "0", name: "Grless", description: "" },
    EnumItem { value: Some(218), value_expr: "EVT_ESCKEY", identifier: "ESC", icon: "0", name: "Esc", description: "" },
    EnumItem { value: Some(219), value_expr: "EVT_TABKEY", identifier: "TAB", icon: "0", name: "Tab", description: "" },
    EnumItem { value: Some(220), value_expr: "EVT_RETKEY", identifier: "RET", icon: "0", name: "Return", description: "Enter" },
    EnumItem { value: Some(221), value_expr: "EVT_SPACEKEY", identifier: "SPACE", icon: "0", name: "Space Bar", description: "Spacebar" },
    EnumItem { value: Some(222), value_expr: "EVT_LINEFEEDKEY", identifier: "LINE_FEED", icon: "0", name: "Line Feed", description: "" },
    EnumItem { value: Some(223), value_expr: "EVT_BACKSPACEKEY", identifier: "BACK_SPACE", icon: "0", name: "Backspace", description: "BkSpace" },
    EnumItem { value: Some(224), value_expr: "EVT_DELKEY", identifier: "DEL", icon: "0", name: "Delete", description: "Del" },
    EnumItem { value: Some(225), value_expr: "EVT_SEMICOLONKEY", identifier: "SEMI_COLON", icon: "0", name: ";", description: "" },
    EnumItem { value: Some(226), value_expr: "EVT_PERIODKEY", identifier: "PERIOD", icon: "0", name: ".", description: "" },
    EnumItem { value: Some(227), value_expr: "EVT_COMMAKEY", identifier: "COMMA", icon: "0", name: ",", description: "" },
    EnumItem { value: Some(228), value_expr: "EVT_QUOTEKEY", identifier: "QUOTE", icon: "0", name: "\"", description: "" },
    EnumItem { value: Some(229), value_expr: "EVT_ACCENTGRAVEKEY", identifier: "ACCENT_GRAVE", icon: "0", name: "`", description: "" },
    EnumItem { value: Some(230), value_expr: "EVT_MINUSKEY", identifier: "MINUS", icon: "0", name: "-", description: "" },
    EnumItem { value: Some(231), value_expr: "EVT_PLUSKEY", identifier: "PLUS", icon: "0", name: "+", description: "" },
    EnumItem { value: Some(232), value_expr: "EVT_SLASHKEY", identifier: "SLASH", icon: "0", name: "/", description: "" },
    EnumItem { value: Some(233), value_expr: "EVT_BACKSLASHKEY", identifier: "BACK_SLASH", icon: "0", name: "\\", description: "" },
    EnumItem { value: Some(234), value_expr: "EVT_EQUALKEY", identifier: "EQUAL", icon: "0", name: "=", description: "" },
    EnumItem { value: Some(235), value_expr: "EVT_LEFTBRACKETKEY", identifier: "LEFT_BRACKET", icon: "0", name: "[", description: "" },
    EnumItem { value: Some(236), value_expr: "EVT_RIGHTBRACKETKEY", identifier: "RIGHT_BRACKET", icon: "0", name: "]", description: "" },
    EnumItem { value: Some(137), value_expr: "EVT_LEFTARROWKEY", identifier: "LEFT_ARROW", icon: "0", name: "Left Arrow", description: "" },
    EnumItem { value: Some(138), value_expr: "EVT_DOWNARROWKEY", identifier: "DOWN_ARROW", icon: "0", name: "Down Arrow", description: "" },
    EnumItem { value: Some(139), value_expr: "EVT_RIGHTARROWKEY", identifier: "RIGHT_ARROW", icon: "0", name: "Right Arrow", description: "" },
    EnumItem { value: Some(140), value_expr: "EVT_UPARROWKEY", identifier: "UP_ARROW", icon: "0", name: "Up Arrow", description: "" },
    EnumItem { value: Some(152), value_expr: "EVT_PAD2", identifier: "NUMPAD_2", icon: "0", name: "Numpad 2", description: "Pad2" },
    EnumItem { value: Some(154), value_expr: "EVT_PAD4", identifier: "NUMPAD_4", icon: "0", name: "Numpad 4", description: "Pad4" },
    EnumItem { value: Some(156), value_expr: "EVT_PAD6", identifier: "NUMPAD_6", icon: "0", name: "Numpad 6", description: "Pad6" },
    EnumItem { value: Some(158), value_expr: "EVT_PAD8", identifier: "NUMPAD_8", icon: "0", name: "Numpad 8", description: "Pad8" },
    EnumItem { value: Some(151), value_expr: "EVT_PAD1", identifier: "NUMPAD_1", icon: "0", name: "Numpad 1", description: "Pad1" },
    EnumItem { value: Some(153), value_expr: "EVT_PAD3", identifier: "NUMPAD_3", icon: "0", name: "Numpad 3", description: "Pad3" },
    EnumItem { value: Some(155), value_expr: "EVT_PAD5", identifier: "NUMPAD_5", icon: "0", name: "Numpad 5", description: "Pad5" },
    EnumItem { value: Some(157), value_expr: "EVT_PAD7", identifier: "NUMPAD_7", icon: "0", name: "Numpad 7", description: "Pad7" },
    EnumItem { value: Some(9), value_expr: "EVT_PAD9", identifier: "NUMPAD_9", icon: "0", name: "Numpad 9", description: "Pad9" },
    EnumItem { value: Some(199), value_expr: "EVT_PADPERIOD", identifier: "NUMPAD_PERIOD", icon: "0", name: "Numpad .", description: "Pad." },
    EnumItem { value: Some(161), value_expr: "EVT_PADSLASHKEY", identifier: "NUMPAD_SLASH", icon: "0", name: "Numpad /", description: "Pad/" },
    EnumItem { value: Some(160), value_expr: "EVT_PADASTERKEY", identifier: "NUMPAD_ASTERIX", icon: "0", name: "Numpad *", description: "Pad*" },
    EnumItem { value: Some(150), value_expr: "EVT_PAD0", identifier: "NUMPAD_0", icon: "0", name: "Numpad 0", description: "Pad0" },
    EnumItem { value: Some(162), value_expr: "EVT_PADMINUS", identifier: "NUMPAD_MINUS", icon: "0", name: "Numpad -", description: "Pad-" },
    EnumItem { value: Some(163), value_expr: "EVT_PADENTER", identifier: "NUMPAD_ENTER", icon: "0", name: "Numpad Enter", description: "PadEnter" },
    EnumItem { value: Some(164), value_expr: "EVT_PADPLUSKEY", identifier: "NUMPAD_PLUS", icon: "0", name: "Numpad +", description: "Pad+" },
    EnumItem { value: Some(300), value_expr: "EVT_F1KEY", identifier: "F1", icon: "0", name: "F1", description: "" },
    EnumItem { value: Some(301), value_expr: "EVT_F2KEY", identifier: "F2", icon: "0", name: "F2", description: "" },
    EnumItem { value: Some(302), value_expr: "EVT_F3KEY", identifier: "F3", icon: "0", name: "F3", description: "" },
    EnumItem { value: Some(18), value_expr: "EVT_F4KEY", identifier: "F4", icon: "0", name: "F4", description: "" },
    EnumItem { value: Some(304), value_expr: "EVT_F5KEY", identifier: "F5", icon: "0", name: "F5", description: "" },
    EnumItem { value: Some(305), value_expr: "EVT_F6KEY", identifier: "F6", icon: "0", name: "F6", description: "" },
    EnumItem { value: Some(306), value_expr: "EVT_F7KEY", identifier: "F7", icon: "0", name: "F7", description: "" },
    EnumItem { value: Some(307), value_expr: "EVT_F8KEY", identifier: "F8", icon: "0", name: "F8", description: "" },
    EnumItem { value: Some(308), value_expr: "EVT_F9KEY", identifier: "F9", icon: "0", name: "F9", description: "" },
    EnumItem { value: Some(309), value_expr: "EVT_F10KEY", identifier: "F10", icon: "0", name: "F10", description: "" },
    EnumItem { value: Some(310), value_expr: "EVT_F11KEY", identifier: "F11", icon: "0", name: "F11", description: "" },
    EnumItem { value: Some(311), value_expr: "EVT_F12KEY", identifier: "F12", icon: "0", name: "F12", description: "" },
    EnumItem { value: Some(312), value_expr: "EVT_F13KEY", identifier: "F13", icon: "0", name: "F13", description: "" },
    EnumItem { value: Some(313), value_expr: "EVT_F14KEY", identifier: "F14", icon: "0", name: "F14", description: "" },
    EnumItem { value: Some(314), value_expr: "EVT_F15KEY", identifier: "F15", icon: "0", name: "F15", description: "" },
    EnumItem { value: Some(315), value_expr: "EVT_F16KEY", identifier: "F16", icon: "0", name: "F16", description: "" },
    EnumItem { value: Some(316), value_expr: "EVT_F17KEY", identifier: "F17", icon: "0", name: "F17", description: "" },
    EnumItem { value: Some(317), value_expr: "EVT_F18KEY", identifier: "F18", icon: "0", name: "F18", description: "" },
    EnumItem { value: Some(318), value_expr: "EVT_F19KEY", identifier: "F19", icon: "0", name: "F19", description: "" },
    EnumItem { value: Some(19), value_expr: "EVT_F20KEY", identifier: "F20", icon: "0", name: "F20", description: "" },
    EnumItem { value: Some(320), value_expr: "EVT_F21KEY", identifier: "F21", icon: "0", name: "F21", description: "" },
    EnumItem { value: Some(321), value_expr: "EVT_F22KEY", identifier: "F22", icon: "0", name: "F22", description: "" },
    EnumItem { value: Some(322), value_expr: "EVT_F23KEY", identifier: "F23", icon: "0", name: "F23", description: "" },
    EnumItem { value: Some(323), value_expr: "EVT_F24KEY", identifier: "F24", icon: "0", name: "F24", description: "" },
    EnumItem { value: Some(165), value_expr: "EVT_PAUSEKEY", identifier: "PAUSE", icon: "0", name: "Pause", description: "" },
    EnumItem { value: Some(166), value_expr: "EVT_INSERTKEY", identifier: "INSERT", icon: "0", name: "Insert", description: "Ins" },
    EnumItem { value: Some(167), value_expr: "EVT_HOMEKEY", identifier: "HOME", icon: "0", name: "Home", description: "" },
    EnumItem { value: Some(168), value_expr: "EVT_PAGEUPKEY", identifier: "PAGE_UP", icon: "0", name: "Page Up", description: "PgUp" },
    EnumItem { value: Some(169), value_expr: "EVT_PAGEDOWNKEY", identifier: "PAGE_DOWN", icon: "0", name: "Page Down", description: "PgDown" },
    EnumItem { value: Some(170), value_expr: "EVT_ENDKEY", identifier: "END", icon: "0", name: "End", description: "" },
    EnumItem { value: Some(174), value_expr: "EVT_MEDIAPLAY", identifier: "MEDIA_PLAY", icon: "0", name: "Media Play/Pause", description: "" },
    EnumItem { value: Some(175), value_expr: "EVT_MEDIASTOP", identifier: "MEDIA_STOP", icon: "0", name: "Media Stop", description: "" },
    EnumItem { value: Some(176), value_expr: "EVT_MEDIAFIRST", identifier: "MEDIA_FIRST", icon: "0", name: "Media First", description: "" },
    EnumItem { value: Some(177), value_expr: "EVT_MEDIALAST", identifier: "MEDIA_LAST", icon: "0", name: "Media Last", description: "" },
    EnumItem { value: Some(-2), value_expr: "KM_TEXTINPUT", identifier: "TEXTINPUT", icon: "0", name: "Text Input", description: "TxtIn" },
    EnumItem { value: Some(260), value_expr: "WINDEACTIVATE", identifier: "WINDOW_DEACTIVATE", icon: "0", name: "Window Deactivate", description: "" },
    EnumItem { value: Some(272), value_expr: "TIMER", identifier: "TIMER", icon: "0", name: "Timer", description: "Tmr" },
    EnumItem { value: Some(273), value_expr: "TIMER0", identifier: "TIMER0", icon: "0", name: "Timer 0", description: "Tmr0" },
    EnumItem { value: Some(274), value_expr: "TIMER1", identifier: "TIMER1", icon: "0", name: "Timer 1", description: "Tmr1" },
    EnumItem { value: Some(275), value_expr: "TIMER2", identifier: "TIMER2", icon: "0", name: "Timer 2", description: "Tmr2" },
    EnumItem { value: Some(276), value_expr: "TIMERJOBS", identifier: "TIMER_JOBS", icon: "0", name: "Timer Jobs", description: "TmrJob" },
    EnumItem { value: Some(277), value_expr: "TIMERAUTOSAVE", identifier: "TIMER_AUTOSAVE", icon: "0", name: "Timer Autosave", description: "TmrSave" },
    EnumItem { value: Some(278), value_expr: "TIMERREPORT", identifier: "TIMER_REPORT", icon: "0", name: "Timer Report", description: "TmrReport" },
    EnumItem { value: Some(279), value_expr: "TIMERREGION", identifier: "TIMERREGION", icon: "0", name: "Timer Region", description: "TmrReg" },
    EnumItem { value: Some(400), value_expr: "NDOF_MOTION", identifier: "NDOF_MOTION", icon: "0", name: "NDOF Motion", description: "NdofMov" },
    EnumItem { value: Some(401), value_expr: "NDOF_BUTTON_MENU", identifier: "NDOF_BUTTON_MENU", icon: "0", name: "NDOF Menu", description: "NdofMenu" },
    EnumItem { value: Some(402), value_expr: "NDOF_BUTTON_FIT", identifier: "NDOF_BUTTON_FIT", icon: "0", name: "NDOF Fit", description: "NdofFit" },
    EnumItem { value: Some(403), value_expr: "NDOF_BUTTON_TOP", identifier: "NDOF_BUTTON_TOP", icon: "0", name: "NDOF Top", description: "" },
    EnumItem { value: Some(404), value_expr: "NDOF_BUTTON_BOTTOM", identifier: "NDOF_BUTTON_BOTTOM", icon: "0", name: "NDOF Bottom", description: "" },
    EnumItem { value: Some(405), value_expr: "NDOF_BUTTON_LEFT", identifier: "NDOF_BUTTON_LEFT", icon: "0", name: "NDOF Left", description: "" },
    EnumItem { value: Some(406), value_expr: "NDOF_BUTTON_RIGHT", identifier: "NDOF_BUTTON_RIGHT", icon: "0", name: "NDOF Right", description: "" },
    EnumItem { value: Some(407), value_expr: "NDOF_BUTTON_FRONT", identifier: "NDOF_BUTTON_FRONT", icon: "0", name: "NDOF Front", description: "NdofFront" },
    EnumItem { value: Some(408), value_expr: "NDOF_BUTTON_BACK", identifier: "NDOF_BUTTON_BACK", icon: "0", name: "NDOF Back", description: "NdofBack" },
    EnumItem { value: Some(409), value_expr: "NDOF_BUTTON_ISO1", identifier: "NDOF_BUTTON_ISO1", icon: "0", name: "NDOF Isometric 1", description: "NdofIso1" },
    EnumItem { value: Some(410), value_expr: "NDOF_BUTTON_ISO2", identifier: "NDOF_BUTTON_ISO2", icon: "0", name: "NDOF Isometric 2", description: "NdofIso2" },
    EnumItem { value: Some(411), value_expr: "NDOF_BUTTON_ROLL_CW", identifier: "NDOF_BUTTON_ROLL_CW", icon: "0", name: "NDOF Roll CW", description: "NdofRCW" },
    EnumItem { value: Some(412), value_expr: "NDOF_BUTTON_ROLL_CCW", identifier: "NDOF_BUTTON_ROLL_CCW", icon: "0", name: "NDOF Roll CCW", description: "NdofRCCW" },
    EnumItem { value: Some(413), value_expr: "NDOF_BUTTON_SPIN_CW", identifier: "NDOF_BUTTON_SPIN_CW", icon: "0", name: "NDOF Spin CW", description: "NdofSCW" },
    EnumItem { value: Some(414), value_expr: "NDOF_BUTTON_SPIN_CCW", identifier: "NDOF_BUTTON_SPIN_CCW", icon: "0", name: "NDOF Spin CCW", description: "NdofSCCW" },
    EnumItem { value: Some(25), value_expr: "NDOF_BUTTON_TILT_CW", identifier: "NDOF_BUTTON_TILT_CW", icon: "0", name: "NDOF Tilt CW", description: "NdofTCW" },
    EnumItem { value: Some(416), value_expr: "NDOF_BUTTON_TILT_CCW", identifier: "NDOF_BUTTON_TILT_CCW", icon: "0", name: "NDOF Tilt CCW", description: "NdofTCCW" },
    EnumItem { value: Some(417), value_expr: "NDOF_BUTTON_ROTATE", identifier: "NDOF_BUTTON_ROTATE", icon: "0", name: "NDOF Rotate", description: "NdofRot" },
    EnumItem { value: Some(418), value_expr: "NDOF_BUTTON_PANZOOM", identifier: "NDOF_BUTTON_PANZOOM", icon: "0", name: "NDOF Pan/Zoom", description: "NdofPanZoom" },
    EnumItem { value: Some(419), value_expr: "NDOF_BUTTON_DOMINANT", identifier: "NDOF_BUTTON_DOMINANT", icon: "0", name: "NDOF Dominant", description: "NdofDom" },
    EnumItem { value: Some(420), value_expr: "NDOF_BUTTON_PLUS", identifier: "NDOF_BUTTON_PLUS", icon: "0", name: "NDOF Plus", description: "Ndof+" },
    EnumItem { value: Some(421), value_expr: "NDOF_BUTTON_MINUS", identifier: "NDOF_BUTTON_MINUS", icon: "0", name: "NDOF Minus", description: "Ndof-" },
    EnumItem { value: Some(422), value_expr: "NDOF_BUTTON_V1", identifier: "NDOF_BUTTON_V1", icon: "0", name: "NDOF View 1", description: "NdofView1" },
    EnumItem { value: Some(423), value_expr: "NDOF_BUTTON_V2", identifier: "NDOF_BUTTON_V2", icon: "0", name: "NDOF View 2", description: "NdofView2" },
    EnumItem { value: Some(424), value_expr: "NDOF_BUTTON_V3", identifier: "NDOF_BUTTON_V3", icon: "0", name: "NDOF View 3", description: "NdofView3" },
    EnumItem { value: Some(446), value_expr: "NDOF_BUTTON_SAVE_V1", identifier: "NDOF_BUTTON_SAVE_V1", icon: "0", name: "NDOF Save View 1", description: "NdofSaveView1" },
    EnumItem { value: Some(447), value_expr: "NDOF_BUTTON_SAVE_V2", identifier: "NDOF_BUTTON_SAVE_V2", icon: "0", name: "NDOF Save View 2", description: "NdofSaveView2" },
    EnumItem { value: Some(448), value_expr: "NDOF_BUTTON_SAVE_V3", identifier: "NDOF_BUTTON_SAVE_V3", icon: "0", name: "NDOF Save View 3", description: "NdofSaveView3" },
    EnumItem { value: Some(426), value_expr: "NDOF_BUTTON_1", identifier: "NDOF_BUTTON_1", icon: "0", name: "NDOF Button 1", description: "NdofB1" },
    EnumItem { value: Some(427), value_expr: "NDOF_BUTTON_2", identifier: "NDOF_BUTTON_2", icon: "0", name: "NDOF Button 2", description: "NdofB2" },
    EnumItem { value: Some(428), value_expr: "NDOF_BUTTON_3", identifier: "NDOF_BUTTON_3", icon: "0", name: "NDOF Button 3", description: "NdofB3" },
    EnumItem { value: Some(429), value_expr: "NDOF_BUTTON_4", identifier: "NDOF_BUTTON_4", icon: "0", name: "NDOF Button 4", description: "NdofB4" },
    EnumItem { value: Some(430), value_expr: "NDOF_BUTTON_5", identifier: "NDOF_BUTTON_5", icon: "0", name: "NDOF Button 5", description: "NdofB5" },
    EnumItem { value: Some(431), value_expr: "NDOF_BUTTON_6", identifier: "NDOF_BUTTON_6", icon: "0", name: "NDOF Button 6", description: "NdofB6" },
    EnumItem { value: Some(432), value_expr: "NDOF_BUTTON_7", identifier: "NDOF_BUTTON_7", icon: "0", name: "NDOF Button 7", description: "NdofB7" },
    EnumItem { value: Some(433), value_expr: "NDOF_BUTTON_8", identifier: "NDOF_BUTTON_8", icon: "0", name: "NDOF Button 8", description: "NdofB8" },
    EnumItem { value: Some(434), value_expr: "NDOF_BUTTON_9", identifier: "NDOF_BUTTON_9", icon: "0", name: "NDOF Button 9", description: "NdofB9" },
    EnumItem { value: Some(435), value_expr: "NDOF_BUTTON_10", identifier: "NDOF_BUTTON_10", icon: "0", name: "NDOF Button 10", description: "NdofB10" },
    EnumItem { value: Some(436), value_expr: "NDOF_BUTTON_11", identifier: "NDOF_BUTTON_11", icon: "0", name: "NDOF Button 11", description: "NdofB11" },
    EnumItem { value: Some(437), value_expr: "NDOF_BUTTON_12", identifier: "NDOF_BUTTON_12", icon: "0", name: "NDOF Button 12", description: "NdofB12" },
    EnumItem { value: Some(20480), value_expr: "EVT_ACTIONZONE_AREA", identifier: "ACTIONZONE_AREA", icon: "0", name: "ActionZone Area", description: "AZone Area" },
    EnumItem { value: Some(20481), value_expr: "EVT_ACTIONZONE_REGION", identifier: "ACTIONZONE_REGION", icon: "0", name: "ActionZone Region", description: "AZone Region" },
    EnumItem { value: Some(20482), value_expr: "EVT_ACTIONZONE_REGION_QUAD", identifier: "ACTIONZONE_REGION_QUAD", icon: "0", name: "ActionZone Quad", description: "AZone Quad" },
    EnumItem { value: Some(20497), value_expr: "EVT_ACTIONZONE_FULLSCREEN", identifier: "ACTIONZONE_FULLSCREEN", icon: "0", name: "ActionZone Fullscreen", description: "AZone FullScr" },
    EnumItem { value: Some(20528), value_expr: "EVT_XR_ACTION", identifier: "XR_ACTION", icon: "0", name: "XR Action", description: "" },
];

/// Enum items from `rna_enum_event_value_items_data` (value resolved from DNA/RNA headers where possible).
pub static ENUM_RNA_ENUM_EVENT_VALUE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(-1), value_expr: "KM_ANY", identifier: "ANY", icon: "0", name: "Any", description: "" },
    EnumItem { value: Some(1), value_expr: "KM_PRESS", identifier: "PRESS", icon: "0", name: "Press", description: "" },
    EnumItem { value: Some(2), value_expr: "KM_RELEASE", identifier: "RELEASE", icon: "0", name: "Release", description: "" },
    EnumItem { value: Some(3), value_expr: "KM_CLICK", identifier: "CLICK", icon: "0", name: "Click", description: "" },
    EnumItem { value: Some(4), value_expr: "KM_DBL_CLICK", identifier: "DOUBLE_CLICK", icon: "0", name: "Double Click", description: "" },
    EnumItem { value: Some(5), value_expr: "KM_PRESS_DRAG", identifier: "CLICK_DRAG", icon: "0", name: "Drag", description: "" },
    EnumItem { value: Some(0), value_expr: "KM_NOTHING", identifier: "NOTHING", icon: "0", name: "Nothing", description: "" },
];

/// Enum items from `rna_enum_event_direction_items_data` (value resolved from DNA/RNA headers where possible).
pub static ENUM_RNA_ENUM_EVENT_DIRECTION_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(-1), value_expr: "KM_ANY", identifier: "ANY", icon: "0", name: "Any", description: "" },
    EnumItem { value: Some(1), value_expr: "KM_DIRECTION_N", identifier: "NORTH", icon: "0", name: "North", description: "" },
    EnumItem { value: Some(2), value_expr: "KM_DIRECTION_NE", identifier: "NORTH_EAST", icon: "0", name: "North-East", description: "" },
    EnumItem { value: Some(3), value_expr: "KM_DIRECTION_E", identifier: "EAST", icon: "0", name: "East", description: "" },
    EnumItem { value: Some(4), value_expr: "KM_DIRECTION_SE", identifier: "SOUTH_EAST", icon: "0", name: "South-East", description: "" },
    EnumItem { value: Some(5), value_expr: "KM_DIRECTION_S", identifier: "SOUTH", icon: "0", name: "South", description: "" },
    EnumItem { value: Some(6), value_expr: "KM_DIRECTION_SW", identifier: "SOUTH_WEST", icon: "0", name: "South-West", description: "" },
    EnumItem { value: Some(7), value_expr: "KM_DIRECTION_W", identifier: "WEST", icon: "0", name: "West", description: "" },
    EnumItem { value: Some(8), value_expr: "KM_DIRECTION_NW", identifier: "NORTH_WEST", icon: "0", name: "North-West", description: "" },
];

/// Enum items from `rna_enum_ndof_motion_progress_items` (value resolved from DNA/RNA headers where possible).
pub static ENUM_RNA_ENUM_NDOF_MOTION_PROGRESS_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(1), value_expr: "P_STARTING", identifier: "STARTING", icon: "0", name: "Starting", description: "" },
    EnumItem { value: Some(2), value_expr: "P_IN_PROGRESS", identifier: "IN_PROGRESS", icon: "0", name: "In progress", description: "" },
    EnumItem { value: Some(3), value_expr: "P_FINISHING", identifier: "FINISHING", icon: "0", name: "Finishing", description: "" },
];

/// Enum items from `rna_enum_keymap_propvalue_items_data` (value resolved from DNA/RNA headers where possible).
pub static ENUM_RNA_ENUM_KEYMAP_PROPVALUE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "0", identifier: "NONE", icon: "0", name: "", description: "" },
];

/// Enum items from `rna_enum_event_type_mask_items_data` (value resolved from DNA/RNA headers where possible).
pub static ENUM_RNA_ENUM_EVENT_TYPE_MASK_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(1), value_expr: "EVT_TYPE_MASK_KEYBOARD_MODIFIER", identifier: "KEYBOARD_MODIFIER", icon: "0", name: "Keyboard Modifier", description: "" },
    EnumItem { value: Some(2), value_expr: "EVT_TYPE_MASK_KEYBOARD", identifier: "KEYBOARD", icon: "0", name: "Keyboard", description: "" },
    EnumItem { value: Some(4), value_expr: "EVT_TYPE_MASK_MOUSE_WHEEL", identifier: "MOUSE_WHEEL", icon: "0", name: "Mouse Wheel", description: "" },
    EnumItem { value: Some(8), value_expr: "EVT_TYPE_MASK_MOUSE_GESTURE", identifier: "MOUSE_GESTURE", icon: "0", name: "Mouse Gesture", description: "" },
    EnumItem { value: Some(16), value_expr: "EVT_TYPE_MASK_MOUSE_BUTTON", identifier: "MOUSE_BUTTON", icon: "0", name: "Mouse Button", description: "" },
    EnumItem { value: Some(32), value_expr: "EVT_TYPE_MASK_MOUSE", identifier: "MOUSE", icon: "0", name: "Mouse", description: "" },
    EnumItem { value: Some(64), value_expr: "EVT_TYPE_MASK_NDOF", identifier: "NDOF", icon: "0", name: "NDOF", description: "" },
    EnumItem { value: Some(128), value_expr: "EVT_TYPE_MASK_ACTIONZONE", identifier: "ACTIONZONE", icon: "0", name: "Action Zone", description: "" },
];

/// Enum items from `rna_enum_operator_type_flag_items_data` (value resolved from DNA/RNA headers where possible).
pub static ENUM_RNA_ENUM_OPERATOR_TYPE_FLAG_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(1), value_expr: "OPTYPE_REGISTER", identifier: "REGISTER", icon: "0", name: "Register", description: "Display in the info window and support the redo toolbar panel" },
    EnumItem { value: Some(2), value_expr: "OPTYPE_UNDO", identifier: "UNDO", icon: "0", name: "Undo", description: "Push an undo event when the operator returns `FINISHED` (needed for operator redo, mandatory if the operator modifies Blender data)" },
    EnumItem { value: Some(1024), value_expr: "OPTYPE_UNDO_GROUPED", identifier: "UNDO_GROUPED", icon: "0", name: "Grouped Undo", description: "Push a single undo event for repeated instances of this operator" },
    EnumItem { value: Some(4), value_expr: "OPTYPE_BLOCKING", identifier: "BLOCKING", icon: "0", name: "Blocking", description: "Block anything else from using the cursor" },
    EnumItem { value: Some(8), value_expr: "OPTYPE_MACRO", identifier: "MACRO", icon: "0", name: "Macro", description: "Use to check if an operator is a macro" },
    EnumItem { value: Some(16), value_expr: "OPTYPE_GRAB_CURSOR_XY", identifier: "GRAB_CURSOR", icon: "0", name: "Grab Pointer", description: "Use so the operator grabs the mouse focus, enables wrapping when continuous grab is enabled" },
    EnumItem { value: Some(32), value_expr: "OPTYPE_GRAB_CURSOR_X", identifier: "GRAB_CURSOR_X", icon: "0", name: "Grab Pointer X", description: "Grab, only warping the X axis" },
    EnumItem { value: Some(64), value_expr: "OPTYPE_GRAB_CURSOR_Y", identifier: "GRAB_CURSOR_Y", icon: "0", name: "Grab Pointer Y", description: "Grab, only warping the Y axis" },
    EnumItem { value: Some(2048), value_expr: "OPTYPE_DEPENDS_ON_CURSOR", identifier: "DEPENDS_ON_CURSOR", icon: "0", name: "Depends on Cursor", description: "The initial cursor location is used, when running from a menus or buttons the user is prompted to place the cursor before beginning the operation" },
    EnumItem { value: Some(128), value_expr: "OPTYPE_PRESET", identifier: "PRESET", icon: "0", name: "Preset", description: "Display a preset button with the operators settings" },
    EnumItem { value: Some(256), value_expr: "OPTYPE_INTERNAL", identifier: "INTERNAL", icon: "0", name: "Internal", description: "Removes the operator from search results" },
    EnumItem { value: Some(4096), value_expr: "OPTYPE_MODAL_PRIORITY", identifier: "MODAL_PRIORITY", icon: "0", name: "Modal Priority", description: "Handle events before other modal operators without this option. Use with caution, do not modify data that other modal operators assume is unchanged during their operation." },
];

/// Enum items from `rna_enum_operator_return_items_data` (value resolved from DNA/RNA headers where possible).
pub static ENUM_RNA_ENUM_OPERATOR_RETURN_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(1), value_expr: "OPERATOR_RUNNING_MODAL", identifier: "RUNNING_MODAL", icon: "0", name: "Running Modal", description: "Keep the operator running with blender" },
    EnumItem { value: Some(2), value_expr: "OPERATOR_CANCELLED", identifier: "CANCELLED", icon: "0", name: "Cancelled", description: "The operator exited without doing anything, so no undo entry should be pushed" },
    EnumItem { value: Some(4), value_expr: "OPERATOR_FINISHED", identifier: "FINISHED", icon: "0", name: "Finished", description: "The operator exited after completing its action" },
    EnumItem { value: Some(8), value_expr: "OPERATOR_PASS_THROUGH", identifier: "PASS_THROUGH", icon: "0", name: "Pass Through", description: "Do nothing and pass the event on" },
    EnumItem { value: Some(32), value_expr: "OPERATOR_INTERFACE", identifier: "INTERFACE", icon: "0", name: "Interface", description: "Handled but not executed (popup menus)" },
];

/// Enum items from `rna_enum_operator_property_tag_items_data` (value resolved from DNA/RNA headers where possible).
pub static ENUM_RNA_ENUM_OPERATOR_PROPERTY_TAG_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(1), value_expr: "OP_PROP_TAG_ADVANCED", identifier: "ADVANCED", icon: "0", name: "Advanced", description: "The property is advanced so UI is suggested to hide it" },
];

/// Enum items from `rna_enum_wm_report_items_data` (value resolved from DNA/RNA headers where possible).
pub static ENUM_RNA_ENUM_WM_REPORT_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(1), value_expr: "RPT_DEBUG", identifier: "DEBUG", icon: "0", name: "Debug", description: "" },
    EnumItem { value: Some(2), value_expr: "RPT_INFO", identifier: "INFO", icon: "0", name: "Info", description: "" },
    EnumItem { value: Some(4), value_expr: "RPT_OPERATOR", identifier: "OPERATOR", icon: "0", name: "Operator", description: "" },
    EnumItem { value: Some(8), value_expr: "RPT_PROPERTY", identifier: "PROPERTY", icon: "0", name: "Property", description: "" },
    EnumItem { value: Some(16), value_expr: "RPT_WARNING", identifier: "WARNING", icon: "0", name: "Warning", description: "" },
    EnumItem { value: Some(32), value_expr: "RPT_ERROR", identifier: "ERROR", icon: "0", name: "Error", description: "" },
    EnumItem { value: Some(64), value_expr: "RPT_ERROR_INVALID_INPUT", identifier: "ERROR_INVALID_INPUT", icon: "0", name: "Invalid Input", description: "" },
    EnumItem { value: Some(128), value_expr: "RPT_ERROR_INVALID_CONTEXT", identifier: "ERROR_INVALID_CONTEXT", icon: "0", name: "Invalid Context", description: "" },
    EnumItem { value: Some(256), value_expr: "RPT_ERROR_OUT_OF_MEMORY", identifier: "ERROR_OUT_OF_MEMORY", icon: "0", name: "Out of Memory", description: "" },
];

/// Enum items from `map_type_items` (value resolved from DNA/RNA headers where possible).
pub static ENUM_MAP_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "KMI_TYPE_KEYBOARD", identifier: "KEYBOARD", icon: "0", name: "Keyboard", description: "" },
    EnumItem { value: Some(1), value_expr: "KMI_TYPE_MOUSE", identifier: "MOUSE", icon: "0", name: "Mouse", description: "" },
    EnumItem { value: Some(5), value_expr: "KMI_TYPE_NDOF", identifier: "NDOF", icon: "0", name: "NDOF", description: "" },
    EnumItem { value: Some(3), value_expr: "KMI_TYPE_TEXTINPUT", identifier: "TEXTINPUT", icon: "0", name: "Text Input", description: "" },
    EnumItem { value: Some(4), value_expr: "KMI_TYPE_TIMER", identifier: "TIMER", icon: "0", name: "Timer", description: "" },
];

// ---------------------------------------------------------------------------
// Runtime behaviour over local window-manager stand-ins: operator/event/
// window/keymap accessors and class-registration validation. Python class
// callbacks, the real event system and UI layout belong to later phases;
// callback slots, ordering and validation rules are modelled here.
// ---------------------------------------------------------------------------

/// Event values and modifier fields (WM_types.hh).
pub const KM_ANY: i32 = -1;
pub const KM_NOTHING: i32 = 0;
pub const KM_PRESS: i32 = 1;
pub const KM_RELEASE: i32 = 2;
pub const KM_TEXTINPUT: i32 = -2;

/// Keymap-item map types (DNA_windowmanager_types.h).
pub const KMI_TYPE_KEYBOARD: i32 = 0;
pub const KMI_TYPE_MOUSE: i32 = 1;
pub const KMI_TYPE_TEXTINPUT: i32 = 3;
pub const KMI_TYPE_TIMER: i32 = 4;
pub const KMI_TYPE_NDOF: i32 = 5;

/// Event types used by the map-type setter (wm_event_types.hh).
pub const EVT_AKEY: i32 = 0x0061;
pub const LEFTMOUSE: i32 = 0x0001;
pub const TIMER: i32 = 0x0110;
pub const NDOF_MOTION: i32 = 0x0190;
pub const EVT_ESCKEY: i32 = 0x00da;
pub const EVT_LEFTCTRLKEY: i32 = 0x00d4;
pub const EVT_LEFTSHIFTKEY: i32 = 0x00d9;
pub const EVT_OSKEY: i32 = 0x00ac;
pub const EVT_HYPER: i32 = 0x00b3;
pub const EVT_KEYBOARD_MIN: i32 = 0x0020;
pub const EVT_KEYBOARD_MAX: i32 = 0x00ff;
pub const EVT_F1KEY: i32 = 0x012c;
pub const EVT_F24KEY: i32 = 0x0143;

/// Event flag bits.
pub const WM_EVENT_IS_REPEAT: i32 = 1 << 1;
pub const WM_EVENT_IS_CONSECUTIVE: i32 = 1 << 2;

/// Operator runtime flag bits (`OperatorOptions`, DNA_windowmanager_types.h
/// `eOperatorFlag` values are verified against the header in tests via the
/// property definitions; the bits used here mirror `wmOperator.flag`).
pub const OP_IS_MODAL_GRAB_CURSOR: i32 = 1 << 3;
pub const OP_IS_INVOKE: i32 = 1 << 0;
pub const OP_IS_REPEAT: i32 = 1 << 1;
pub const OP_IS_REPEAT_LAST: i32 = 1 << 2;
pub const OP_IS_MODAL_CURSOR_REGION: i32 = 1 << 4;

pub const OP_MAX_TYPENAME: usize = 64;
pub const MAX_NAME: usize = 64;

/// Callback slots a registered operator class may provide, in probe order.
pub const OPERATOR_CALLBACKS: [&str; 8] = [
    "poll", "execute", "check", "invoke", "modal", "draw", "cancel", "description",
];
/// Callback slots a registered macro operator class may provide.
pub const MACRO_CALLBACKS: [&str; 2] = ["poll", "draw"];

pub fn is_keyboard(event_type: i32) -> bool {
    (EVT_KEYBOARD_MIN..=EVT_KEYBOARD_MAX).contains(&event_type)
        || (EVT_F1KEY..=EVT_F24KEY).contains(&event_type)
}
pub fn is_key_modifier(event_type: i32) -> bool {
    (EVT_LEFTCTRLKEY..=EVT_LEFTSHIFTKEY).contains(&event_type)
        || event_type == EVT_OSKEY
        || event_type == EVT_HYPER
}

/// `mesh.move` -> `MESH_OT_move`.
pub fn operator_bl_idname(py_idname: &str) -> String {
    match py_idname.split_once('.') {
        Some((module, name)) => format!("{}_OT_{}", module.to_ascii_uppercase(), name),
        None => py_idname.to_string(),
    }
}
/// `MESH_OT_move` -> `mesh.move`.
pub fn operator_py_idname(bl_idname: &str) -> String {
    match bl_idname.split_once("_OT_") {
        Some((module, name)) => format!("{}.{}", module.to_ascii_lowercase(), name),
        None => bl_idname.to_string(),
    }
}

/// An operator type as registration and the accessors see it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OperatorType {
    pub idname: String,
    pub name: String,
    pub description: Option<String>,
    pub translation_context: Option<String>,
    pub undo_group: Option<String>,
    pub flag: i32,
    pub cursor_pending: i32,
    pub rna_struct: Option<String>,
    pub builtin: bool,
    pub callbacks: Vec<&'static str>,
}

/// Local stand-in for `wmOperator`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Operator {
    pub type_idname: String,
    pub type_name: String,
    pub type_rna_struct: Option<String>,
    pub properties_id: Option<u64>,
    pub reports: Vec<Report>,
    pub has_layout: bool,
    pub flag: i32,
    pub macros: Vec<String>,
}

impl Operator {
    pub fn name(&self) -> &str {
        &self.type_name
    }
    pub fn name_length(&self) -> usize {
        self.type_name.len()
    }
    pub fn has_reports(&self) -> bool {
        !self.reports.is_empty()
    }
    pub fn refine(&self) -> &str {
        self.type_rna_struct.as_deref().unwrap_or("Operator")
    }
    pub fn macro_refine(&self) -> &str {
        self.type_rna_struct.as_deref().unwrap_or("Macro")
    }
    // OperatorOptions view over the same flag word.
    pub fn is_grab_cursor(&self) -> bool {
        self.flag & OP_IS_MODAL_GRAB_CURSOR != 0
    }
    pub fn is_invoke(&self) -> bool {
        self.flag & OP_IS_INVOKE != 0
    }
    pub fn is_repeat(&self) -> bool {
        self.flag & OP_IS_REPEAT != 0
    }
    pub fn is_repeat_last(&self) -> bool {
        self.flag & OP_IS_REPEAT_LAST != 0
    }
    pub fn use_cursor_region(&self) -> bool {
        self.flag & OP_IS_MODAL_CURSOR_REGION != 0
    }
    pub fn set_use_cursor_region(&mut self, value: bool) {
        set_flag_from_test(&mut self.flag, value, OP_IS_MODAL_CURSOR_REGION);
    }
}

/// Find the operator owning a properties group, searching the operator
/// stack from the most recent backwards.
pub fn find_operator_by_properties<'a>(
    operators: &'a [Operator],
    properties_id: u64,
) -> Option<&'a Operator> {
    operators
        .iter()
        .rev()
        .find(|op| op.properties_id == Some(properties_id))
}

/// `bl_*` string setters on an operator type: only writable while empty
/// (during registration), truncated to the field's buffer size.
pub fn set_operator_type_string(
    slot: &mut String,
    value: &str,
    max_bytes: usize,
    attr: &str,
) -> Result<(), String> {
    if slot.is_empty() {
        *slot = truncate_utf8(value, max_bytes);
        Ok(())
    } else {
        Err(format!("setting the bl_{attr} on a non-builtin operator"))
    }
}

/// Local stand-in for `wmEvent` fields the getters read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Event {
    pub event_type: i32,
    pub value: i32,
    pub flag: i32,
    pub utf8_buf: String,
    pub tablet_pressure: Option<f32>,
    pub tablet_tilt: [f32; 2],
    /// Custom-data kind: 2 timer, 3 drag-drop, 4 NDOF motion, 5 XR.
    pub custom: i32,
    pub ndof: Option<NdofMotion>,
    pub has_xr_data: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct NdofMotion {
    pub translation: [f32; 3],
    pub rotation: [f32; 3],
    pub time_delta: f32,
    pub progress: i32,
}

impl Event {
    /// ASCII form of the first unicode character, when it has one.
    pub fn ascii(&self) -> String {
        match self.utf8_buf.chars().next() {
            Some(ch) if ch.is_ascii() => ch.to_string(),
            _ => String::new(),
        }
    }
    pub fn ascii_length(&self) -> usize {
        self.ascii().len()
    }
    /// First unicode character of the buffer, when valid.
    pub fn unicode(&self) -> String {
        self.utf8_buf
            .chars()
            .next()
            .map(|ch| ch.to_string())
            .unwrap_or_default()
    }
    pub fn unicode_length(&self) -> usize {
        self.unicode().len()
    }
    pub fn is_repeat(&self) -> bool {
        self.flag & WM_EVENT_IS_REPEAT != 0
    }
    pub fn is_consecutive(&self) -> bool {
        self.flag & WM_EVENT_IS_CONSECUTIVE != 0
    }
    pub fn pressure(&self) -> f32 {
        self.tablet_pressure.unwrap_or(0.0)
    }
    pub fn is_tablet(&self) -> bool {
        self.tablet_pressure.is_some()
    }
    pub fn tilt(&self) -> [f32; 2] {
        self.tablet_tilt
    }
    /// NDOF motion data, only present for NDOF custom events.
    pub fn ndof_motion(&self) -> Option<NdofMotion> {
        if self.custom == 4 {
            self.ndof
        } else {
            None
        }
    }
    pub fn has_xr_event_data(&self) -> bool {
        self.has_xr_data
    }
}

/// Local stand-in for `wmWindow` fields the accessors touch. Scene,
/// workspace, screen and view-layer changes are deferred through store
/// slots and applied by the update callbacks, as upstream.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Window {
    pub scene: Option<String>,
    pub new_scene: Option<String>,
    pub workspace: Option<String>,
    pub temp_workspace_store: Option<String>,
    pub screen: Option<String>,
    pub screen_is_temp: bool,
    pub temp_layout_store: Option<String>,
    /// Layouts of the active workspace: (layout name, screen name).
    pub workspace_layouts: Vec<(String, String)>,
    pub view_layer: Option<String>,
    pub support_hdr_color: bool,
    /// Modal handlers: (is operator handler, operator idname).
    pub modal_handlers: Vec<(bool, String)>,
    pub notifiers: Vec<String>,
}

impl Window {
    pub fn set_scene(&mut self, scene: Option<String>) {
        if scene.is_some() {
            self.new_scene = scene;
        }
    }
    pub fn scene_update(&mut self) {
        if let Some(scene) = self.new_scene.take() {
            self.scene = Some(scene.clone());
            self.notifiers.push(format!("NC_SCENE|ND_SCENEBROWSE:{scene}"));
        }
    }
    pub fn set_workspace(&mut self, workspace: Option<String>) {
        if self.screen_is_temp {
            return;
        }
        if workspace.is_some() {
            self.temp_workspace_store = workspace;
        }
    }
    pub fn workspace_update(&mut self) {
        if let Some(workspace) = self.temp_workspace_store.take() {
            self.workspace = Some(workspace.clone());
            self.notifiers.push(format!("NC_SCREEN|ND_WORKSPACE_SET:{workspace}"));
            self.notifiers.push("NC_SPACE|ND_SPACE_INFO".to_string());
        }
    }
    pub fn set_screen(&mut self, screen: Option<String>) {
        if self.screen_is_temp {
            return;
        }
        if let Some(screen) = screen {
            self.temp_layout_store = self
                .workspace_layouts
                .iter()
                .find(|(_, layout_screen)| *layout_screen == screen)
                .map(|(layout, _)| layout.clone());
        }
    }
    pub fn screen_assign_poll(screen_is_temp: bool) -> bool {
        !screen_is_temp
    }
    pub fn screen_update(&mut self) {
        if let Some(layout) = self.temp_layout_store.take() {
            if let Some((_, screen)) = self
                .workspace_layouts
                .iter()
                .find(|(name, _)| *name == layout)
            {
                self.screen = Some(screen.clone());
            }
            self.notifiers.push(format!("NC_SCREEN|ND_LAYOUTBROWSE:{layout}"));
        }
    }
    pub fn set_view_layer(&mut self, view_layer: Option<String>) {
        self.view_layer = view_layer;
    }
    /// Operators with modal handlers, skipping non-operator handlers.
    pub fn modal_operators(&self) -> Vec<&str> {
        self.modal_handlers
            .iter()
            .filter(|(is_operator, _)| *is_operator)
            .map(|(_, idname)| idname.as_str())
            .collect()
    }
}

/// Local stand-in for `wmKeyMapItem`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyMapItem {
    pub id: i32,
    pub idname: String,
    pub event_type: i32,
    pub value: i32,
    pub shift: i32,
    pub ctrl: i32,
    pub alt: i32,
    pub oskey: i32,
    pub hyper: i32,
    pub keymodifier: i32,
    pub direction: i32,
    pub has_properties: bool,
    pub operator_name: Option<String>,
    pub properties_reset_count: u32,
    pub update_tagged: bool,
}

impl KeyMapItem {
    /// Map type derived from the event type, as `WM_keymap_item_map_type_get`
    /// classifies it.
    pub fn map_type(&self) -> i32 {
        if self.event_type == KM_TEXTINPUT {
            KMI_TYPE_TEXTINPUT
        } else if (TIMER..=0x011f).contains(&self.event_type) {
            KMI_TYPE_TIMER
        } else if (NDOF_MOTION..=0x01c0).contains(&self.event_type) {
            KMI_TYPE_NDOF
        } else if matches!(self.event_type, 0x0001..=0x0015) {
            KMI_TYPE_MOUSE
        } else {
            KMI_TYPE_KEYBOARD
        }
    }
    /// Changing the map type resets type/value to that class's default
    /// event; setting the same type is a no-op.
    pub fn set_map_type(&mut self, value: i32) {
        if value == self.map_type() {
            return;
        }
        match value {
            KMI_TYPE_KEYBOARD => {
                self.event_type = EVT_AKEY;
                self.value = KM_PRESS;
            }
            KMI_TYPE_MOUSE => {
                self.event_type = LEFTMOUSE;
                self.value = KM_PRESS;
            }
            KMI_TYPE_TEXTINPUT => {
                self.event_type = KM_TEXTINPUT;
                self.value = KM_NOTHING;
            }
            KMI_TYPE_TIMER => {
                self.event_type = TIMER;
                self.value = KM_NOTHING;
            }
            KMI_TYPE_NDOF => {
                self.event_type = NDOF_MOTION;
                self.value = KM_NOTHING;
            }
            _ => {}
        }
    }
    /// Which enum table supplies `type` items for this item's map type.
    pub fn type_items_table(&self) -> &'static str {
        match self.map_type() {
            KMI_TYPE_MOUSE => "event_mouse_type_items",
            KMI_TYPE_TIMER => "event_timer_type_items",
            KMI_TYPE_NDOF => "event_ndof_type_items",
            KMI_TYPE_TEXTINPUT => "event_textinput_type_items",
            _ => "rna_enum_event_type_items",
        }
    }
    /// Key modifiers must be plain keyboard keys: ESC leaves the current
    /// value untouched, modifier keys and non-keys clear it.
    pub fn set_keymodifier(&mut self, value: i32) {
        if value == EVT_ESCKEY {
            // Unchanged.
        } else if is_keyboard(value) && !is_key_modifier(value) {
            self.keymodifier = value;
        } else {
            self.keymodifier = 0;
        }
    }
    pub fn any(&self) -> bool {
        self.shift == KM_ANY
            && self.ctrl == KM_ANY
            && self.alt == KM_ANY
            && self.oskey == KM_ANY
            && self.hyper == KM_ANY
    }
    pub fn set_any(&mut self, value: bool) {
        let field = if value { KM_ANY } else { KM_NOTHING };
        self.shift = field;
        self.ctrl = field;
        self.alt = field;
        self.oskey = field;
        self.hyper = field;
    }
    pub fn shift_held(&self) -> bool {
        self.shift != KM_NOTHING
    }
    pub fn ctrl_held(&self) -> bool {
        self.ctrl != KM_NOTHING
    }
    pub fn alt_held(&self) -> bool {
        self.alt != KM_NOTHING
    }
    pub fn oskey_held(&self) -> bool {
        self.oskey != KM_NOTHING
    }
    pub fn hyper_held(&self) -> bool {
        self.hyper != KM_NOTHING
    }
    pub fn idname_py(&self) -> String {
        operator_py_idname(&self.idname)
    }
    pub fn idname_length(&self) -> usize {
        self.idname_py().len()
    }
    /// Setting a different operator resets the item's properties.
    pub fn set_idname(&mut self, py_idname: &str) {
        let bl_idname = operator_bl_idname(py_idname);
        if bl_idname != self.idname {
            self.idname = bl_idname;
            self.properties_reset_count += 1;
        }
    }
    pub fn name(&self) -> &str {
        self.operator_name.as_deref().unwrap_or(&self.idname)
    }
    pub fn name_length(&self) -> usize {
        self.name().len()
    }
    pub fn userdefined(&self) -> bool {
        self.id < 0
    }
    pub fn update(&mut self) {
        self.update_tagged = true;
    }
}

/// One report-list entry (`Report`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub session_uid: i32,
    pub report_type: i32,
    pub message: String,
}

impl Report {
    pub fn message_length(&self) -> usize {
        self.message.len()
    }
}

/// Key-config slots on the window manager.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyConfigs {
    pub all: Vec<String>,
    pub default: Option<String>,
    pub addon: Option<String>,
    pub user: Option<String>,
    /// Name stored in user preferences (`U.keyconfigstr`).
    pub preference_name: String,
}

impl KeyConfigs {
    /// Active key-config: the preference-named one when it exists, else
    /// the default.
    pub fn active(&self) -> Option<&str> {
        if self.all.iter().any(|name| name == &self.preference_name) {
            Some(self.preference_name.as_str())
        } else {
            self.default.as_deref()
        }
    }
    pub fn set_active(&mut self, idname: &str) {
        self.preference_name = idname.to_string();
    }
}

/// Popup menu wrappers and the struct each registers.
pub const POPUP_MENU_WRAPPERS: [(&str, &str, &str); 3] = [
    ("UIPopupMenu", "ui::PopupMenu", "rna_PopupMenu_layout_get"),
    ("UIPopover", "ui::Popover", "rna_PopoverMenu_layout_get"),
    ("UIPieMenu", "ui::PieMenu", "rna_PieMenu_layout_get"),
];

/// Registration outcome shared by operator/macro/keyconfig-prefs classes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegisterOutcome {
    Registered { struct_name: String, replaced_previous: bool },
    Failed(String),
}

/// Validate an operator (or macro) class registration: previous
/// registration handling, Python idname validity, struct-name
/// availability. Returns the converted internal idname on success.
pub fn validate_operator_registration(
    error_prefix: &str,
    identifier: &str,
    bl_idname_py: &str,
    existing: Option<&OperatorType>,
    py_idname_ok: bool,
    struct_name_available: bool,
) -> RegisterOutcome {
    let mut replaced_previous = false;
    if let Some(previous) = existing {
        if previous.rna_struct.is_none() || previous.builtin {
            let reason = if previous.rna_struct.is_some() {
                "is built-in"
            } else {
                "could not be unregistered"
            };
            return RegisterOutcome::Failed(format!(
                "{error_prefix} '{identifier}', bl_idname '{bl_idname_py}' {reason}"
            ));
        }
        replaced_previous = true;
    }
    if !py_idname_ok {
        return RegisterOutcome::Failed(format!(
            "{error_prefix} '{identifier}', bl_idname '{bl_idname_py}' is not a valid Python identifier"
        ));
    }
    let idname_conv = operator_bl_idname(bl_idname_py);
    if !struct_name_available {
        return RegisterOutcome::Failed(format!(
            "{error_prefix} '{idname_conv}' is already registered"
        ));
    }
    RegisterOutcome::Registered {
        struct_name: idname_conv,
        replaced_previous,
    }
}

/// Default translation context applied when a class leaves it empty.
pub fn operator_translation_context(value: &str) -> String {
    if value.is_empty() {
        "Operator".to_string()
    } else {
        value.to_string()
    }
}

/// Validate a key-config preferences class registration.
pub fn validate_keyconfig_pref_registration(
    identifier: &str,
    bl_idname: &str,
    existing_rna_struct: Option<&str>,
    existing_builtin: bool,
) -> RegisterOutcome {
    if identifier.len() >= MAX_NAME {
        return RegisterOutcome::Failed(format!(
            "Registering key-config preferences class: '{identifier}' is too long, maximum length is {MAX_NAME}"
        ));
    }
    let mut replaced_previous = false;
    if existing_rna_struct.is_some() || existing_builtin {
        if existing_builtin {
            return RegisterOutcome::Failed(format!(
                "Registering key-config preferences class: '{identifier}', bl_idname '{bl_idname}' is built-in"
            ));
        }
        replaced_previous = true;
    }
    RegisterOutcome::Registered {
        struct_name: identifier.to_string(),
        replaced_previous,
    }
}

/// Which callback slots are filled, given the methods a class defines.
pub fn filled_callbacks<'a>(slots: &[&'a str], defined: &[&str]) -> Vec<&'a str> {
    slots
        .iter()
        .copied()
        .filter(|slot| defined.contains(slot))
        .collect()
}

/// Extensions status-bar update: redraw status areas only when the
/// preference shows extension updates. Returns windows to redraw.
pub fn extensions_statusbar_redraw(show_extensions: bool, window_count: usize) -> usize {
    if show_extensions {
        window_count
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definitions() {
        assert_eq!(STRUCT_DEFS.len(), 23);
        assert_eq!(properties_of("Event").count(), 28);
        assert_eq!(properties_of("KeyMapItem").count(), 26);
        assert_eq!(properties_of("Operator+Macro (shared)").count(), 10);
        assert_eq!(FUNCTION_DEFS.len(), 0);
        let left = enum_item_by_identifier(ENUM_RNA_ENUM_EVENT_TYPE_ITEMS_DATA, "LEFTMOUSE").unwrap();
        assert_eq!(left.value, Some(LEFTMOUSE as i64));
        let press = enum_item_by_identifier(ENUM_RNA_ENUM_EVENT_VALUE_ITEMS_DATA, "PRESS").unwrap();
        assert_eq!(press.value, Some(KM_PRESS as i64));
        let any = enum_item_by_identifier(ENUM_RNA_ENUM_EVENT_VALUE_ITEMS_DATA, "ANY").unwrap();
        assert_eq!(any.value, Some(KM_ANY as i64));
    }

    #[test]
    fn operator_accessors() {
        let mut op = Operator {
            type_name: "Move".into(),
            flag: OP_IS_INVOKE | OP_IS_REPEAT,
            ..Default::default()
        };
        assert_eq!(op.name(), "Move");
        assert!(op.is_invoke() && op.is_repeat() && !op.is_grab_cursor());
        assert!(!op.has_reports());
        op.reports.push(Report { message: "done".into(), ..Default::default() });
        assert!(op.has_reports());
        assert_eq!(op.refine(), "Operator");
        let stack = vec![
            Operator { properties_id: Some(1), type_name: "A".into(), ..Default::default() },
            Operator { properties_id: Some(1), type_name: "B".into(), ..Default::default() },
        ];
        assert_eq!(find_operator_by_properties(&stack, 1).unwrap().type_name, "B");
    }

    #[test]
    fn event_accessors() {
        let event = Event {
            utf8_buf: "é".into(),
            flag: WM_EVENT_IS_REPEAT,
            custom: 4,
            ndof: Some(NdofMotion { time_delta: 0.5, ..Default::default() }),
            ..Default::default()
        };
        assert_eq!(event.ascii(), "");
        assert_eq!(event.unicode(), "é");
        assert!(event.is_repeat() && !event.is_consecutive());
        assert_eq!(event.ndof_motion().unwrap().time_delta, 0.5);
        let plain = Event { utf8_buf: "a".into(), ..Default::default() };
        assert_eq!(plain.ascii(), "a");
        assert!(plain.ndof_motion().is_none());
    }

    #[test]
    fn window_deferred_changes() {
        let mut window = Window {
            workspace_layouts: vec![("Layout".into(), "Default".into())],
            ..Default::default()
        };
        window.set_scene(Some("Scene".into()));
        assert_eq!(window.scene, None);
        window.scene_update();
        assert_eq!(window.scene.as_deref(), Some("Scene"));
        window.screen_is_temp = true;
        window.set_workspace(Some("Other".into()));
        assert_eq!(window.temp_workspace_store, None);
        window.screen_is_temp = false;
        window.set_screen(Some("Default".into()));
        window.screen_update();
        assert_eq!(window.screen.as_deref(), Some("Default"));
        window.modal_handlers = vec![(false, "".into()), (true, "MESH_OT_move".into())];
        assert_eq!(window.modal_operators(), vec!["MESH_OT_move"]);
    }

    #[test]
    fn keymap_item_map_type_and_modifiers() {
        let mut item = KeyMapItem { event_type: EVT_AKEY, value: KM_PRESS, ..Default::default() };
        assert_eq!(item.map_type(), KMI_TYPE_KEYBOARD);
        item.set_map_type(KMI_TYPE_MOUSE);
        assert_eq!((item.event_type, item.value), (LEFTMOUSE, KM_PRESS));
        item.set_map_type(KMI_TYPE_TEXTINPUT);
        assert_eq!((item.event_type, item.value), (KM_TEXTINPUT, KM_NOTHING));
        assert_eq!(item.type_items_table(), "event_textinput_type_items");
        item.set_any(true);
        assert!(item.any() && item.shift_held());
        item.set_any(false);
        assert!(!item.any() && !item.shift_held());
        item.keymodifier = 0x41;
        item.set_keymodifier(EVT_ESCKEY);
        assert_eq!(item.keymodifier, 0x41);
        item.set_keymodifier(EVT_LEFTCTRLKEY);
        assert_eq!(item.keymodifier, 0);
        item.set_keymodifier(0x42);
        assert_eq!(item.keymodifier, 0x42);
    }

    #[test]
    fn keymap_item_idname_resets_properties() {
        let mut item = KeyMapItem { idname: "MESH_OT_move".into(), id: -1, ..Default::default() };
        assert_eq!(item.idname_py(), "mesh.move");
        assert!(item.userdefined());
        item.set_idname("mesh.move");
        assert_eq!(item.properties_reset_count, 0);
        item.set_idname("mesh.rotate");
        assert_eq!(item.idname, "MESH_OT_rotate");
        assert_eq!(item.properties_reset_count, 1);
    }

    #[test]
    fn registration_validation() {
        let builtin = OperatorType {
            idname: "MESH_OT_move".into(),
            rna_struct: Some("MESH_OT_move".into()),
            builtin: true,
            ..Default::default()
        };
        assert!(matches!(
            validate_operator_registration(
                "Registering operator class:",
                "MESH_OT_move",
                "mesh.move",
                Some(&builtin),
                true,
                true
            ),
            RegisterOutcome::Failed(_)
        ));
        assert_eq!(
            validate_operator_registration(
                "Registering operator class:",
                "MESH_OT_move",
                "mesh.move",
                None,
                true,
                true
            ),
            RegisterOutcome::Registered {
                struct_name: "MESH_OT_move".into(),
                replaced_previous: false
            }
        );
        assert_eq!(operator_translation_context(""), "Operator");
        assert_eq!(filled_callbacks(&OPERATOR_CALLBACKS, &["execute", "poll"]), vec!["poll", "execute"]);
        assert_eq!(extensions_statusbar_redraw(false, 3), 0);
        assert_eq!(extensions_statusbar_redraw(true, 3), 3);
    }

    #[test]
    fn keyconfig_active_fallback() {
        let mut configs = KeyConfigs {
            all: vec!["Blender".into()],
            default: Some("Blender".into()),
            preference_name: "Missing".into(),
            ..Default::default()
        };
        assert_eq!(configs.active(), Some("Blender"));
        configs.set_active("Blender");
        assert_eq!(configs.active(), Some("Blender"));
    }
}
