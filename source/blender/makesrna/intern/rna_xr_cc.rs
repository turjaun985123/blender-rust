// Rust port of upstream Blender file `source/blender/makesrna/intern/rna_xr.cc`.
//
// XR action maps (maps, items, bindings, user/component paths), session settings and state, location-scouting viewfinder state, and XR event data.
//
// Upstream commit: 7d892b4e. Write-only conversion phase: this file is
// self-contained, neighbouring types are duplicated locally, and module
// wiring/deduplication happens in a later phase.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_xr.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 3094;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OpenXR session/runtime calls (action set/action/binding creation, haptics, controller/viewer poses, viewfinder capture) recorded as requests over stand-ins; without OpenXR upstream callbacks are no-ops returning neutral values; RNA runtime registration not wired";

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
    StructDef { name: "XrComponentPaths", parent: None, label: "XR Component Paths", description: "Collection of OpenXR component paths", sdna: Some("XrActionMapBinding"), nested: None, icon: None, flags: &[] },
    StructDef { name: "XrActionMapBindings", parent: None, label: "XR Action Map Bindings", description: "Collection of XR action map bindings", sdna: Some("XrActionMapItem"), nested: None, icon: None, flags: &[] },
    StructDef { name: "XrUserPaths", parent: None, label: "XR User Paths", description: "Collection of OpenXR user paths", sdna: Some("XrActionMapItem"), nested: None, icon: None, flags: &[] },
    StructDef { name: "XrActionMapItems", parent: None, label: "XR Action Map Items", description: "Collection of XR action map items", sdna: Some("XrActionMap"), nested: None, icon: None, flags: &[] },
    StructDef { name: "XrActionMaps", parent: None, label: "XR Action Maps", description: "Collection of XR action maps", sdna: None, nested: None, icon: None, flags: &[] },
    StructDef { name: "XrActionMap", parent: None, label: "XR Action Map", description: "", sdna: Some("XrActionMap"), nested: None, icon: None, flags: &[] },
    StructDef { name: "XrUserPath", parent: None, label: "XR User Path", description: "", sdna: Some("XrUserPath"), nested: None, icon: None, flags: &[] },
    StructDef { name: "XrActionMapItem", parent: None, label: "XR Action Map Item", description: "", sdna: Some("XrActionMapItem"), nested: None, icon: None, flags: &[] },
    StructDef { name: "XrComponentPath", parent: None, label: "XR Component Path", description: "", sdna: Some("XrComponentPath"), nested: None, icon: None, flags: &[] },
    StructDef { name: "XrActionMapBinding", parent: None, label: "XR Action Map Binding", description: "Binding in an XR action map item", sdna: Some("XrActionMapBinding"), nested: None, icon: None, flags: &[] },
    StructDef { name: "XrSessionSettings", parent: None, label: "XR Session Settings", description: "", sdna: None, nested: None, icon: None, flags: &[] },
    StructDef { name: "XrSessionState", parent: None, label: "Session State", description: "Runtime state information about the VR session", sdna: None, nested: None, icon: None, flags: &[] },
    StructDef { name: "XrViewfinderState", parent: None, label: "Viewfinder State", description: "Runtime state information about the VR Location Scouting Viewfinder", sdna: None, nested: None, icon: None, flags: &[] },
    StructDef { name: "XrEventData", parent: None, label: "XrEventData", description: "XR Data for Window Manager Event", sdna: None, nested: None, icon: None, flags: &[] },
];

pub static PROPERTY_DEFS: &[PropertyDef] = &[
    PropertyDef { struct_name: "XrActionMap", identifier: "name", kind: "string", extra_args: "", label: "Name", description: "Name of the action map", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_XrActionMap_name_update"), struct_type: None, flags: &["name_property"] },
    PropertyDef { struct_name: "XrActionMap", identifier: "actionmap_items", kind: "collection", extra_args: "", label: "Items", description: "Items in the action map, mapping an XR event to an operator, pose, or haptic output", sdna: Some("items"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrActionMap_items_begin", "rna_iterator_listbase_next", "rna_iterator_listbase_end", "rna_iterator_listbase_get", "rna_XrActionMap_items_length"], update: None, struct_type: Some("XrActionMapItem"), flags: &[] },
    PropertyDef { struct_name: "XrActionMap", identifier: "selected_item", kind: "int", extra_args: "", label: "Selected Item", description: "", sdna: Some("selitem"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrUserPath", identifier: "path", kind: "string", extra_args: "", label: "Path", description: "OpenXR user path", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(XR_MAX_USER_PATH_LENGTH)"] },
    PropertyDef { struct_name: "XrActionMapItem", identifier: "name", kind: "string", extra_args: "", label: "Name", description: "Name of the action map item", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_XrActionMapItem_name_update"), struct_type: None, flags: &["name_property"] },
    PropertyDef { struct_name: "XrActionMapItem", identifier: "type", kind: "enum", extra_args: "", label: "Type", description: "Action type", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_xr_action_types"), funcs: &[], update: Some("rna_XrActionMapItem_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrActionMapItem", identifier: "user_paths", kind: "collection", extra_args: "", label: "User Paths", description: "OpenXR user paths", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrActionMapItem_user_paths_begin", "rna_iterator_listbase_next", "rna_iterator_listbase_end", "rna_iterator_listbase_get", "rna_XrActionMapItem_user_paths_length"], update: None, struct_type: Some("XrUserPath"), flags: &[] },
    PropertyDef { struct_name: "XrActionMapItem", identifier: "op", kind: "string", extra_args: "", label: "Operator", description: "Identifier of operator to call on action event", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_XrActionMapItem_update"), struct_type: None, flags: &["maxlength(OP_MAX_TYPENAME)"] },
    PropertyDef { struct_name: "XrActionMapItem", identifier: "op_name", kind: "string", extra_args: "", label: "Operator Name", description: "Name of operator (translated) to call on action event", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrActionMapItem_op_name_get", "rna_XrActionMapItem_op_name_length"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrActionMapItem", identifier: "op_properties", kind: "pointer", extra_args: "", label: "Operator Properties", description: "Properties to set when the operator is called", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrActionMapItem_op_properties_get"], update: Some("rna_XrActionMapItem_update"), struct_type: Some("OperatorProperties"), flags: &[] },
    PropertyDef { struct_name: "XrActionMapItem", identifier: "op_mode", kind: "enum", extra_args: "", label: "Operator Mode", description: "Operator execution mode", sdna: Some("op_flag"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_xr_op_flags"), funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrActionMapItem", identifier: "bimanual", kind: "bool", extra_args: "", label: "Bimanual", description: "The action depends on the states/poses of both user paths", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrActionMapItem_bimanual_get", "rna_XrActionMapItem_bimanual_set"], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrActionMapItem", identifier: "pose_is_controller_grip", kind: "bool", extra_args: "", label: "Is Controller Grip", description: "The action poses will be used for the VR controller grips", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrActionMapItem_pose_is_controller_grip_get", "rna_XrActionMapItem_pose_is_controller_grip_set"], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrActionMapItem", identifier: "pose_is_controller_aim", kind: "bool", extra_args: "", label: "Is Controller Aim", description: "The action poses will be used for the VR controller aims", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrActionMapItem_pose_is_controller_aim_get", "rna_XrActionMapItem_pose_is_controller_aim_set"], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrActionMapItem", identifier: "haptic_name", kind: "string", extra_args: "", label: "Haptic Name", description: "Name of the haptic action to apply when executing this action", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrActionMapItem", identifier: "haptic_match_user_paths", kind: "bool", extra_args: "", label: "Haptic Match User Paths", description: "Apply haptics to the same user paths for the haptic action and this action", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrActionMapItem_haptic_match_user_paths_get", "rna_XrActionMapItem_haptic_match_user_paths_set"], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrActionMapItem", identifier: "haptic_duration", kind: "float", extra_args: "", label: "Haptic Duration", description: "Haptic duration in seconds. 0.0 is the minimum supported duration.", sdna: None, range: Some(("0.0", "FLT_MAX")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrActionMapItem", identifier: "haptic_frequency", kind: "float", extra_args: "", label: "Haptic Frequency", description: "Frequency of the haptic vibration in hertz. 0.0 specifies the OpenXR runtime's default frequency.", sdna: None, range: Some(("0.0", "FLT_MAX")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrActionMapItem", identifier: "haptic_amplitude", kind: "float", extra_args: "", label: "Haptic Amplitude", description: "Intensity of the haptic vibration, ranging from 0.0 to 1.0", sdna: None, range: Some(("0.0", "1.0")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrActionMapItem", identifier: "haptic_mode", kind: "enum", extra_args: "", label: "Haptic mode", description: "Haptic application mode", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_xr_haptic_flags"), funcs: &["rna_XrActionMapItem_haptic_mode_get", "rna_XrActionMapItem_haptic_mode_set"], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrActionMapItem", identifier: "bindings", kind: "collection", extra_args: "", label: "Bindings", description: "Bindings for the action map item, mapping the action to an XR input", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrActionMapItem_bindings_begin", "rna_iterator_listbase_next", "rna_iterator_listbase_end", "rna_iterator_listbase_get", "rna_XrActionMapItem_bindings_length"], update: None, struct_type: Some("XrActionMapBinding"), flags: &[] },
    PropertyDef { struct_name: "XrActionMapItem", identifier: "selected_binding", kind: "int", extra_args: "", label: "Selected Binding", description: "Currently selected binding", sdna: Some("selbinding"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrComponentPath", identifier: "path", kind: "string", extra_args: "", label: "Path", description: "OpenXR component path", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(XR_MAX_COMPONENT_PATH_LENGTH)"] },
    PropertyDef { struct_name: "XrActionMapBinding", identifier: "name", kind: "string", extra_args: "", label: "Name", description: "Name of the action map binding", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_XrActionMapBinding_name_update"), struct_type: None, flags: &["name_property"] },
    PropertyDef { struct_name: "XrActionMapBinding", identifier: "profile", kind: "string", extra_args: "", label: "Profile", description: "OpenXR interaction profile path", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(256)"] },
    PropertyDef { struct_name: "XrActionMapBinding", identifier: "component_paths", kind: "collection", extra_args: "", label: "Component Paths", description: "OpenXR component paths", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrActionMapBinding_component_paths_begin", "rna_iterator_listbase_next", "rna_iterator_listbase_end", "rna_iterator_listbase_get", "rna_XrActionMapBinding_component_paths_length"], update: None, struct_type: Some("XrComponentPath"), flags: &[] },
    PropertyDef { struct_name: "XrActionMapBinding", identifier: "threshold", kind: "float", extra_args: "", label: "Threshold", description: "Input threshold for button/axis actions", sdna: Some("float_threshold"), range: Some(("0.0", "1.0")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrActionMapBinding", identifier: "axis0_region", kind: "enum", extra_args: "", label: "Axis 0 Region", description: "Action execution region for the first input axis", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_xr_axis0_flags"), funcs: &["rna_XrActionMapBinding_axis0_region_get", "rna_XrActionMapBinding_axis0_region_set"], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrActionMapBinding", identifier: "axis1_region", kind: "enum", extra_args: "", label: "Axis 1 Region", description: "Action execution region for the second input axis", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_xr_axis1_flags"), funcs: &["rna_XrActionMapBinding_axis1_region_get", "rna_XrActionMapBinding_axis1_region_set"], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrActionMapBinding", identifier: "pose_location", kind: "float_array", extra_args: "3, PROP_TRANSLATION", label: "Pose Location Offset", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrActionMapBinding", identifier: "pose_rotation", kind: "float_array", extra_args: "3, PROP_EULER", label: "Pose Rotation Offset", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "shading", kind: "pointer", extra_args: "", label: "Shading Settings", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["never_null", "editable(false)"] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "base_pose_type", kind: "enum", extra_args: "", label: "Base Pose Type", description: "Define where the location and rotation for the VR view come from, to which translation and rotation deltas from the VR headset will be applied to", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("base_pose_types"), funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &["animatable(false)"] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "base_pose_object", kind: "pointer", extra_args: "", label: "Base Pose Object", description: "Object to take the location and rotation to which translation and rotation deltas from the VR headset will be applied to", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &["editable"] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "base_pose_location", kind: "float_array", extra_args: "3, PROP_TRANSLATION", label: "Base Pose Location", description: "Coordinates to apply translation deltas from the VR headset to", sdna: None, range: None, soft_range: Some(("-FLT_MAX", "FLT_MAX")), step: Some("1"), precision: Some("RNA_TRANSLATION_PREC_DEFAULT"), default_value: None, enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "base_pose_angle", kind: "float", extra_args: "PROP_AXISANGLE", label: "Base Pose Angle", description: "Rotation angle around the Z-Axis to apply the rotation deltas from the VR headset to", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "base_scale", kind: "float", extra_args: "", label: "Base Scale", description: "Uniform base pose scale to apply to VR view", sdna: None, range: Some(("1e-6f", "FLT_MAX")), soft_range: Some(("0.001f", "FLT_MAX")), step: None, precision: None, default_value: Some("1.0f"), enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "show_floor", kind: "bool", extra_args: "", label: "Display Grid Floor", description: "Show the ground plane grid", sdna: Some("draw_flags, V3D_OFSDRAW_SHOW_GRIDFLOOR"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "show_passthrough", kind: "bool", extra_args: "", label: "Show Passthrough", description: "Show the passthrough view", sdna: Some("draw_flags, V3D_OFSDRAW_XR_SHOW_PASSTHROUGH"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "show_annotation", kind: "bool", extra_args: "", label: "Show Annotation", description: "Show annotations for this view", sdna: Some("draw_flags, V3D_OFSDRAW_SHOW_ANNOTATION"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "show_selection", kind: "bool", extra_args: "", label: "Show Selection", description: "Show selection outlines", sdna: Some("draw_flags, V3D_OFSDRAW_SHOW_SELECTION"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "show_controllers", kind: "bool", extra_args: "", label: "Show Controllers", description: "Show VR controllers (requires VR actions for controller poses)", sdna: Some("draw_flags, V3D_OFSDRAW_XR_SHOW_CONTROLLERS"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "show_custom_overlays", kind: "bool", extra_args: "", label: "Show Custom Overlays", description: "Show custom VR overlays", sdna: Some("draw_flags, V3D_OFSDRAW_XR_SHOW_CUSTOM_OVERLAYS"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "show_object_extras", kind: "bool", extra_args: "", label: "Show Object Extras", description: "Show object extras, including empties, lights, and cameras", sdna: Some("draw_flags, V3D_OFSDRAW_SHOW_OBJECT_EXTRAS"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "controller_draw_style", kind: "enum", extra_args: "", label: "Controller Draw Style", description: "Style to use when drawing VR controllers", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("controller_draw_styles"), funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &["animatable(false)", "translation_context(BLT_I18NCONTEXT_COLOR)"] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "viewfinder_enabled", kind: "bool", extra_args: "", label: "Viewfinder Enabled", description: "Enable the Location Scouting Viewfinder", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("true"), enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &["animatable(false)"] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "viewfinder_hand", kind: "enum", extra_args: "", label: "Viewfinder Hand", description: "Hand on which to place the Location Scouting Viewfinder", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("XR_VIEWFINDER_HAND_LEFT"), enum_items: Some("viewfinder_hands"), funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &["animatable(false)"] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "viewfinder_scale", kind: "float", extra_args: "", label: "Viewfinder Scale", description: "Location Scouting Viewfinder size scale", sdna: None, range: Some(("-3.0f", "FLT_MAX")), soft_range: Some(("0.001f", "3.0f")), step: Some("0.01 * 100"), precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &["animatable(false)"] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "viewfinder_crosshair_enabled", kind: "bool", extra_args: "", label: "Viewfinder Crosshair Enabled", description: "Enable the Viewfinder Crosshair", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("true"), enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &["animatable(false)"] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "viewfinder_passepartout_overscan", kind: "float", extra_args: "PROP_FACTOR", label: "Viewfinder Passepartout Overscan", description: "Border size of the Viewfinder Passepartout overlay", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &["animatable(false)"] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "viewfinder_passepartout_opacity", kind: "float", extra_args: "PROP_FACTOR", label: "Viewfinder Passepartout Opacity", description: "Opacity of the darkened Viewfinder Passepartout overlay", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &["animatable(false)"] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "clip_start", kind: "float", extra_args: "PROP_DISTANCE", label: "Clip Start", description: "VR viewport near clipping distance", sdna: None, range: Some(("1e-6f", "FLT_MAX")), soft_range: Some(("0.001f", "FLT_MAX")), step: Some("0.1 * 100"), precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "clip_end", kind: "float", extra_args: "PROP_DISTANCE", label: "Clip End", description: "VR viewport far clipping distance", sdna: None, range: Some(("1e-6f", "FLT_MAX")), soft_range: Some(("0.001f", "FLT_MAX")), step: Some("10 * 100"), precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "fly_speed", kind: "float", extra_args: "", label: "Fly Speed", description: "Fly speed in meters per second", sdna: None, range: Some(("1e-6f", "FLT_MAX")), soft_range: Some(("0.001f", "FLT_MAX")), step: Some("0.5 * 100"), precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "view_scale", kind: "float", extra_args: "", label: "View Scale", description: "Scaling factor applied to the VR view for fine adjustments. Modifying this value will keep the viewer at the same world relative position", sdna: None, range: Some(("1e-6f", "FLT_MAX")), soft_range: Some(("0.001f", "100.0f")), step: Some("0.1f"), precision: Some("4"), default_value: None, enum_items: None, funcs: &[], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "use_positional_tracking", kind: "bool", extra_args: "", label: "Positional Tracking", description: "Allow VR headsets to affect the location in virtual space, in addition to the rotation", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionSettings_use_positional_tracking_get", "rna_XrSessionSettings_use_positional_tracking_set"], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "use_absolute_tracking", kind: "bool", extra_args: "", label: "Absolute Tracking", description: "Allow the VR tracking origin to be defined independently of the headset location", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionSettings_use_absolute_tracking_get", "rna_XrSessionSettings_use_absolute_tracking_set"], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionSettings", identifier: "icon_from_show_object_viewport", kind: "int", extra_args: "", label: "Visibility Icon", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionSettings_icon_from_show_object_viewport_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrSessionState", identifier: "viewfinder", kind: "pointer", extra_args: "", label: "Viewfinder", description: "Viewfinder State", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionState_viewfinder_get"], update: None, struct_type: Some("XrViewfinderState"), flags: &[] },
    PropertyDef { struct_name: "XrSessionState", identifier: "runtime_name", kind: "string", extra_args: "", label: "Runtime Name", description: "OpenXR runtime name", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionState_runtime_name_get", "rna_XrSessionState_runtime_name_length"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrSessionState", identifier: "viewer_pose_location", kind: "float_array", extra_args: "3, PROP_TRANSLATION", label: "Viewer Pose Location", description: "Last known location of the viewer pose (center between the eyes) in world space", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionState_viewer_pose_location_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrSessionState", identifier: "viewer_pose_rotation", kind: "float_array", extra_args: "4, PROP_QUATERNION", label: "Viewer Pose Rotation", description: "Last known rotation of the viewer pose (center between the eyes) in world space", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionState_viewer_pose_rotation_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrSessionState", identifier: "navigation_location", kind: "float_array", extra_args: "3, PROP_TRANSLATION", label: "Navigation Location", description: "Location offset to apply to base pose when determining viewer location", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionState_nav_location_get", "rna_XrSessionState_nav_location_set"], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionState", identifier: "navigation_rotation", kind: "float_array", extra_args: "4, PROP_QUATERNION", label: "Navigation Rotation", description: "Rotation offset to apply to base pose when determining viewer rotation", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionState_nav_rotation_get", "rna_XrSessionState_nav_rotation_set"], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionState", identifier: "navigation_scale", kind: "float", extra_args: "", label: "Navigation Scale", description: "Navigation scale multiplier applied when determining viewer scale", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionState_nav_scale_get", "rna_XrSessionState_nav_scale_set"], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionState", identifier: "viewer_scale", kind: "float", extra_args: "", label: "Viewer Scale", description: "Viewer XR scale factor, computed from the navigation scale, view scale session setting, and active scene unit scale", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionState_viewer_scale_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrSessionState", identifier: "actionmaps", kind: "collection", extra_args: "", label: "XR Action Maps", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionState_actionmaps_begin", "rna_iterator_listbase_next", "rna_iterator_listbase_end", "rna_iterator_listbase_get", "rna_XrSessionState_actionmaps_length"], update: None, struct_type: Some("XrActionMap"), flags: &[] },
    PropertyDef { struct_name: "XrSessionState", identifier: "active_actionmap", kind: "int", extra_args: "", label: "Active Action Map", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionState_active_actionmap_get", "rna_XrSessionState_active_actionmap_set"], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrSessionState", identifier: "selected_actionmap", kind: "int", extra_args: "", label: "Selected Action Map", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionState_selected_actionmap_get", "rna_XrSessionState_selected_actionmap_set"], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "XrViewfinderState", identifier: "location", kind: "float_array", extra_args: "3, PROP_TRANSLATION", label: "Viewfinder Location", description: "Last known location of the viewfinder in world space", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionState_viewfinder_location_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrViewfinderState", identifier: "orientation", kind: "float_array", extra_args: "4, PROP_QUATERNION", label: "Viewfinder Rotation", description: "Last known orientation of the viewfinder in world space", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionState_viewfinder_orientation_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrViewfinderState", identifier: "capture_dof_enabled", kind: "bool", extra_args: "", label: "Viewfinder Capture Depth of Field Enabled", description: "Enable viewfinder capture depth of field", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionState_viewfinder_capture_dof_enabled_get", "rna_XrSessionState_viewfinder_capture_dof_enabled_set"], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &["animatable(false)"] },
    PropertyDef { struct_name: "XrViewfinderState", identifier: "capture_lens_focal", kind: "float", extra_args: "", label: "Viewfinder Capture Focal Length", description: "Viewfinder capture focal length value in millimeters", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionState_viewfinder_capture_lens_focal_get", "rna_XrSessionState_viewfinder_capture_lens_focal_set"], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &["animatable(false)"] },
    PropertyDef { struct_name: "XrViewfinderState", identifier: "capture_dof_distance", kind: "float", extra_args: "", label: "Viewfinder Capture Focus Distance", description: "Viewfinder capture distance to the focus point for depth of field", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionState_viewfinder_capture_dof_distance_get", "rna_XrSessionState_viewfinder_capture_dof_distance_set"], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &["animatable(false)"] },
    PropertyDef { struct_name: "XrViewfinderState", identifier: "capture_dof_fstop", kind: "float", extra_args: "", label: "Viewfinder Capture F-Stop", description: "Viewfinder capture f-stop ratio", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionState_viewfinder_capture_dof_fstop_get", "rna_XrSessionState_viewfinder_capture_dof_fstop_set"], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &["animatable(false)"] },
    PropertyDef { struct_name: "XrViewfinderState", identifier: "playback_show_active_capture_in_space_enabled", kind: "bool", extra_args: "", label: "Viewfinder Playback Show Active Capture in Space Enabled", description: "Display active capture in space when in Viewfinder Playback mode", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrSessionState_viewfinder_playback_show_active_capture_in_space_enabled_get", "rna_XrSessionState_viewfinder_playback_show_active_capture_in_space_enabled_set"], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &["animatable(false)"] },
    PropertyDef { struct_name: "XrViewfinderState", identifier: "active_mode", kind: "enum", extra_args: "", label: "Viewfinder Mode", description: "Active viewfinder mode, live or playback", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("viewfinder_modes"), funcs: &["rna_XrSessionState_viewfinder_active_mode_get", "rna_XrSessionState_viewfinder_active_mode_set"], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &["animatable(false)"] },
    PropertyDef { struct_name: "XrViewfinderState", identifier: "active_action_live", kind: "enum", extra_args: "", label: "Viewfinder Live Action", description: "Active viewfinder live action", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("viewfinder_live_actions"), funcs: &["rna_XrSessionState_viewfinder_active_action_live_get", "rna_XrSessionState_viewfinder_active_action_live_set"], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &["animatable(false)"] },
    PropertyDef { struct_name: "XrViewfinderState", identifier: "active_action_playback", kind: "enum", extra_args: "", label: "Viewfinder Playback Action", description: "Active viewfinder playback action", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("viewfinder_playback_actions"), funcs: &["rna_XrSessionState_viewfinder_active_action_playback_get", "rna_XrSessionState_viewfinder_active_action_playback_set"], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &["animatable(false)"] },
    PropertyDef { struct_name: "XrViewfinderState", identifier: "active_action_confirm", kind: "enum", extra_args: "", label: "Viewfinder Confirm Action", description: "Active viewfinder confirm action", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("viewfinder_confirm_actions"), funcs: &["rna_XrSessionState_viewfinder_active_action_confirm_get", "rna_XrSessionState_viewfinder_active_action_confirm_set"], update: Some("NC_WM | ND_XR_DATA_CHANGED"), struct_type: None, flags: &["animatable(false)"] },
    PropertyDef { struct_name: "XrEventData", identifier: "action_set", kind: "string", extra_args: "", label: "Action Set", description: "XR action set name", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrEventData_action_set_get", "rna_XrEventData_action_set_length"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrEventData", identifier: "action", kind: "string", extra_args: "", label: "Action", description: "XR action name", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrEventData_action_get", "rna_XrEventData_action_length"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrEventData", identifier: "user_path", kind: "string", extra_args: "", label: "User Path", description: "User path of the action. E.g. \"/user/hand/left\"", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrEventData_user_path_get", "rna_XrEventData_user_path_length"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrEventData", identifier: "user_path_other", kind: "string", extra_args: "", label: "User Path Other", description: "Other user path, for bimanual actions. E.g. \"/user/hand/right\"", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrEventData_user_path_other_get", "rna_XrEventData_user_path_other_length"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrEventData", identifier: "type", kind: "enum", extra_args: "", label: "Type", description: "XR action type", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_xr_action_types"), funcs: &["rna_XrEventData_type_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrEventData", identifier: "state", kind: "float_array", extra_args: "2", label: "State", description: "XR action values corresponding to type", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrEventData_state_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrEventData", identifier: "state_other", kind: "float_array", extra_args: "2", label: "State Other", description: "State of the other user path for bimanual actions", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrEventData_state_other_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrEventData", identifier: "float_threshold", kind: "float", extra_args: "", label: "Float Threshold", description: "Input threshold for float/2D vector actions", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrEventData_float_threshold_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrEventData", identifier: "controller_location", kind: "float_array", extra_args: "3, PROP_TRANSLATION", label: "Controller Location", description: "Location of the action's corresponding controller aim in world space", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrEventData_controller_location_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrEventData", identifier: "controller_rotation", kind: "float_array", extra_args: "4, PROP_QUATERNION", label: "Controller Rotation", description: "Rotation of the action's corresponding controller aim in world space", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrEventData_controller_rotation_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrEventData", identifier: "controller_location_other", kind: "float_array", extra_args: "3, PROP_TRANSLATION", label: "Controller Location Other", description: "Controller aim location of the other user path for bimanual actions", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrEventData_controller_location_other_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrEventData", identifier: "controller_rotation_other", kind: "float_array", extra_args: "4, PROP_QUATERNION", label: "Controller Rotation Other", description: "Controller aim rotation of the other user path for bimanual actions", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrEventData_controller_rotation_other_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "XrEventData", identifier: "bimanual", kind: "bool", extra_args: "", label: "Bimanual", description: "Whether bimanual interaction is occurring", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_XrEventData_bimanual_get"], update: None, struct_type: None, flags: &["editable(false)"] },
];

pub static FUNCTION_DEFS: &[FunctionDef] = &[
    FunctionDef { struct_name: "XrComponentPaths", identifier: "new", callback: "rna_XrComponentPath_new", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "XrComponentPaths", identifier: "path", kind: "string", extra_args: "", label: "Path", description: "OpenXR component path", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(XR_MAX_COMPONENT_PATH_LENGTH)", "required"] },
        PropertyDef { struct_name: "XrComponentPaths", identifier: "component_path", kind: "pointer", extra_args: "", label: "Component Path", description: "Added component path", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrComponentPath"), flags: &["never_null", "function_return"] },
    ] },
    FunctionDef { struct_name: "XrComponentPaths", identifier: "remove", callback: "rna_XrComponentPath_remove", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "XrComponentPaths", identifier: "component_path", kind: "pointer", extra_args: "", label: "Component Path", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrComponentPath"), flags: &["never_null", "required", "rna_pointer_ref"] },
    ] },
    FunctionDef { struct_name: "XrComponentPaths", identifier: "find", callback: "rna_XrComponentPath_find", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "XrComponentPaths", identifier: "path", kind: "string", extra_args: "", label: "Path", description: "OpenXR component path", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(XR_MAX_COMPONENT_PATH_LENGTH)", "required"] },
        PropertyDef { struct_name: "XrComponentPaths", identifier: "component_path", kind: "pointer", extra_args: "", label: "Component Path", description: "The component path with the given path", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrComponentPath"), flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "XrActionMapBindings", identifier: "new", callback: "rna_XrActionMapBinding_new", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "XrActionMapBindings", identifier: "name", kind: "string", extra_args: "", label: "Name of the action map binding", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "required"] },
        PropertyDef { struct_name: "XrActionMapBindings", identifier: "replace_existing", kind: "bool", extra_args: "", label: "Replace Existing", description: "Replace any existing binding with the same name", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("true"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "XrActionMapBindings", identifier: "binding", kind: "pointer", extra_args: "", label: "Binding", description: "Added action map binding", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMapBinding"), flags: &["never_null", "function_return"] },
    ] },
    FunctionDef { struct_name: "XrActionMapBindings", identifier: "new_from_binding", callback: "rna_XrActionMapBinding_new_from_binding", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "XrActionMapBindings", identifier: "binding", kind: "pointer", extra_args: "", label: "Binding", description: "Binding to use as a reference", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMapBinding"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrActionMapBindings", identifier: "result", kind: "pointer", extra_args: "", label: "Binding", description: "Added action map binding", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMapBinding"), flags: &["never_null", "function_return"] },
    ] },
    FunctionDef { struct_name: "XrActionMapBindings", identifier: "remove", callback: "rna_XrActionMapBinding_remove", description: "", flags: &["use_reports"], parameters: &[
        PropertyDef { struct_name: "XrActionMapBindings", identifier: "binding", kind: "pointer", extra_args: "", label: "Binding", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMapBinding"), flags: &["never_null", "required", "rna_pointer_ref"] },
    ] },
    FunctionDef { struct_name: "XrActionMapBindings", identifier: "find", callback: "rna_XrActionMapBinding_find", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "XrActionMapBindings", identifier: "name", kind: "string", extra_args: "", label: "Name", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "required"] },
        PropertyDef { struct_name: "XrActionMapBindings", identifier: "binding", kind: "pointer", extra_args: "", label: "Binding", description: "The action map binding with the given name", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMapBinding"), flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "XrUserPaths", identifier: "new", callback: "rna_XrUserPath_new", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "XrUserPaths", identifier: "path", kind: "string", extra_args: "", label: "Path", description: "OpenXR user path", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(XR_MAX_USER_PATH_LENGTH)", "required"] },
        PropertyDef { struct_name: "XrUserPaths", identifier: "user_path", kind: "pointer", extra_args: "", label: "User Path", description: "Added user path", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrUserPath"), flags: &["never_null", "function_return"] },
    ] },
    FunctionDef { struct_name: "XrUserPaths", identifier: "remove", callback: "rna_XrUserPath_remove", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "XrUserPaths", identifier: "user_path", kind: "pointer", extra_args: "", label: "User Path", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrUserPath"), flags: &["never_null", "required", "rna_pointer_ref"] },
    ] },
    FunctionDef { struct_name: "XrUserPaths", identifier: "find", callback: "rna_XrUserPath_find", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "XrUserPaths", identifier: "path", kind: "string", extra_args: "", label: "Path", description: "OpenXR user path", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(XR_MAX_USER_PATH_LENGTH)", "required"] },
        PropertyDef { struct_name: "XrUserPaths", identifier: "user_path", kind: "pointer", extra_args: "", label: "User Path", description: "The user path with the given path", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrUserPath"), flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "XrActionMapItems", identifier: "new", callback: "rna_XrActionMapItem_new", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "XrActionMapItems", identifier: "name", kind: "string", extra_args: "", label: "Name of the action map item", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "required"] },
        PropertyDef { struct_name: "XrActionMapItems", identifier: "replace_existing", kind: "bool", extra_args: "", label: "Replace Existing", description: "Replace any existing item with the same name", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("true"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "XrActionMapItems", identifier: "item", kind: "pointer", extra_args: "", label: "Item", description: "Added action map item", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMapItem"), flags: &["never_null", "function_return"] },
    ] },
    FunctionDef { struct_name: "XrActionMapItems", identifier: "new_from_item", callback: "rna_XrActionMapItem_new_from_item", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "XrActionMapItems", identifier: "item", kind: "pointer", extra_args: "", label: "Item", description: "Item to use as a reference", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMapItem"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrActionMapItems", identifier: "result", kind: "pointer", extra_args: "", label: "Item", description: "Added action map item", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMapItem"), flags: &["never_null", "function_return"] },
    ] },
    FunctionDef { struct_name: "XrActionMapItems", identifier: "remove", callback: "rna_XrActionMapItem_remove", description: "", flags: &["use_reports"], parameters: &[
        PropertyDef { struct_name: "XrActionMapItems", identifier: "item", kind: "pointer", extra_args: "", label: "Item", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMapItem"), flags: &["never_null", "required", "rna_pointer_ref"] },
    ] },
    FunctionDef { struct_name: "XrActionMapItems", identifier: "find", callback: "rna_XrActionMapItem_find", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "XrActionMapItems", identifier: "name", kind: "string", extra_args: "", label: "Name", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "required"] },
        PropertyDef { struct_name: "XrActionMapItems", identifier: "item", kind: "pointer", extra_args: "", label: "Item", description: "The action map item with the given name", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMapItem"), flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "XrActionMaps", identifier: "new", callback: "rna_XrActionMap_new", description: "", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "XrActionMaps", identifier: "xr_session_state", kind: "pointer", extra_args: "", label: "XR Session State", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrSessionState"), flags: &["never_null", "required", "rna_pointer"] },
        PropertyDef { struct_name: "XrActionMaps", identifier: "name", kind: "string", extra_args: "", label: "Name", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "required"] },
        PropertyDef { struct_name: "XrActionMaps", identifier: "replace_existing", kind: "bool", extra_args: "", label: "Replace Existing", description: "Replace any existing actionmap with the same name", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("true"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "XrActionMaps", identifier: "actionmap", kind: "pointer", extra_args: "", label: "Action Map", description: "Added action map", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMap"), flags: &["never_null", "function_return"] },
    ] },
    FunctionDef { struct_name: "XrActionMaps", identifier: "new_from_actionmap", callback: "rna_XrActionMap_new_from_actionmap", description: "", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "XrActionMaps", identifier: "xr_session_state", kind: "pointer", extra_args: "", label: "XR Session State", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrSessionState"), flags: &["never_null", "required", "rna_pointer"] },
        PropertyDef { struct_name: "XrActionMaps", identifier: "actionmap", kind: "pointer", extra_args: "", label: "Action Map", description: "Action map to use as a reference", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMap"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrActionMaps", identifier: "result", kind: "pointer", extra_args: "", label: "Action Map", description: "Added action map", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMap"), flags: &["never_null", "function_return"] },
    ] },
    FunctionDef { struct_name: "XrActionMaps", identifier: "remove", callback: "rna_XrActionMap_remove", description: "", flags: &["use_reports", "no_self"], parameters: &[
        PropertyDef { struct_name: "XrActionMaps", identifier: "xr_session_state", kind: "pointer", extra_args: "", label: "XR Session State", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrSessionState"), flags: &["never_null", "required", "rna_pointer"] },
        PropertyDef { struct_name: "XrActionMaps", identifier: "actionmap", kind: "pointer", extra_args: "", label: "Action Map", description: "Removed action map", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMap"), flags: &["never_null", "required", "rna_pointer_ref"] },
    ] },
    FunctionDef { struct_name: "XrActionMaps", identifier: "find", callback: "rna_XrActionMap_find", description: "", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "XrActionMaps", identifier: "xr_session_state", kind: "pointer", extra_args: "", label: "XR Session State", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrSessionState"), flags: &["never_null", "required", "rna_pointer"] },
        PropertyDef { struct_name: "XrActionMaps", identifier: "name", kind: "string", extra_args: "", label: "Name", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "required"] },
        PropertyDef { struct_name: "XrActionMaps", identifier: "actionmap", kind: "pointer", extra_args: "", label: "Action Map", description: "The action map with the given name", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMap"), flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "XrSessionState", identifier: "is_running", callback: "rna_XrSessionState_is_running", description: "Query if the VR session is currently running", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "XrSessionState", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "result", kind: "bool", extra_args: "", label: "Result", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "XrSessionState", identifier: "reset_to_base_pose", callback: "rna_XrSessionState_reset_to_base_pose", description: "Force resetting of position and rotation deltas", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "XrSessionState", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
    ] },
    FunctionDef { struct_name: "XrSessionState", identifier: "action_set_create", callback: "rna_XrSessionState_action_set_create", description: "Create a VR action set", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "XrSessionState", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "actionmap", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMap"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "result", kind: "bool", extra_args: "", label: "Result", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "XrSessionState", identifier: "action_create", callback: "rna_XrSessionState_action_create", description: "Create a VR action", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "XrSessionState", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "actionmap", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMap"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "actionmap_item", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMapItem"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "result", kind: "bool", extra_args: "", label: "Result", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "XrSessionState", identifier: "action_binding_create", callback: "rna_XrSessionState_action_binding_create", description: "Create a VR action binding", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "XrSessionState", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "actionmap", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMap"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "actionmap_item", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMapItem"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "actionmap_binding", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("XrActionMapBinding"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "result", kind: "bool", extra_args: "", label: "Result", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "XrSessionState", identifier: "active_action_set_set", callback: "rna_XrSessionState_active_action_set_set", description: "Set the active VR action set", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "XrSessionState", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "action_set", kind: "string", extra_args: "", label: "Action Set", description: "Action set name", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "result", kind: "bool", extra_args: "", label: "Result", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "XrSessionState", identifier: "controller_pose_actions_set", callback: "rna_XrSessionState_controller_pose_actions_set", description: "Set the actions that determine the VR controller poses", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "XrSessionState", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "action_set", kind: "string", extra_args: "", label: "Action Set", description: "Action set name", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "grip_action", kind: "string", extra_args: "", label: "Grip Action", description: "Name of the action representing the controller grips", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "aim_action", kind: "string", extra_args: "", label: "Aim Action", description: "Name of the action representing the controller aims", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "result", kind: "bool", extra_args: "", label: "Result", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "XrSessionState", identifier: "action_state_get", callback: "rna_XrSessionState_action_state_get", description: "Get the current state of a VR action", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "XrSessionState", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "action_set_name", kind: "string", extra_args: "", label: "Action Set", description: "Action set name", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "action_name", kind: "string", extra_args: "", label: "Action", description: "Action name", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "user_path", kind: "string", extra_args: "", label: "User Path", description: "OpenXR user path", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(XR_MAX_USER_PATH_LENGTH)", "never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "state", kind: "float_array", extra_args: "2", label: "Action State", description: "Current state of the VR action. Second float value is only set for 2D vector type actions.", sdna: None, range: Some(("-FLT_MAX", "FLT_MAX")), soft_range: None, step: Some("1"), precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["output"] },
    ] },
    FunctionDef { struct_name: "XrSessionState", identifier: "haptic_action_apply", callback: "rna_XrSessionState_haptic_action_apply", description: "Apply a VR haptic action", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "XrSessionState", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "action_set_name", kind: "string", extra_args: "", label: "Action Set", description: "Action set name", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "action_name", kind: "string", extra_args: "", label: "Action", description: "Action name", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "user_path", kind: "string", extra_args: "", label: "User Path", description: "Optional OpenXR user path. If not set, the action will be applied to all paths.", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(XR_MAX_USER_PATH_LENGTH)", "never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "duration", kind: "float", extra_args: "", label: "Duration", description: "Haptic duration in seconds. 0.0 is the minimum supported duration.", sdna: None, range: Some(("0.0f", "FLT_MAX")), soft_range: None, step: Some("1"), precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "frequency", kind: "float", extra_args: "", label: "Frequency", description: "Frequency of the haptic vibration in hertz. 0.0 specifies the OpenXR runtime's default frequency.", sdna: None, range: Some(("0.0f", "FLT_MAX")), soft_range: None, step: Some("1"), precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "amplitude", kind: "float", extra_args: "", label: "Amplitude", description: "Haptic amplitude, ranging from 0.0 to 1.0", sdna: None, range: Some(("0.0f", "1.0f")), soft_range: None, step: Some("1"), precision: None, default_value: Some("1.0f"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "result", kind: "bool", extra_args: "", label: "Result", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "XrSessionState", identifier: "haptic_action_stop", callback: "rna_XrSessionState_haptic_action_stop", description: "Stop a VR haptic action", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "XrSessionState", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "action_set_name", kind: "string", extra_args: "", label: "Action Set", description: "Action set name", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "action_name", kind: "string", extra_args: "", label: "Action", description: "Action name", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "user_path", kind: "string", extra_args: "", label: "User Path", description: "Optional OpenXR user path. If not set, the action will be stopped for all paths.", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(XR_MAX_USER_PATH_LENGTH)", "never_null", "required"] },
    ] },
    FunctionDef { struct_name: "XrSessionState", identifier: "controller_grip_location_get", callback: "rna_XrSessionState_controller_grip_location_get", description: "Get the last known controller grip location in world space", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "XrSessionState", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "index", kind: "int", extra_args: "", label: "Index", description: "Controller index", sdna: None, range: Some(("0", "255")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "location", kind: "float_array", extra_args: "3, PROP_TRANSLATION", label: "Location", description: "Controller grip location", sdna: None, range: Some(("-FLT_MAX", "FLT_MAX")), soft_range: None, step: Some("1"), precision: Some("RNA_TRANSLATION_PREC_DEFAULT"), default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["output"] },
    ] },
    FunctionDef { struct_name: "XrSessionState", identifier: "controller_grip_rotation_get", callback: "rna_XrSessionState_controller_grip_rotation_get", description: "Get the last known controller grip rotation (quaternion) in world space", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "XrSessionState", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "index", kind: "int", extra_args: "", label: "Index", description: "Controller index", sdna: None, range: Some(("0", "255")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "rotation", kind: "float_array", extra_args: "4, PROP_XYZ", label: "Rotation", description: "Controller grip quaternion rotation", sdna: None, range: Some(("-FLT_MAX", "FLT_MAX")), soft_range: Some(("-FLT_MAX", "FLT_MAX")), step: Some("1"), precision: Some("5"), default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["subtype(PROP_QUATERNION)", "output"] },
    ] },
    FunctionDef { struct_name: "XrSessionState", identifier: "controller_aim_location_get", callback: "rna_XrSessionState_controller_aim_location_get", description: "Get the last known controller aim location in world space", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "XrSessionState", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "index", kind: "int", extra_args: "", label: "Index", description: "Controller index", sdna: None, range: Some(("0", "255")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "location", kind: "float_array", extra_args: "3, PROP_TRANSLATION", label: "Location", description: "Controller aim location", sdna: None, range: Some(("-FLT_MAX", "FLT_MAX")), soft_range: None, step: Some("1"), precision: Some("RNA_TRANSLATION_PREC_DEFAULT"), default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["output"] },
    ] },
    FunctionDef { struct_name: "XrSessionState", identifier: "controller_aim_rotation_get", callback: "rna_XrSessionState_controller_aim_rotation_get", description: "Get the last known controller aim rotation (quaternion) in world space", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "XrSessionState", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "index", kind: "int", extra_args: "", label: "Index", description: "Controller index", sdna: None, range: Some(("0", "255")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "XrSessionState", identifier: "rotation", kind: "float_array", extra_args: "4, PROP_XYZ", label: "Rotation", description: "Controller aim quaternion rotation", sdna: None, range: Some(("-FLT_MAX", "FLT_MAX")), soft_range: Some(("-FLT_MAX", "FLT_MAX")), step: Some("1"), precision: Some("5"), default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["subtype(PROP_QUATERNION)", "output"] },
    ] },
    FunctionDef { struct_name: "XrViewfinderState", identifier: "trigger_flash", callback: "rna_XrSessionState_viewfinder_trigger_flash", description: "Trigger the Viewfinder flash to indicate a shot was captured", flags: &["self_as_rna"], parameters: &[
    ] },
    FunctionDef { struct_name: "XrViewfinderState", identifier: "trigger_focus_indicator", callback: "rna_XrSessionState_viewfinder_trigger_focus_indicator", description: "Blink the Viewfinder crosshair to indicate whether a focus action hit a target", flags: &["self_as_rna"], parameters: &[
        PropertyDef { struct_name: "XrViewfinderState", identifier: "hit_success", kind: "bool", extra_args: "", label: "Hit success", description: "True to blink the success color, False to blink the miss color", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
    ] },
    FunctionDef { struct_name: "XrViewfinderState", identifier: "reset_view_smoothing", callback: "rna_XrSessionState_viewfinder_reset_view_smoothing", description: "Reset the Viewfinder continuous view smoothing", flags: &["self_as_rna"], parameters: &[
    ] },
];

/// Enum items from `rna_enum_xr_action_types` (value resolved from DNA/RNA headers where possible).
pub static ENUM_RNA_ENUM_XR_ACTION_TYPES: &[EnumItem] = &[
    EnumItem { value: Some(2), value_expr: "XR_FLOAT_INPUT", identifier: "FLOAT", icon: "0", name: "Float", description: "Float action, representing either a digital or analog button" },
    EnumItem { value: Some(3), value_expr: "XR_VECTOR2F_INPUT", identifier: "VECTOR2D", icon: "0", name: "Vector2D", description: "2D float vector action, representing a thumbstick or trackpad" },
    EnumItem { value: Some(4), value_expr: "XR_POSE_INPUT", identifier: "POSE", icon: "0", name: "Pose", description: "3D pose action, representing a controller's location and rotation" },
    EnumItem { value: Some(100), value_expr: "XR_VIBRATION_OUTPUT", identifier: "VIBRATION", icon: "0", name: "Vibration", description: "Haptic vibration output action, to be applied with a duration, frequency, and amplitude" },
];

/// Enum items from `rna_enum_xr_op_flags` (value resolved from DNA/RNA headers where possible).
pub static ENUM_RNA_ENUM_XR_OP_FLAGS: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "XR_OP_PRESS", identifier: "PRESS", icon: "0", name: "Press", description: "Execute operator on button press (non-modal operators only)" },
    EnumItem { value: Some(1), value_expr: "XR_OP_RELEASE", identifier: "RELEASE", icon: "0", name: "Release", description: "Execute operator on button release (non-modal operators only)" },
    EnumItem { value: Some(2), value_expr: "XR_OP_MODAL", identifier: "MODAL", icon: "0", name: "Modal", description: "Use modal execution (modal operators only)" },
];

/// Enum items from `rna_enum_xr_haptic_flags` (value resolved from DNA/RNA headers where possible).
pub static ENUM_RNA_ENUM_XR_HAPTIC_FLAGS: &[EnumItem] = &[
    EnumItem { value: Some(2), value_expr: "XR_HAPTIC_PRESS", identifier: "PRESS", icon: "0", name: "Press", description: "Apply haptics on button press" },
    EnumItem { value: Some(4), value_expr: "XR_HAPTIC_RELEASE", identifier: "RELEASE", icon: "0", name: "Release", description: "Apply haptics on button release" },
    EnumItem { value: Some(6), value_expr: "XR_HAPTIC_PRESS | XR_HAPTIC_RELEASE", identifier: "PRESS_RELEASE", icon: "0", name: "Press Release", description: "Apply haptics on button press and release" },
    EnumItem { value: Some(8), value_expr: "XR_HAPTIC_REPEAT", identifier: "REPEAT", icon: "0", name: "Repeat", description: "Apply haptics repeatedly for the duration of the button press" },
];

/// Enum items from `rna_enum_xr_axis0_flags` (value resolved from DNA/RNA headers where possible).
pub static ENUM_RNA_ENUM_XR_AXIS0_FLAGS: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "0", identifier: "ANY", icon: "0", name: "Any", description: "Use any axis region for operator execution" },
    EnumItem { value: Some(1), value_expr: "XR_AXIS0_POS", identifier: "POSITIVE", icon: "0", name: "Positive", description: "Use positive axis region only for operator execution" },
    EnumItem { value: Some(2), value_expr: "XR_AXIS0_NEG", identifier: "NEGATIVE", icon: "0", name: "Negative", description: "Use negative axis region only for operator execution" },
];

/// Enum items from `rna_enum_xr_axis1_flags` (value resolved from DNA/RNA headers where possible).
pub static ENUM_RNA_ENUM_XR_AXIS1_FLAGS: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "0", identifier: "ANY", icon: "0", name: "Any", description: "Use any axis region for operator execution" },
    EnumItem { value: Some(4), value_expr: "XR_AXIS1_POS", identifier: "POSITIVE", icon: "0", name: "Positive", description: "Use positive axis region only for operator execution" },
    EnumItem { value: Some(8), value_expr: "XR_AXIS1_NEG", identifier: "NEGATIVE", icon: "0", name: "Negative", description: "Use negative axis region only for operator execution" },
];

/// Enum items from `base_pose_types` (value resolved from DNA/RNA headers where possible).
pub static ENUM_BASE_POSE_TYPES: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "XR_BASE_POSE_SCENE_CAMERA", identifier: "SCENE_CAMERA", icon: "0", name: "Scene Camera", description: "Follow the active scene camera to define the VR view's base pose" },
    EnumItem { value: Some(1), value_expr: "XR_BASE_POSE_OBJECT", identifier: "OBJECT", icon: "0", name: "Object", description: "Follow the transformation of an object to define the VR view's base pose" },
    EnumItem { value: Some(2), value_expr: "XR_BASE_POSE_CUSTOM", identifier: "CUSTOM", icon: "0", name: "Custom", description: "Follow a custom transformation to define the VR view's base pose" },
];

/// Enum items from `controller_draw_styles` (value resolved from DNA/RNA headers where possible).
pub static ENUM_CONTROLLER_DRAW_STYLES: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "XR_CONTROLLER_DRAW_DARK", identifier: "DARK", icon: "0", name: "Dark", description: "Draw dark controller" },
    EnumItem { value: Some(1), value_expr: "XR_CONTROLLER_DRAW_LIGHT", identifier: "LIGHT", icon: "0", name: "Light", description: "Draw light controller" },
    EnumItem { value: Some(2), value_expr: "XR_CONTROLLER_DRAW_DARK_RAY", identifier: "DARK_RAY", icon: "0", name: "Dark + Ray", description: "Draw dark controller with aiming axis ray" },
    EnumItem { value: Some(3), value_expr: "XR_CONTROLLER_DRAW_LIGHT_RAY", identifier: "LIGHT_RAY", icon: "0", name: "Light + Ray", description: "Draw light controller with aiming axis ray" },
];

/// Enum items from `viewfinder_hands` (value resolved from DNA/RNA headers where possible).
pub static ENUM_VIEWFINDER_HANDS: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "XR_VIEWFINDER_HAND_LEFT", identifier: "LEFT", icon: "0", name: "Left", description: "Place the viewfinder on the left hand controller" },
    EnumItem { value: Some(1), value_expr: "XR_VIEWFINDER_HAND_RIGHT", identifier: "RIGHT", icon: "0", name: "Right", description: "Place the viewfinder on the right hand controller" },
];

/// Enum items from `viewfinder_modes` (value resolved from DNA/RNA headers where possible).
pub static ENUM_VIEWFINDER_MODES: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "XR_VIEWFINDER_MODE_LIVE", identifier: "LIVE", icon: "ICON_RESTRICT_RENDER_OFF", name: "Live Mode", description: "Capture a shot using the viewfinder" },
    EnumItem { value: Some(1), value_expr: "XR_VIEWFINDER_MODE_PLAYBACK", identifier: "PLAYBACK", icon: "ICON_IMAGE_DATA", name: "Playback Mode", description: "Preview and playback captured shots in the viewfinder" },
    EnumItem { value: Some(2), value_expr: "XR_VIEWFINDER_MODE_CONFIRM", identifier: "CONFIRM", icon: "ICON_CHECKMARK", name: "Confirmation Mode", description: "Confirm user action" },
];

/// Enum items from `viewfinder_live_actions` (value resolved from DNA/RNA headers where possible).
pub static ENUM_VIEWFINDER_LIVE_ACTIONS: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "XR_VIEWFINDER_ACTION_LIVE_LENS", identifier: "LENS", icon: "ICON_VIEW_ZOOM", name: "Focal Length Control", description: "" },
    EnumItem { value: Some(1), value_expr: "XR_VIEWFINDER_ACTION_LIVE_DOF", identifier: "DOF", icon: "ICON_COMMUNITY", name: "Toggle Depth of Field", description: "" },
    EnumItem { value: Some(2), value_expr: "XR_VIEWFINDER_ACTION_LIVE_FOCUS", identifier: "FOCUS", icon: "ICON_PIVOT_BOUNDBOX", name: "Set Focus Point", description: "" },
    EnumItem { value: Some(3), value_expr: "XR_VIEWFINDER_ACTION_LIVE_APERTURE", identifier: "APERTURE", icon: "ICON_PROP_CON", name: "Aperture Control", description: "" },
];

/// Enum items from `viewfinder_playback_actions` (value resolved from DNA/RNA headers where possible).
pub static ENUM_VIEWFINDER_PLAYBACK_ACTIONS: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "XR_VIEWFINDER_ACTION_PB_BROWSE", identifier: "BROWSE", icon: "ICON_RENDERLAYERS", name: "Browse Captured Shots", description: "" },
    EnumItem { value: Some(1), value_expr: "XR_VIEWFINDER_ACTION_PB_PREVIEW", identifier: "PREVIEW", icon: "ICON_OUTLINER_OB_CAMERA", name: "Preview Active Shot in Space", description: "" },
    EnumItem { value: Some(2), value_expr: "XR_VIEWFINDER_ACTION_PB_DELETE", identifier: "DELETE", icon: "ICON_TRASH", name: "Delete Active Shot", description: "" },
];

/// Enum items from `viewfinder_confirm_actions` (value resolved from DNA/RNA headers where possible).
pub static ENUM_VIEWFINDER_CONFIRM_ACTIONS: &[EnumItem] = &[
    EnumItem { value: Some(1), value_expr: "XR_VIEWFINDER_ACTION_CF_CANCEL", identifier: "CANCEL", icon: "ICON_X", name: "Cancel", description: "" },
    EnumItem { value: Some(0), value_expr: "XR_VIEWFINDER_ACTION_CF_CONFIRM", identifier: "CONFIRM", icon: "ICON_CHECKMARK", name: "Confirm", description: "" },
];

// ---------------------------------------------------------------------------
// Runtime behaviour over local XR stand-ins. Without OpenXR every callback
// in this file is a no-op returning a neutral value; the model below
// implements the OpenXR-enabled behaviour over plain data, with the
// session/runtime calls recorded as requests.
// ---------------------------------------------------------------------------

/// Action types (DNA_xr_types.h).
pub const XR_BOOLEAN_INPUT: i32 = 1;
pub const XR_FLOAT_INPUT: i32 = 2;
pub const XR_VECTOR2F_INPUT: i32 = 3;
pub const XR_POSE_INPUT: i32 = 4;
pub const XR_VIBRATION_OUTPUT: i32 = 100;

/// Session flag bits (DNA_xr_types.h).
pub const XR_SESSION_USE_POSITION_TRACKING: i32 = 1 << 0;
pub const XR_SESSION_USE_ABSOLUTE_TRACKING: i32 = 1 << 1;

/// Action/haptic/axis/pose flag bits (DNA_xr_types.h).
pub const XR_ACTION_BIMANUAL: i32 = 1 << 0;
pub const XR_HAPTIC_MATCHUSERPATHS: i32 = 1 << 0;
pub const XR_HAPTIC_PRESS: i32 = 1 << 1;
pub const XR_HAPTIC_RELEASE: i32 = 1 << 2;
pub const XR_HAPTIC_REPEAT: i32 = 1 << 3;
pub const XR_AXIS0_POS: i32 = 1 << 0;
pub const XR_AXIS0_NEG: i32 = 1 << 1;
pub const XR_AXIS1_POS: i32 = 1 << 2;
pub const XR_AXIS1_NEG: i32 = 1 << 3;
pub const XR_POSE_GRIP: i32 = 1 << 0;
pub const XR_POSE_AIM: i32 = 1 << 1;

/// Path buffer limits (DNA_xr_types.h).
pub const XR_MAX_USER_PATH_LENGTH: usize = 64;
pub const XR_MAX_COMPONENT_PATH_LENGTH: usize = 192;

pub fn is_float_action(action_type: i32) -> bool {
    action_type == XR_FLOAT_INPUT || action_type == XR_VECTOR2F_INPUT
}
pub fn is_button_action(action_type: i32) -> bool {
    is_float_action(action_type) || action_type == XR_BOOLEAN_INPUT
}

/// Make `name` unique among `siblings` by appending `.001`, `.002`, ...
/// the way the action-map ensure-unique helpers rename duplicates.
pub fn ensure_unique_name(siblings: &[String], name: &str) -> String {
    if !siblings.iter().any(|sibling| sibling == name) {
        return name.to_string();
    }
    for suffix in 1..1000 {
        let candidate = format!("{name}.{suffix:03}");
        if !siblings.iter().any(|sibling| sibling == &candidate) {
            return candidate;
        }
    }
    name.to_string()
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct XrComponentPath {
    pub path: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct XrActionMapBinding {
    pub name: String,
    pub profile: String,
    pub component_paths: Vec<XrComponentPath>,
    pub axis_flag: i32,
    pub float_threshold: f32,
    pub pose_location: [f32; 3],
    pub pose_rotation: [f32; 3],
}

impl XrActionMapBinding {
    pub fn component_path_new(&mut self, path: &str) -> &XrComponentPath {
        self.component_paths.push(XrComponentPath {
            path: truncate_utf8(path, XR_MAX_COMPONENT_PATH_LENGTH),
        });
        self.component_paths.last().expect("just pushed")
    }
    pub fn component_path_remove(&mut self, path: &str) -> bool {
        match self.component_paths.iter().position(|entry| entry.path == path) {
            Some(index) => {
                self.component_paths.remove(index);
                true
            }
            None => false,
        }
    }
    pub fn component_path_find(&self, path: &str) -> Option<&XrComponentPath> {
        self.component_paths.iter().find(|entry| entry.path == path)
    }
    pub fn component_paths_length(&self) -> usize {
        self.component_paths.len()
    }
    pub fn axis0_region(&self) -> i32 {
        if self.axis_flag & XR_AXIS0_POS != 0 {
            XR_AXIS0_POS
        } else if self.axis_flag & XR_AXIS0_NEG != 0 {
            XR_AXIS0_NEG
        } else {
            0
        }
    }
    pub fn set_axis0_region(&mut self, value: i32) {
        self.axis_flag &= !(XR_AXIS0_POS | XR_AXIS0_NEG);
        self.axis_flag |= value;
    }
    pub fn axis1_region(&self) -> i32 {
        if self.axis_flag & XR_AXIS1_POS != 0 {
            XR_AXIS1_POS
        } else if self.axis_flag & XR_AXIS1_NEG != 0 {
            XR_AXIS1_NEG
        } else {
            0
        }
    }
    pub fn set_axis1_region(&mut self, value: i32) {
        self.axis_flag &= !(XR_AXIS1_POS | XR_AXIS1_NEG);
        self.axis_flag |= value;
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct XrUserPath {
    pub path: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct XrActionMapItem {
    pub name: String,
    pub action_type: i32,
    pub user_paths: Vec<XrUserPath>,
    pub bindings: Vec<XrActionMapBinding>,
    pub op: String,
    pub has_op_properties: bool,
    pub op_flag: i32,
    pub action_flag: i32,
    pub haptic_flag: i32,
    pub pose_flag: i32,
    pub haptic_name: String,
    pub haptic_duration: f32,
    pub haptic_frequency: f32,
    pub haptic_amplitude: f32,
    /// Operator display name resolved from the operator type, when known.
    pub op_display_name: Option<String>,
}

impl XrActionMapItem {
    pub fn user_path_new(&mut self, path: &str) -> &XrUserPath {
        self.user_paths.push(XrUserPath {
            path: truncate_utf8(path, XR_MAX_USER_PATH_LENGTH),
        });
        self.user_paths.last().expect("just pushed")
    }
    pub fn user_path_remove(&mut self, path: &str) -> bool {
        match self.user_paths.iter().position(|entry| entry.path == path) {
            Some(index) => {
                self.user_paths.remove(index);
                true
            }
            None => false,
        }
    }
    pub fn user_path_find(&self, path: &str) -> Option<&XrUserPath> {
        self.user_paths.iter().find(|entry| entry.path == path)
    }
    pub fn user_paths_length(&self) -> usize {
        self.user_paths.len()
    }
    pub fn bindings_length(&self) -> usize {
        self.bindings.len()
    }
    /// New binding, optionally replacing an existing one of the same name.
    pub fn binding_new(&mut self, name: &str, replace_existing: bool) -> &mut XrActionMapBinding {
        if replace_existing {
            self.bindings.retain(|binding| binding.name != name);
        }
        self.bindings.push(XrActionMapBinding {
            name: name.to_string(),
            ..Default::default()
        });
        self.bindings.last_mut().expect("just pushed")
    }
    pub fn binding_new_from_binding(
        &mut self,
        source: &XrActionMapBinding,
    ) -> &mut XrActionMapBinding {
        self.bindings.push(source.clone());
        self.bindings.last_mut().expect("just pushed")
    }
    pub fn binding_remove(&mut self, name: &str) -> Result<(), String> {
        match self.bindings.iter().position(|binding| binding.name == name) {
            Some(index) => {
                self.bindings.remove(index);
                Ok(())
            }
            None => Err(format!(
                "ActionMapBinding '{name}' cannot be removed from '{}'",
                self.name
            )),
        }
    }
    pub fn binding_find(&self, name: &str) -> Option<&XrActionMapBinding> {
        self.bindings.iter().find(|binding| binding.name == name)
    }
    /// Operator name shown in the UI: the operator type's display name
    /// when properties exist and the type is known, else the raw idname,
    /// else empty.
    pub fn op_name(&self) -> &str {
        if self.op.is_empty() {
            return "";
        }
        if self.has_op_properties {
            if let Some(display) = &self.op_display_name {
                return display;
            }
        }
        &self.op
    }
    pub fn op_name_length(&self) -> usize {
        self.op_name().len()
    }
    pub fn bimanual(&self) -> bool {
        self.action_flag & XR_ACTION_BIMANUAL != 0
    }
    pub fn set_bimanual(&mut self, value: bool) {
        set_flag_from_test(&mut self.action_flag, value, XR_ACTION_BIMANUAL);
    }
    pub fn haptic_match_user_paths(&self) -> bool {
        self.haptic_flag & XR_HAPTIC_MATCHUSERPATHS != 0
    }
    pub fn set_haptic_match_user_paths(&mut self, value: bool) {
        set_flag_from_test(&mut self.haptic_flag, value, XR_HAPTIC_MATCHUSERPATHS);
    }
    /// Haptic mode collapses the press/release/repeat bits into one enum
    /// value; press is the default when no mode bit is set.
    pub fn haptic_mode(&self) -> i32 {
        if self.haptic_flag & XR_HAPTIC_RELEASE != 0 {
            if self.haptic_flag & XR_HAPTIC_PRESS != 0 {
                XR_HAPTIC_PRESS | XR_HAPTIC_RELEASE
            } else {
                XR_HAPTIC_RELEASE
            }
        } else if self.haptic_flag & XR_HAPTIC_REPEAT != 0 {
            XR_HAPTIC_REPEAT
        } else {
            XR_HAPTIC_PRESS
        }
    }
    pub fn set_haptic_mode(&mut self, value: i32) {
        self.haptic_flag &= !(XR_HAPTIC_PRESS | XR_HAPTIC_RELEASE | XR_HAPTIC_REPEAT);
        self.haptic_flag |= value;
    }
    pub fn pose_is_controller_grip(&self) -> bool {
        self.pose_flag & XR_POSE_GRIP != 0
    }
    pub fn set_pose_is_controller_grip(&mut self, value: bool) {
        set_flag_from_test(&mut self.pose_flag, value, XR_POSE_GRIP);
    }
    pub fn pose_is_controller_aim(&self) -> bool {
        self.pose_flag & XR_POSE_AIM != 0
    }
    pub fn set_pose_is_controller_aim(&mut self, value: bool) {
        set_flag_from_test(&mut self.pose_flag, value, XR_POSE_AIM);
    }
    /// Rename so the name is unique among sibling items.
    pub fn ensure_unique_name(&mut self, siblings: &[String]) {
        self.name = ensure_unique_name(siblings, &self.name.clone());
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct XrActionMap {
    pub name: String,
    pub items: Vec<XrActionMapItem>,
    pub selected_item: i32,
}

impl XrActionMap {
    pub fn item_new(&mut self, name: &str, replace_existing: bool) -> &mut XrActionMapItem {
        if replace_existing {
            self.items.retain(|item| item.name != name);
        }
        self.items.push(XrActionMapItem {
            name: name.to_string(),
            ..Default::default()
        });
        self.items.last_mut().expect("just pushed")
    }
    pub fn item_new_from_item(&mut self, source: &XrActionMapItem) -> &mut XrActionMapItem {
        self.items.push(source.clone());
        self.items.last_mut().expect("just pushed")
    }
    pub fn item_remove(&mut self, name: &str) -> Result<(), String> {
        match self.items.iter().position(|item| item.name == name) {
            Some(index) => {
                self.items.remove(index);
                Ok(())
            }
            None => Err(format!(
                "ActionMapItem '{name}' cannot be removed from '{}'",
                self.name
            )),
        }
    }
    pub fn item_find(&self, name: &str) -> Option<&XrActionMapItem> {
        self.items.iter().find(|item| item.name == name)
    }
    pub fn items_length(&self) -> usize {
        self.items.len()
    }
    pub fn ensure_unique_name(&mut self, siblings: &[String]) {
        self.name = ensure_unique_name(siblings, &self.name.clone());
    }
}

/// Session settings flag accessors (`XrSessionSettings`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct XrSessionSettings {
    pub flag: i32,
    pub object_type_exclude_viewport: i32,
}

impl XrSessionSettings {
    pub fn use_positional_tracking(&self) -> bool {
        self.flag & XR_SESSION_USE_POSITION_TRACKING != 0
    }
    pub fn set_use_positional_tracking(&mut self, value: bool) {
        set_flag_from_test(&mut self.flag, value, XR_SESSION_USE_POSITION_TRACKING);
    }
    pub fn use_absolute_tracking(&self) -> bool {
        self.flag & XR_SESSION_USE_ABSOLUTE_TRACKING != 0
    }
    pub fn set_use_absolute_tracking(&mut self, value: bool) {
        set_flag_from_test(&mut self.flag, value, XR_SESSION_USE_ABSOLUTE_TRACKING);
    }
}

/// Viewfinder state (`XrViewfinderState` properties are stored here; the
/// getters/setters in this file forward to the session runtime).
#[derive(Debug, Clone, PartialEq)]
pub struct XrViewfinderState {
    pub location: [f32; 3],
    pub orientation: [f32; 4],
    pub capture_dof_enabled: bool,
    pub capture_lens_focal: f32,
    pub capture_dof_fstop: f32,
    pub capture_dof_distance: f32,
    pub playback_show_active_capture_in_space: bool,
    pub active_mode: i32,
    pub active_action_live: i32,
    pub active_action_playback: i32,
    pub active_action_confirm: i32,
    pub flash_count: u32,
    pub focus_indicator: Vec<bool>,
    pub view_smoothing_resets: u32,
}

impl Default for XrViewfinderState {
    fn default() -> Self {
        Self {
            location: [0.0; 3],
            orientation: [1.0, 0.0, 0.0, 0.0],
            capture_dof_enabled: true,
            capture_lens_focal: 1.0,
            capture_dof_fstop: 1.0,
            capture_dof_distance: 1.0,
            playback_show_active_capture_in_space: true,
            active_mode: 0,
            active_action_live: 0,
            active_action_playback: 0,
            active_action_confirm: 0,
            flash_count: 0,
            focus_indicator: Vec::new(),
            view_smoothing_resets: 0,
        }
    }
}

impl XrViewfinderState {
    pub fn trigger_flash(&mut self) {
        self.flash_count += 1;
    }
    pub fn trigger_focus_indicator(&mut self, hit_success: bool) {
        self.focus_indicator.push(hit_success);
    }
    pub fn reset_view_smoothing(&mut self) {
        self.view_smoothing_resets += 1;
    }
}

/// One recorded session request (action set/action/binding creation,
/// haptics, pose resets). The real calls go to the OpenXR runtime.
#[derive(Debug, Clone, PartialEq)]
pub enum XrSessionRequest {
    ResetToBasePose,
    ActionSetCreate { actionmap: String },
    ActionCreate { actionmap: String, action: String },
    ActionBindingCreate { actionmap: String, action: String, profile: String },
    ActiveActionSetSet { name: String },
    ControllerPoseActionsSet { action_set: String, grip: String, aim: String },
    HapticApply { action_set: String, action: String, user_path: Option<String>, duration_msec: i64, frequency: f32, amplitude: f32 },
    HapticStop { action_set: String, action: String, user_path: Option<String> },
}

/// Local stand-in for the XR session state.
#[derive(Debug, Clone, PartialEq)]
pub struct XrSessionState {
    pub running: bool,
    pub runtime_name: String,
    pub actionmaps: Vec<XrActionMap>,
    pub active_actionmap: i32,
    pub selected_actionmap: i32,
    pub viewer_pose_location: [f32; 3],
    pub viewer_pose_rotation: [f32; 4],
    pub nav_location: [f32; 3],
    pub nav_rotation: [f32; 4],
    pub nav_scale: f32,
    pub viewer_scale: f32,
    pub viewfinder: XrViewfinderState,
    pub controller_grip_location: [[f32; 3]; 2],
    pub controller_grip_rotation: [[f32; 4]; 2],
    pub controller_aim_location: [[f32; 3]; 2],
    pub controller_aim_rotation: [[f32; 4]; 2],
    /// Action states by (action set, action, user path).
    pub action_states: Vec<(String, String, String, XrActionState)>,
    pub requests: Vec<XrSessionRequest>,
}

/// Current value of one action, tagged by action type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum XrActionState {
    Boolean(bool),
    Float(f32),
    Vector2([f32; 2]),
}

impl Default for XrSessionState {
    fn default() -> Self {
        Self {
            running: false,
            runtime_name: String::new(),
            actionmaps: Vec::new(),
            active_actionmap: -1,
            selected_actionmap: -1,
            viewer_pose_location: [0.0; 3],
            viewer_pose_rotation: [1.0, 0.0, 0.0, 0.0],
            nav_location: [0.0; 3],
            nav_rotation: [1.0, 0.0, 0.0, 0.0],
            nav_scale: 1.0,
            viewer_scale: 1.0,
            viewfinder: XrViewfinderState::default(),
            controller_grip_location: [[0.0; 3]; 2],
            controller_grip_rotation: [[1.0, 0.0, 0.0, 0.0]; 2],
            controller_aim_location: [[0.0; 3]; 2],
            controller_aim_rotation: [[1.0, 0.0, 0.0, 0.0]; 2],
            action_states: Vec::new(),
            requests: Vec::new(),
        }
    }
}

impl XrSessionState {
    pub fn is_running(&self) -> bool {
        self.running
    }
    pub fn runtime_name(&self) -> &str {
        &self.runtime_name
    }
    pub fn runtime_name_length(&self) -> usize {
        self.runtime_name.len()
    }
    pub fn reset_to_base_pose(&mut self) {
        self.requests.push(XrSessionRequest::ResetToBasePose);
    }
    pub fn actionmaps_length(&self) -> usize {
        self.actionmaps.len()
    }
    pub fn actionmap_new(&mut self, name: &str, replace_existing: bool) -> &mut XrActionMap {
        if replace_existing {
            self.actionmaps.retain(|map| map.name != name);
        }
        self.actionmaps.push(XrActionMap {
            name: name.to_string(),
            ..Default::default()
        });
        self.actionmaps.last_mut().expect("just pushed")
    }
    pub fn actionmap_new_from_actionmap(&mut self, source: &XrActionMap) -> &mut XrActionMap {
        self.actionmaps.push(source.clone());
        self.actionmaps.last_mut().expect("just pushed")
    }
    pub fn actionmap_remove(&mut self, name: &str) -> Result<(), String> {
        match self.actionmaps.iter().position(|map| map.name == name) {
            Some(index) => {
                self.actionmaps.remove(index);
                Ok(())
            }
            None => Err(format!("ActionMap '{name}' cannot be removed")),
        }
    }
    pub fn actionmap_find(&self, name: &str) -> Option<&XrActionMap> {
        self.actionmaps.iter().find(|map| map.name == name)
    }

    pub fn action_set_create(&mut self, actionmap: &XrActionMap) -> bool {
        self.requests.push(XrSessionRequest::ActionSetCreate {
            actionmap: actionmap.name.clone(),
        });
        true
    }
    /// Creating an action fails when the item has no user paths. Button
    /// actions additionally resolve the operator and haptic settings;
    /// that resolution is recorded through the request only.
    pub fn action_create(&mut self, actionmap: &XrActionMap, item: &XrActionMapItem) -> bool {
        if item.user_paths.is_empty() {
            return false;
        }
        self.requests.push(XrSessionRequest::ActionCreate {
            actionmap: actionmap.name.clone(),
            action: item.name.clone(),
        });
        true
    }
    /// Binding creation requires matching user/component path counts.
    pub fn action_binding_create(
        &mut self,
        actionmap: &XrActionMap,
        item: &XrActionMapItem,
        binding: &XrActionMapBinding,
    ) -> bool {
        let user_paths = item.user_paths.len();
        if user_paths < 1 || user_paths != binding.component_paths.len() {
            return false;
        }
        self.requests.push(XrSessionRequest::ActionBindingCreate {
            actionmap: actionmap.name.clone(),
            action: item.name.clone(),
            profile: binding.profile.clone(),
        });
        true
    }
    pub fn active_action_set_set(&mut self, name: &str) -> bool {
        self.requests.push(XrSessionRequest::ActiveActionSetSet {
            name: name.to_string(),
        });
        true
    }
    pub fn controller_pose_actions_set(
        &mut self,
        action_set: &str,
        grip_action: &str,
        aim_action: &str,
    ) -> bool {
        self.requests.push(XrSessionRequest::ControllerPoseActionsSet {
            action_set: action_set.to_string(),
            grip: grip_action.to_string(),
            aim: aim_action.to_string(),
        });
        true
    }
    /// Two-component state vector: boolean/float actions fill the first
    /// component, vector actions fill both, anything else (or an unknown
    /// action) yields zeroes.
    pub fn action_state_get(&self, action_set: &str, action: &str, user_path: &str) -> [f32; 2] {
        for (set, name, path, state) in &self.action_states {
            if set == action_set && name == action && path == user_path {
                return match state {
                    XrActionState::Boolean(value) => [*value as i32 as f32, 0.0],
                    XrActionState::Float(value) => [*value, 0.0],
                    XrActionState::Vector2(value) => *value,
                };
            }
        }
        [0.0, 0.0]
    }
    pub fn haptic_action_apply(
        &mut self,
        action_set: &str,
        action: &str,
        user_path: &str,
        duration: f32,
        frequency: f32,
        amplitude: f32,
    ) -> bool {
        self.requests.push(XrSessionRequest::HapticApply {
            action_set: action_set.to_string(),
            action: action.to_string(),
            // An empty user path means "all paths" upstream.
            user_path: if user_path.is_empty() {
                None
            } else {
                Some(user_path.to_string())
            },
            duration_msec: (duration * 1000.0) as i64,
            frequency,
            amplitude,
        });
        true
    }
    pub fn haptic_action_stop(&mut self, action_set: &str, action: &str, user_path: &str) {
        self.requests.push(XrSessionRequest::HapticStop {
            action_set: action_set.to_string(),
            action: action.to_string(),
            user_path: if user_path.is_empty() {
                None
            } else {
                Some(user_path.to_string())
            },
        });
    }
    pub fn controller_grip_location(&self, index: usize) -> [f32; 3] {
        self.controller_grip_location.get(index).copied().unwrap_or([0.0; 3])
    }
    pub fn controller_grip_rotation(&self, index: usize) -> [f32; 4] {
        self.controller_grip_rotation
            .get(index)
            .copied()
            .unwrap_or([1.0, 0.0, 0.0, 0.0])
    }
    pub fn controller_aim_location(&self, index: usize) -> [f32; 3] {
        self.controller_aim_location.get(index).copied().unwrap_or([0.0; 3])
    }
    pub fn controller_aim_rotation(&self, index: usize) -> [f32; 4] {
        self.controller_aim_rotation
            .get(index)
            .copied()
            .unwrap_or([1.0, 0.0, 0.0, 0.0])
    }
}

/// Euler angles (XYZ order, radians) to a normalized quaternion
/// (w, x, y, z), as used for pose binding orientation.
pub fn euler_to_quat(euler: [f32; 3]) -> [f32; 4] {
    let (sx, cx) = ((euler[0] * 0.5).sin(), (euler[0] * 0.5).cos());
    let (sy, cy) = ((euler[1] * 0.5).sin(), (euler[1] * 0.5).cos());
    let (sz, cz) = ((euler[2] * 0.5).sin(), (euler[2] * 0.5).cos());
    let quat = [
        cx * cy * cz + sx * sy * sz,
        sx * cy * cz - cx * sy * sz,
        cx * sy * cz + sx * cy * sz,
        cx * cy * sz - sx * sy * cz,
    ];
    let len = quat.iter().map(|v| v * v).sum::<f32>().sqrt();
    if len == 0.0 {
        [1.0, 0.0, 0.0, 0.0]
    } else {
        [quat[0] / len, quat[1] / len, quat[2] / len, quat[3] / len]
    }
}

/// Local stand-in for `wmXrActionData` (`XrEventData`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct XrEventData {
    pub action_set: String,
    pub action: String,
    pub user_path: String,
    pub user_path_other: String,
    pub action_type: i32,
    pub state: [f32; 2],
    pub state_other: [f32; 2],
    pub float_threshold: f32,
    pub controller_loc: [f32; 3],
    pub controller_rot: [f32; 4],
    pub controller_loc_other: [f32; 3],
    pub controller_rot_other: [f32; 4],
    pub bimanual: bool,
}

impl XrEventData {
    pub fn action_set_length(&self) -> usize {
        self.action_set.len()
    }
    pub fn action_length(&self) -> usize {
        self.action.len()
    }
    pub fn user_path_length(&self) -> usize {
        self.user_path.len()
    }
    pub fn user_path_other_length(&self) -> usize {
        self.user_path_other.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definitions() {
        assert_eq!(STRUCT_DEFS.len(), 14);
        assert_eq!(properties_of("XrSessionSettings").count(), 27);
        assert_eq!(properties_of("XrActionMapItem").count(), 18);
        assert_eq!(FUNCTION_DEFS.len(), 35);
        let float = enum_item_by_identifier(ENUM_RNA_ENUM_XR_ACTION_TYPES, "FLOAT").unwrap();
        assert_eq!(float.value, Some(XR_FLOAT_INPUT as i64));
        let vibration =
            enum_item_by_identifier(ENUM_RNA_ENUM_XR_ACTION_TYPES, "VIBRATION").unwrap();
        assert_eq!(vibration.value, Some(XR_VIBRATION_OUTPUT as i64));
    }

    #[test]
    fn action_map_hierarchy() {
        let mut session = XrSessionState::default();
        session.actionmap_new("default", false);
        let map = &mut session.actionmaps[0];
        map.item_new("select", false);
        let item = &mut map.items[0];
        item.action_type = XR_FLOAT_INPUT;
        item.user_path_new("/user/hand/left");
        item.binding_new("oculus", false);
        item.bindings[0].component_path_new("/input/trigger/value");
        assert_eq!(item.user_paths_length(), 1);
        assert_eq!(item.bindings[0].component_paths_length(), 1);
        assert!(item.binding_find("oculus").is_some());
        assert!(item.binding_remove("missing").is_err());
        assert!(session.actionmap_find("default").is_some());
        assert!(session.actionmap_remove("missing").is_err());
    }

    #[test]
    fn axis_and_haptic_mode_bits() {
        let mut binding = XrActionMapBinding::default();
        binding.set_axis0_region(XR_AXIS0_NEG);
        assert_eq!(binding.axis0_region(), XR_AXIS0_NEG);
        binding.set_axis0_region(XR_AXIS0_POS);
        assert_eq!(binding.axis_flag & XR_AXIS0_NEG, 0);
        let mut item = XrActionMapItem::default();
        assert_eq!(item.haptic_mode(), XR_HAPTIC_PRESS);
        item.set_haptic_mode(XR_HAPTIC_PRESS | XR_HAPTIC_RELEASE);
        assert_eq!(item.haptic_mode(), XR_HAPTIC_PRESS | XR_HAPTIC_RELEASE);
        item.set_haptic_match_user_paths(true);
        item.set_haptic_mode(XR_HAPTIC_REPEAT);
        assert!(item.haptic_match_user_paths());
        assert_eq!(item.haptic_mode(), XR_HAPTIC_REPEAT);
    }

    #[test]
    fn session_requests_and_state() {
        let mut session = XrSessionState { running: true, ..Default::default() };
        assert!(session.is_running());
        session.actionmap_new("default", false);
        let map = session.actionmaps[0].clone();
        let mut item = XrActionMapItem { name: "select".into(), ..Default::default() };
        assert!(!session.action_create(&map, &item));
        item.user_path_new("/user/hand/left");
        assert!(session.action_create(&map, &item));
        let mut binding = XrActionMapBinding::default();
        assert!(!session.action_binding_create(&map, &item, &binding));
        binding.component_path_new("/input/trigger/value");
        assert!(session.action_binding_create(&map, &item, &binding));
        session.action_states.push((
            "default".into(),
            "select".into(),
            "/user/hand/left".into(),
            XrActionState::Float(0.5),
        ));
        assert_eq!(
            session.action_state_get("default", "select", "/user/hand/left"),
            [0.5, 0.0]
        );
        assert_eq!(session.action_state_get("default", "nope", ""), [0.0, 0.0]);
        session.haptic_action_apply("default", "buzz", "", 0.25, 100.0, 0.5);
        match session.requests.last() {
            Some(XrSessionRequest::HapticApply { user_path, duration_msec, .. }) => {
                assert_eq!(*user_path, None);
                assert_eq!(*duration_msec, 250);
            }
            other => panic!("unexpected request {other:?}"),
        }
    }

    #[test]
    fn unique_names_and_euler() {
        let siblings = vec!["map".to_string(), "map.001".to_string()];
        assert_eq!(ensure_unique_name(&siblings, "map"), "map.002");
        assert_eq!(ensure_unique_name(&siblings, "other"), "other");
        assert_eq!(euler_to_quat([0.0, 0.0, 0.0]), [1.0, 0.0, 0.0, 0.0]);
        let quat = euler_to_quat([0.0, 0.0, std::f32::consts::PI]);
        assert!(quat[0].abs() < 1e-6 && (quat[3] - 1.0).abs() < 1e-6);
    }
}
