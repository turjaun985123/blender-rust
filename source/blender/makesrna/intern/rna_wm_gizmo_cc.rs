// Rust port of upstream Blender file `source/blender/makesrna/intern/rna_wm_gizmo.cc`.
//
// Gizmo and GizmoGroup RNA types: colour/matrix/flag/state accessors, group membership, and script class registration validation.
//
// Upstream commit: 7d892b4e. Write-only conversion phase: this file is
// self-contained, neighbouring types are duplicated locally, and module
// wiring/deduplication happens in a later phase.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_wm_gizmo.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 1496;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Python gizmo/gizmo-group class callbacks, real gizmo-map drawing/selection/keymap handling, final-matrix scale handling in the gizmo library, and RNA runtime registration not wired; callback slots, registration validation and accessors modelled over stand-ins";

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
    StructDef { name: "Gizmos", parent: None, label: "Gizmos", description: "Collection of gizmos", sdna: Some("wmGizmoGroup"), nested: None, icon: None, flags: &[] },
    StructDef { name: "Gizmo", parent: None, label: "Gizmo", description: "Collection of gizmos", sdna: Some("wmGizmo"), nested: None, icon: None, flags: &["refine_func(\"rna_Gizmo_refine\")", "register_funcs(\"rna_Gizmo_register\", \"rna_Gizmo_unregister\", \"rna_Gizmo_instance\")", "translation_context(BLT_I18NCONTEXT_OPERATOR_DEFAULT)"] },
    StructDef { name: "GizmoProperties", parent: None, label: "Gizmo Properties", description: "Input properties of a Gizmo", sdna: None, nested: None, icon: None, flags: &["refine_func(\"rna_GizmoProperties_refine\")", "system_idprops_func(\"rna_GizmoProperties_idprops\")", "no_datablock_idproperties"] },
    StructDef { name: "GizmoGroup", parent: None, label: "GizmoGroup", description: "Storage of an operator being executed, or registered after execution", sdna: Some("wmGizmoGroup"), nested: None, icon: None, flags: &["refine_func(\"rna_GizmoGroup_refine\")", "register_funcs(\"rna_GizmoGroup_register\", \"rna_GizmoGroup_unregister\", \"rna_GizmoGroup_instance\")", "translation_context(BLT_I18NCONTEXT_OPERATOR_DEFAULT)"] },
    StructDef { name: "GizmoGroupProperties", parent: None, label: "Gizmo Group Properties", description: "Input properties of a Gizmo Group", sdna: None, nested: None, icon: None, flags: &["refine_func(\"rna_GizmoGroupProperties_refine\")", "system_idprops_func(\"rna_GizmoGroupProperties_idprops\")", "no_datablock_idproperties"] },
];

pub static PROPERTY_DEFS: &[PropertyDef] = &[
    PropertyDef { struct_name: "Gizmo", identifier: "properties", kind: "pointer", extra_args: "", label: "Properties", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_properties_get"], update: None, struct_type: Some("GizmoProperties"), flags: &["never_null"] },
    PropertyDef { struct_name: "Gizmo", identifier: "bl_idname", kind: "string", extra_args: "", label: "", description: "", sdna: Some("type->idname"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["nullptr", "nullptr", "rna_Gizmo_bl_idname_set"], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "registerable"] },
    PropertyDef { struct_name: "Gizmo", identifier: "group", kind: "pointer", extra_args: "", label: "", description: "Gizmo group this gizmo is a member of", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_group_get"], update: None, struct_type: Some("GizmoGroup"), flags: &["editable(false)"] },
    PropertyDef { struct_name: "Gizmo", identifier: "color", kind: "float_array", extra_args: "3, PROP_COLOR_GAMMA", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_color_get", "rna_Gizmo_color_set"], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "alpha", kind: "float", extra_args: "", label: "Alpha", description: "", sdna: None, range: Some(("0.0f", "1.0f")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_alpha_get", "rna_Gizmo_alpha_set"], update: Some("rna_Gizmo_update_redraw"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "color_highlight", kind: "float_array", extra_args: "3, PROP_COLOR_GAMMA", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_color_hi_get", "rna_Gizmo_color_hi_set"], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "alpha_highlight", kind: "float", extra_args: "", label: "Alpha", description: "", sdna: None, range: Some(("0.0f", "1.0f")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_alpha_hi_get", "rna_Gizmo_alpha_hi_set"], update: Some("rna_Gizmo_update_redraw"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "matrix_space", kind: "float_array", extra_args: "{4, 4}, PROP_MATRIX", label: "Space Matrix", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_matrix_space_get", "rna_Gizmo_matrix_space_set"], update: Some("rna_Gizmo_update_redraw"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "matrix_basis", kind: "float_array", extra_args: "{4, 4}, PROP_MATRIX", label: "Basis Matrix", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_matrix_basis_get", "rna_Gizmo_matrix_basis_set"], update: Some("rna_Gizmo_update_redraw"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "matrix_offset", kind: "float_array", extra_args: "{4, 4}, PROP_MATRIX", label: "Offset Matrix", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_matrix_offset_get", "rna_Gizmo_matrix_offset_set"], update: Some("rna_Gizmo_update_redraw"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "matrix_world", kind: "float_array", extra_args: "{4, 4}, PROP_MATRIX", label: "Final World Matrix", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_matrix_world_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Gizmo", identifier: "scale_basis", kind: "float", extra_args: "", label: "Scale Basis", description: "", sdna: None, range: Some(("0.0f", "FLT_MAX")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_scale_basis_get", "rna_Gizmo_scale_basis_set"], update: Some("rna_Gizmo_update_redraw"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "line_width", kind: "float", extra_args: "PROP_PIXEL", label: "Line Width", description: "", sdna: None, range: Some(("0.0f", "FLT_MAX")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_line_width_get", "rna_Gizmo_line_width_set"], update: Some("rna_Gizmo_update_redraw"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "select_bias", kind: "float", extra_args: "", label: "Select Bias", description: "Depth bias used for selection", sdna: None, range: Some(("-FLT_MAX", "FLT_MAX")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_select_bias_get", "rna_Gizmo_select_bias_set"], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "hide", kind: "bool", extra_args: "", label: "Hide", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_flag_hide_get", "rna_Gizmo_flag_hide_set"], update: Some("rna_Gizmo_update_redraw"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "hide_select", kind: "bool", extra_args: "", label: "Hide Select", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_flag_hide_select_get", "rna_Gizmo_flag_hide_select_set"], update: Some("rna_Gizmo_update_redraw"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "hide_keymap", kind: "bool", extra_args: "", label: "Hide Keymap", description: "Ignore the key-map for this gizmo", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_flag_hide_keymap_get", "rna_Gizmo_flag_hide_keymap_set"], update: Some("rna_Gizmo_update_redraw"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "use_grab_cursor", kind: "bool", extra_args: "", label: "Grab Cursor", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_flag_use_grab_cursor_get", "rna_Gizmo_flag_use_grab_cursor_set"], update: Some("rna_Gizmo_update_redraw"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "use_draw_hover", kind: "bool", extra_args: "", label: "Show Hover", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_flag_use_draw_hover_get", "rna_Gizmo_flag_use_draw_hover_set"], update: Some("rna_Gizmo_update_redraw"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "use_draw_modal", kind: "bool", extra_args: "", label: "Show Active", description: "Show while dragging", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_flag_use_draw_modal_get", "rna_Gizmo_flag_use_draw_modal_set"], update: Some("rna_Gizmo_update_redraw"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "use_draw_value", kind: "bool", extra_args: "", label: "Show Value", description: "Show an indicator for the current value while dragging", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_flag_use_draw_value_get", "rna_Gizmo_flag_use_draw_value_set"], update: Some("rna_Gizmo_update_redraw"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "use_draw_offset_scale", kind: "bool", extra_args: "", label: "Scale Offset", description: "Scale the offset matrix (use to apply screen-space offset)", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_flag_use_draw_offset_scale_get", "rna_Gizmo_flag_use_draw_offset_scale_set"], update: Some("rna_Gizmo_update_redraw"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "use_draw_scale", kind: "bool", extra_args: "", label: "Scale", description: "Use scale when calculating the matrix", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("true"), enum_items: None, funcs: &["rna_Gizmo_flag_use_draw_scale_get", "rna_Gizmo_flag_use_draw_scale_set"], update: Some("rna_Gizmo_update_redraw"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "use_select_background", kind: "bool", extra_args: "", label: "Select Background", description: "Don't write into the depth buffer", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_flag_use_select_background_get", "rna_Gizmo_flag_use_select_background_set"], update: Some("rna_Gizmo_update_redraw"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "use_operator_tool_properties", kind: "bool", extra_args: "", label: "Tool Property Init", description: "Merge active tool properties on activation (does not overwrite existing)", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_flag_use_operator_tool_properties_get", "rna_Gizmo_flag_use_operator_tool_properties_set"], update: Some("rna_Gizmo_update_redraw"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "use_event_handle_all", kind: "bool", extra_args: "", label: "Handle All Events", description: "When highlighted, do not pass events through to be handled by other keymaps", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_flag_use_event_handle_all_get", "rna_Gizmo_flag_use_event_handle_all_set"], update: Some("rna_Gizmo_update_redraw"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "use_tooltip", kind: "bool", extra_args: "", label: "Use Tooltip", description: "Use tooltips when hovering over this gizmo", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("true"), enum_items: None, funcs: &["rna_Gizmo_flag_use_tooltip_get", "rna_Gizmo_flag_use_tooltip_set"], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "use_undo", kind: "bool", extra_args: "", label: "Use Undo", description: "Push an undo step after each use of the gizmo", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("false"), enum_items: None, funcs: &["rna_Gizmo_flag_use_undo_get", "rna_Gizmo_flag_use_undo_set"], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "Gizmo", identifier: "is_highlight", kind: "bool", extra_args: "", label: "Highlight", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_state_is_highlight_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Gizmo", identifier: "is_modal", kind: "bool", extra_args: "", label: "Highlight", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_state_is_modal_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "Gizmo", identifier: "select", kind: "bool", extra_args: "", label: "Select", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_Gizmo_state_select_get", "rna_Gizmo_state_select_set"], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "GizmoGroup", identifier: "bl_idname", kind: "string", extra_args: "", label: "", description: "", sdna: Some("type->idname"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["nullptr", "nullptr", "rna_GizmoGroup_bl_idname_set"], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "registerable", "name_property"] },
    PropertyDef { struct_name: "GizmoGroup", identifier: "bl_label", kind: "string", extra_args: "", label: "", description: "", sdna: Some("type->name"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["nullptr", "nullptr", "rna_GizmoGroup_bl_label_set"], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "registerable"] },
    PropertyDef { struct_name: "GizmoGroup", identifier: "bl_space_type", kind: "enum", extra_args: "", label: "Space Type", description: "The space where the panel is going to be used in", sdna: Some("type->gzmap_params.spaceid"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_space_type_items"), funcs: &[], update: None, struct_type: None, flags: &["registerable"] },
    PropertyDef { struct_name: "GizmoGroup", identifier: "bl_region_type", kind: "enum", extra_args: "", label: "Region Type", description: "The region where the panel is going to be used in", sdna: Some("type->gzmap_params.regionid"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_region_type_items"), funcs: &[], update: None, struct_type: None, flags: &["registerable"] },
    PropertyDef { struct_name: "GizmoGroup", identifier: "bl_owner_id", kind: "string", extra_args: "", label: "", description: "", sdna: Some("type->owner_id"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["registerable_optional"] },
    PropertyDef { struct_name: "GizmoGroup", identifier: "bl_options", kind: "enum_flag", extra_args: "", label: "Options", description: "Options for this operator type", sdna: Some("type->flag"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("gizmogroup_flag_items"), funcs: &[], update: None, struct_type: None, flags: &["registerable_optional"] },
    PropertyDef { struct_name: "GizmoGroup", identifier: "name", kind: "string", extra_args: "", label: "Name", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_GizmoGroup_name_get", "rna_GizmoGroup_name_length"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "GizmoGroup", identifier: "gizmos", kind: "collection", extra_args: "", label: "Gizmos", description: "List of gizmos in the Gizmo Map", sdna: Some("gizmos"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_GizmoGroup_gizmos_begin", "rna_iterator_listbase_next", "rna_iterator_listbase_end", "rna_iterator_listbase_get"], update: None, struct_type: Some("Gizmo"), flags: &[] },
];

pub static FUNCTION_DEFS: &[FunctionDef] = &[
    FunctionDef { struct_name: "Gizmos", identifier: "new", callback: "rna_GizmoGroup_gizmo_new", description: "Add gizmo", flags: &["use_reports"], parameters: &[
        PropertyDef { struct_name: "Gizmos", identifier: "type", kind: "string", extra_args: "", label: "", description: "Gizmo identifier", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("\"Type\""), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "Gizmos", identifier: "gizmo", kind: "pointer", extra_args: "", label: "", description: "New gizmo", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Gizmo"), flags: &["never_null", "function_return"] },
    ] },
    FunctionDef { struct_name: "Gizmos", identifier: "remove", callback: "rna_GizmoGroup_gizmo_remove", description: "Delete gizmo", flags: &["use_context"], parameters: &[
        PropertyDef { struct_name: "Gizmos", identifier: "gizmo", kind: "pointer", extra_args: "", label: "", description: "New gizmo", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Gizmo"), flags: &["never_null", "required"] },
    ] },
    FunctionDef { struct_name: "Gizmos", identifier: "clear", callback: "rna_GizmoGroup_gizmo_clear", description: "Delete all gizmos", flags: &["use_context"], parameters: &[
    ] },
    FunctionDef { struct_name: "Gizmo", identifier: "draw", callback: "", description: "", flags: &["registerable"], parameters: &[
        PropertyDef { struct_name: "Gizmo", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
    ] },
    FunctionDef { struct_name: "Gizmo", identifier: "draw_select", callback: "", description: "", flags: &["registerable_optional"], parameters: &[
        PropertyDef { struct_name: "Gizmo", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "Gizmo", identifier: "select_id", kind: "int", extra_args: "", label: "", description: "", sdna: None, range: Some(("0", "INT_MAX")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    ] },
    FunctionDef { struct_name: "Gizmo", identifier: "test_select", callback: "", description: "", flags: &["registerable_optional"], parameters: &[
        PropertyDef { struct_name: "Gizmo", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "Gizmo", identifier: "location", kind: "int_array", extra_args: "2", label: "Location", description: "Region coordinates", sdna: None, range: Some(("INT_MIN", "INT_MAX")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "Gizmo", identifier: "intersect_id", kind: "int", extra_args: "", label: "", description: "Use -1 to skip this gizmo", sdna: None, range: Some(("-1", "INT_MAX")), soft_range: None, step: None, precision: None, default_value: Some("-1"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "Gizmo", identifier: "modal", callback: "", description: "", flags: &["registerable_optional", "allow_write"], parameters: &[
        PropertyDef { struct_name: "Gizmo", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "Gizmo", identifier: "event", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Event"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "Gizmo", identifier: "tweak", kind: "enum_flag", extra_args: "", label: "Tweak", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("tweak_actions"), funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "Gizmo", identifier: "result", kind: "enum_flag", extra_args: "", label: "result", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("OPERATOR_FINISHED"), enum_items: Some("rna_enum_operator_return_items"), funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "Gizmo", identifier: "setup", callback: "", description: "", flags: &["registerable_optional", "allow_write"], parameters: &[
    ] },
    FunctionDef { struct_name: "Gizmo", identifier: "invoke", callback: "", description: "", flags: &["registerable_optional", "allow_write"], parameters: &[
        PropertyDef { struct_name: "Gizmo", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "Gizmo", identifier: "event", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Event"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "Gizmo", identifier: "result", kind: "enum_flag", extra_args: "", label: "result", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("OPERATOR_FINISHED"), enum_items: Some("rna_enum_operator_return_items"), funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "Gizmo", identifier: "exit", callback: "", description: "", flags: &["registerable_optional", "allow_write"], parameters: &[
        PropertyDef { struct_name: "Gizmo", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "Gizmo", identifier: "cancel", kind: "bool", extra_args: "", label: "Cancel, otherwise confirm", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
    ] },
    FunctionDef { struct_name: "Gizmo", identifier: "select_refresh", callback: "", description: "", flags: &["registerable_optional", "allow_write"], parameters: &[
    ] },
    FunctionDef { struct_name: "GizmoGroup", identifier: "poll", callback: "", description: "Test if the gizmo group can be called or not", flags: &["no_self", "registerable_optional"], parameters: &[
        PropertyDef { struct_name: "GizmoGroup", identifier: "visible", kind: "bool", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
        PropertyDef { struct_name: "GizmoGroup", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
    ] },
    FunctionDef { struct_name: "GizmoGroup", identifier: "setup_keymap", callback: "", description: "Initialize keymaps for this gizmo group, use fallback keymap when not present", flags: &["no_self", "registerable_optional"], parameters: &[
        PropertyDef { struct_name: "GizmoGroup", identifier: "keyconfig", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyConfig"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "GizmoGroup", identifier: "keymap", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMap"), flags: &["never_null", "function_return"] },
    ] },
    FunctionDef { struct_name: "GizmoGroup", identifier: "setup", callback: "", description: "Create gizmos function for the gizmo group", flags: &["registerable"], parameters: &[
        PropertyDef { struct_name: "GizmoGroup", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
    ] },
    FunctionDef { struct_name: "GizmoGroup", identifier: "refresh", callback: "", description: "Refresh data (called on common state changes such as selection)", flags: &["registerable_optional"], parameters: &[
        PropertyDef { struct_name: "GizmoGroup", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
    ] },
    FunctionDef { struct_name: "GizmoGroup", identifier: "draw_prepare", callback: "", description: "Run before each redraw", flags: &["registerable_optional"], parameters: &[
        PropertyDef { struct_name: "GizmoGroup", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
    ] },
    FunctionDef { struct_name: "GizmoGroup", identifier: "invoke_prepare", callback: "", description: "Run before invoke", flags: &["registerable_optional"], parameters: &[
        PropertyDef { struct_name: "GizmoGroup", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "GizmoGroup", identifier: "gizmo", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Gizmo"), flags: &["never_null", "required"] },
    ] },
];

/// Enum items from `tweak_actions` (value resolved from DNA/RNA headers where possible).
pub static ENUM_TWEAK_ACTIONS: &[EnumItem] = &[
    EnumItem { value: Some(1), value_expr: "WM_GIZMO_TWEAK_PRECISE", identifier: "PRECISE", icon: "0", name: "Precise", description: "" },
    EnumItem { value: Some(2), value_expr: "WM_GIZMO_TWEAK_SNAP", identifier: "SNAP", icon: "0", name: "Snap", description: "" },
];

/// Enum items from `gizmogroup_flag_items` (value resolved from DNA/RNA headers where possible).
pub static ENUM_GIZMOGROUP_FLAG_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(1), value_expr: "WM_GIZMOGROUPTYPE_3D", identifier: "3D", icon: "0", name: "3D", description: "Use in 3D viewport" },
    EnumItem { value: Some(2), value_expr: "WM_GIZMOGROUPTYPE_SCALE", identifier: "SCALE", icon: "0", name: "Scale", description: "Scale to respect zoom (otherwise zoom independent display size)" },
    EnumItem { value: Some(4), value_expr: "WM_GIZMOGROUPTYPE_DEPTH_3D", identifier: "DEPTH_3D", icon: "0", name: "Depth 3D", description: "Supports culled depth by other objects in the view" },
    EnumItem { value: Some(8), value_expr: "WM_GIZMOGROUPTYPE_SELECT", identifier: "SELECT", icon: "0", name: "Select", description: "Supports selection" },
    EnumItem { value: Some(16), value_expr: "WM_GIZMOGROUPTYPE_PERSISTENT", identifier: "PERSISTENT", icon: "0", name: "Persistent", description: "" },
    EnumItem { value: Some(32), value_expr: "WM_GIZMOGROUPTYPE_DRAW_MODAL_ALL", identifier: "SHOW_MODAL_ALL", icon: "0", name: "Show Modal All", description: "Show all while interacting, as well as this group when another is being interacted with" },
    EnumItem { value: Some(64), value_expr: "WM_GIZMOGROUPTYPE_DRAW_MODAL_EXCLUDE", identifier: "EXCLUDE_MODAL", icon: "0", name: "Exclude Modal", description: "Show all except this group while interacting" },
    EnumItem { value: Some(128), value_expr: "WM_GIZMOGROUPTYPE_TOOL_INIT", identifier: "TOOL_INIT", icon: "0", name: "Tool Init", description: "Postpone running until tool operator run (when used with a tool)" },
    EnumItem { value: Some(256), value_expr: "WM_GIZMOGROUPTYPE_TOOL_FALLBACK_KEYMAP", identifier: "TOOL_FALLBACK_KEYMAP", icon: "0", name: "Use fallback tools keymap", description: "Add fallback tools keymap to this gizmo type" },
    EnumItem { value: Some(1024), value_expr: "WM_GIZMOGROUPTYPE_VR_REDRAWS", identifier: "VR_REDRAWS", icon: "0", name: "VR Redraws", description: "The gizmos are made for use with virtual reality sessions and require special redraw management" },
];

// ---------------------------------------------------------------------------
// Runtime behaviour over local gizmo stand-ins: flag/state accessors,
// registration validation, and group membership. Python class callbacks
// and real drawing/selection belong to later phases; the callback slots
// and their ordering are modelled here.
// ---------------------------------------------------------------------------

/// `wmGizmo.flag` bits (WM_gizmo_types.hh).
pub const WM_GIZMO_DRAW_HOVER: i32 = 1 << 0;
pub const WM_GIZMO_DRAW_MODAL: i32 = 1 << 1;
pub const WM_GIZMO_DRAW_VALUE: i32 = 1 << 2;
pub const WM_GIZMO_HIDDEN: i32 = 1 << 3;
pub const WM_GIZMO_HIDDEN_SELECT: i32 = 1 << 4;
pub const WM_GIZMO_HIDDEN_KEYMAP: i32 = 1 << 5;
pub const WM_GIZMO_DRAW_OFFSET_SCALE: i32 = 1 << 6;
pub const WM_GIZMO_DRAW_NO_SCALE: i32 = 1 << 7;
pub const WM_GIZMO_MOVE_CURSOR: i32 = 1 << 8;
pub const WM_GIZMO_SELECT_BACKGROUND: i32 = 1 << 9;
pub const WM_GIZMO_OPERATOR_TOOL_INIT: i32 = 1 << 10;
pub const WM_GIZMO_EVENT_HANDLE_ALL: i32 = 1 << 11;
pub const WM_GIZMO_NO_TOOLTIP: i32 = 1 << 12;
pub const WM_GIZMO_NEEDS_UNDO: i32 = 1 << 13;

/// `wmGizmo.state` bits (WM_gizmo_types.hh).
pub const WM_GIZMO_STATE_HIGHLIGHT: i32 = 1 << 0;
pub const WM_GIZMO_STATE_MODAL: i32 = 1 << 1;
pub const WM_GIZMO_STATE_SELECT: i32 = 1 << 2;

/// `wmGizmoGroupType.flag` bits (WM_gizmo_types.hh).
pub const WM_GIZMOGROUPTYPE_3D: i32 = 1 << 0;
pub const WM_GIZMOGROUPTYPE_PERSISTENT: i32 = 1 << 4;

/// Tweak flag bits passed to the modal callback.
pub const WM_GIZMO_TWEAK_PRECISE: i32 = 1 << 0;
pub const WM_GIZMO_TWEAK_SNAP: i32 = 1 << 1;

pub const MAX_NAME: usize = 64;

/// Callback slots a registered gizmo class may provide, in the order the
/// registration code probes them.
pub const GIZMO_CALLBACKS: [&str; 8] = [
    "draw",
    "draw_select",
    "test_select",
    "modal",
    "setup",
    "invoke",
    "exit",
    "select_refresh",
];

/// Callback slots a registered gizmo-group class may provide, in probe
/// order.
pub const GIZMO_GROUP_CALLBACKS: [&str; 6] = [
    "poll",
    "setup_keymap",
    "setup",
    "refresh",
    "draw_prepare",
    "invoke_prepare",
];

/// A gizmo type as registration sees it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GizmoType {
    pub idname: String,
    /// Name of the refined RNA struct, when the type was registered from
    /// a script class; `None` for built-in types without one.
    pub rna_struct: Option<String>,
    pub callbacks: Vec<&'static str>,
    pub builtin: bool,
}

/// Local stand-in for `wmGizmo`.
#[derive(Debug, Clone, PartialEq)]
pub struct Gizmo {
    pub type_idname: String,
    pub type_rna_struct: Option<String>,
    pub parent_group: Option<String>,
    pub properties_id: Option<u64>,
    pub color: [f32; 4],
    pub color_hi: [f32; 4],
    pub matrix_space: [f32; 16],
    pub matrix_basis: [f32; 16],
    pub matrix_offset: [f32; 16],
    pub scale_basis: f32,
    pub line_width: f32,
    pub select_bias: f32,
    pub flag: i32,
    pub state: i32,
    pub do_draw: bool,
    /// Selection changes requested through `state_select` are applied by
    /// the gizmo map; recorded here in request order.
    pub select_requests: Vec<bool>,
}

impl Default for Gizmo {
    fn default() -> Self {
        Self {
            type_idname: String::new(),
            type_rna_struct: None,
            parent_group: None,
            properties_id: None,
            color: [0.0; 4],
            color_hi: [0.0; 4],
            matrix_space: [0.0; 16],
            matrix_basis: [0.0; 16],
            matrix_offset: [0.0; 16],
            scale_basis: 0.0,
            line_width: 0.0,
            select_bias: 0.0,
            flag: 0,
            state: 0,
            do_draw: false,
            select_requests: Vec::new(),
        }
    }
}

macro_rules! flag_accessors {
    ($($get:ident, $set:ident, $bit:expr, $neg:expr);* $(;)?) => {
        $(
            pub fn $get(&self) -> bool {
                (self.flag & $bit != 0) != $neg
            }
            pub fn $set(&mut self, value: bool) {
                set_flag_from_test(&mut self.flag, value != $neg, $bit);
            }
        )*
    };
}

impl Gizmo {
    /// Setting `bl_idname` only works while it is still empty (during
    /// class registration); afterwards it is an error.
    pub fn set_bl_idname(&mut self, value: &str) -> Result<(), String> {
        if self.type_idname.is_empty() {
            self.type_idname = truncate_utf8(value, MAX_NAME);
            Ok(())
        } else {
            Err("setting the bl_idname on a non-builtin operator".to_string())
        }
    }
    /// Update callback shared by the redraw-tagging properties.
    pub fn update_redraw(&mut self) {
        self.do_draw = true;
    }
    /// Refined struct name for this gizmo's properties pointer.
    pub fn refine(&self) -> &str {
        self.type_rna_struct.as_deref().unwrap_or("Gizmo")
    }

    pub fn color_rgb(&self) -> [f32; 3] {
        [self.color[0], self.color[1], self.color[2]]
    }
    pub fn set_color_rgb(&mut self, rgb: [f32; 3]) {
        self.color[..3].copy_from_slice(&rgb);
    }
    pub fn color_hi_rgb(&self) -> [f32; 3] {
        [self.color_hi[0], self.color_hi[1], self.color_hi[2]]
    }
    pub fn set_color_hi_rgb(&mut self, rgb: [f32; 3]) {
        self.color_hi[..3].copy_from_slice(&rgb);
    }
    pub fn alpha(&self) -> f32 {
        self.color[3]
    }
    pub fn set_alpha(&mut self, value: f32) {
        self.color[3] = value;
    }
    pub fn alpha_hi(&self) -> f32 {
        self.color_hi[3]
    }
    pub fn set_alpha_hi(&mut self, value: f32) {
        self.color_hi[3] = value;
    }
    /// Final world matrix. The real calculation composes space, basis and
    /// offset matrices with scale handling in the gizmo library; the
    /// composition order (space * basis * offset, column-major) is kept
    /// here.
    pub fn matrix_world(&self) -> [f32; 16] {
        mat4_mul(&mat4_mul(&self.matrix_space, &self.matrix_basis), &self.matrix_offset)
    }

    flag_accessors! {
        use_draw_hover, set_use_draw_hover, WM_GIZMO_DRAW_HOVER, false;
        use_draw_modal, set_use_draw_modal, WM_GIZMO_DRAW_MODAL, false;
        use_draw_value, set_use_draw_value, WM_GIZMO_DRAW_VALUE, false;
        use_draw_offset_scale, set_use_draw_offset_scale, WM_GIZMO_DRAW_OFFSET_SCALE, false;
        use_draw_scale, set_use_draw_scale, WM_GIZMO_DRAW_NO_SCALE, true;
        hide, set_hide, WM_GIZMO_HIDDEN, false;
        hide_select, set_hide_select, WM_GIZMO_HIDDEN_SELECT, false;
        hide_keymap, set_hide_keymap, WM_GIZMO_HIDDEN_KEYMAP, false;
        use_grab_cursor, set_use_grab_cursor, WM_GIZMO_MOVE_CURSOR, false;
        use_select_background, set_use_select_background, WM_GIZMO_SELECT_BACKGROUND, false;
        use_operator_tool_properties, set_use_operator_tool_properties, WM_GIZMO_OPERATOR_TOOL_INIT, false;
        use_event_handle_all, set_use_event_handle_all, WM_GIZMO_EVENT_HANDLE_ALL, false;
        use_tooltip, set_use_tooltip, WM_GIZMO_NO_TOOLTIP, true;
        use_undo, set_use_undo, WM_GIZMO_NEEDS_UNDO, false;
    }

    pub fn state_is_highlight(&self) -> bool {
        self.state & WM_GIZMO_STATE_HIGHLIGHT != 0
    }
    pub fn state_is_modal(&self) -> bool {
        self.state & WM_GIZMO_STATE_MODAL != 0
    }
    pub fn state_select(&self) -> bool {
        self.state & WM_GIZMO_STATE_SELECT != 0
    }
    pub fn set_state_select(&mut self, value: bool) {
        self.select_requests.push(value);
        set_flag_from_test(&mut self.state, value, WM_GIZMO_STATE_SELECT);
    }
}

/// Column-major 4x4 multiply: `a * b`.
pub fn mat4_mul(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut out = [0.0f32; 16];
    for col in 0..4 {
        for row in 0..4 {
            let mut sum = 0.0;
            for k in 0..4 {
                sum += a[k * 4 + row] * b[col * 4 + k];
            }
            out[col * 4 + row] = sum;
        }
    }
    out
}

pub fn mat4_identity() -> [f32; 16] {
    let mut m = [0.0f32; 16];
    m[0] = 1.0;
    m[5] = 1.0;
    m[10] = 1.0;
    m[15] = 1.0;
    m
}

/// Find the gizmo owning a properties group, searching screens, areas,
/// regions and groups in order. Modelled as a flat search over
/// (screen, area, region, group, gizmo) tuples in traversal order.
pub fn find_gizmo_by_properties<'a>(
    gizmos: impl IntoIterator<Item = &'a Gizmo>,
    properties_id: u64,
) -> Option<&'a Gizmo> {
    gizmos
        .into_iter()
        .find(|gizmo| gizmo.properties_id == Some(properties_id))
}

/// A gizmo-group type as registration sees it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GizmoGroupType {
    pub idname: String,
    pub name: String,
    pub flag: i32,
    pub rna_struct: Option<String>,
    pub callbacks: Vec<&'static str>,
    pub builtin: bool,
    pub space_id: i32,
    pub region_id: i32,
    pub owner_id: String,
}

/// Local stand-in for `wmGizmoGroup`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GizmoGroup {
    pub type_idname: String,
    pub type_name: String,
    pub type_flag: i32,
    pub type_rna_struct: Option<String>,
    pub gizmos: Vec<Gizmo>,
}

impl GizmoGroup {
    pub fn name(&self) -> &str {
        &self.type_name
    }
    pub fn name_length(&self) -> usize {
        self.type_name.len()
    }
    pub fn set_bl_idname(&mut self, value: &str) -> Result<(), String> {
        if self.type_idname.is_empty() {
            self.type_idname = truncate_utf8(value, MAX_NAME);
            Ok(())
        } else {
            Err("setting the bl_idname on a non-builtin operator".to_string())
        }
    }
    pub fn set_bl_label(&mut self, value: &str) -> Result<(), String> {
        if self.type_name.is_empty() {
            self.type_name = truncate_utf8(value, MAX_NAME);
            Ok(())
        } else {
            Err("setting the bl_label on a non-builtin operator".to_string())
        }
    }
    pub fn refine(&self) -> &str {
        self.type_rna_struct.as_deref().unwrap_or("GizmoGroup")
    }
    /// `rna_GizmoGroup_gizmo_new`: the type must exist, and a non-3D group
    /// rejects gizmo types that only provide `draw_select` (selection in
    /// 2D groups goes through `test_select`).
    pub fn gizmo_new(&mut self, idname: &str, known_types: &[GizmoType]) -> Result<&Gizmo, String> {
        let gizmo_type = match known_types.iter().find(|ty| ty.idname == idname) {
            Some(ty) => ty,
            None => return Err(format!("GizmoType '{idname}' not known")),
        };
        if self.type_flag & WM_GIZMOGROUPTYPE_3D == 0
            && !gizmo_type.callbacks.contains(&"test_select")
            && gizmo_type.callbacks.contains(&"draw_select")
        {
            return Err(format!(
                "GizmoType '{idname}' is for a 3D gizmo-group. The 'draw_select' callback is set where only 'test_select' will be used."
            ));
        }
        self.gizmos.push(Gizmo {
            type_idname: idname.to_string(),
            parent_group: Some(self.type_idname.clone()),
            ..Default::default()
        });
        Ok(self.gizmos.last().expect("just pushed"))
    }
    pub fn gizmo_remove(&mut self, index: usize) -> Option<Gizmo> {
        if index < self.gizmos.len() {
            Some(self.gizmos.remove(index))
        } else {
            None
        }
    }
    pub fn gizmo_clear(&mut self) {
        self.gizmos.clear();
    }
}

/// Registration outcome shared by gizmo and gizmo-group classes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegisterOutcome {
    Registered { struct_name: String, replaced_previous: bool },
    Failed(String),
}

/// Validate a gizmo class registration the way `rna_Gizmo_register` does:
/// identifier length, previous registration handling, struct-name
/// availability. `existing` is the currently registered type with the same
/// `bl_idname`, if any; `struct_name_available` reports whether the RNA
/// struct name is free.
pub fn validate_gizmo_registration(
    identifier: &str,
    bl_idname: &str,
    existing: Option<&GizmoType>,
    struct_name_available: bool,
) -> RegisterOutcome {
    if identifier.len() >= MAX_NAME {
        return RegisterOutcome::Failed(format!(
            "Registering gizmo class: '{identifier}' is too long, maximum length is {MAX_NAME}"
        ));
    }
    let mut replaced_previous = false;
    if let Some(previous) = existing {
        if previous.rna_struct.is_none() || previous.builtin {
            let reason = if previous.rna_struct.is_some() {
                "is built-in"
            } else {
                "could not be unregistered"
            };
            return RegisterOutcome::Failed(format!(
                "Registering gizmo class: '{identifier}', bl_idname '{bl_idname}' {reason}"
            ));
        }
        replaced_previous = true;
    }
    if !struct_name_available {
        return RegisterOutcome::Failed(format!(
            "Registering gizmo class: '{bl_idname}' is already registered"
        ));
    }
    RegisterOutcome::Registered {
        struct_name: bl_idname.to_string(),
        replaced_previous,
    }
}

/// Validate a gizmo-group class registration (`rna_GizmoGroup_register`):
/// as gizmo registration, plus the area must support gizmos.
pub fn validate_gizmo_group_registration(
    identifier: &str,
    bl_idname: &str,
    existing: Option<&GizmoGroupType>,
    struct_name_available: bool,
    area_supports_gizmos: bool,
) -> RegisterOutcome {
    if identifier.len() >= MAX_NAME {
        return RegisterOutcome::Failed(format!(
            "Registering gizmogroup class: '{identifier}' is too long, maximum length is {MAX_NAME}"
        ));
    }
    if !area_supports_gizmos {
        return RegisterOutcome::Failed(
            "Registering gizmogroup class: area type does not support gizmos".to_string(),
        );
    }
    let mut replaced_previous = false;
    if let Some(previous) = existing {
        if previous.rna_struct.is_none() || previous.builtin {
            let reason = if previous.rna_struct.is_some() {
                "is built-in"
            } else {
                "could not be unregistered"
            };
            return RegisterOutcome::Failed(format!(
                "Registering gizmogroup class: '{identifier}', bl_idname '{bl_idname}' {reason}"
            ));
        }
        replaced_previous = true;
    }
    if !struct_name_available {
        return RegisterOutcome::Failed(format!(
            "Registering gizmogroup class: '{bl_idname}' is already registered"
        ));
    }
    RegisterOutcome::Registered {
        struct_name: bl_idname.to_string(),
        replaced_previous,
    }
}

/// Which callback slots are filled, given the methods a class defines.
/// Unknown method names are ignored, as validation only probes the known
/// slots.
pub fn filled_callbacks<'a>(slots: &[&'a str], defined: &[&str]) -> Vec<&'a str> {
    slots
        .iter()
        .copied()
        .filter(|slot| defined.contains(slot))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definitions() {
        assert_eq!(STRUCT_DEFS.len(), 5);
        assert_eq!(properties_of("Gizmo").count(), 31);
        assert_eq!(properties_of("GizmoGroup").count(), 8);
        assert_eq!(FUNCTION_DEFS.len(), 17);
        let tweak = enum_item_by_identifier(ENUM_TWEAK_ACTIONS, "PRECISE").unwrap();
        assert_eq!(tweak.value, Some(WM_GIZMO_TWEAK_PRECISE as i64));
        let flag = enum_item_by_identifier(ENUM_GIZMOGROUP_FLAG_ITEMS, "PERSISTENT").unwrap();
        assert_eq!(flag.value, Some(WM_GIZMOGROUPTYPE_PERSISTENT as i64));
    }

    #[test]
    fn flag_accessors_including_negative_ones() {
        let mut gizmo = Gizmo::default();
        assert!(gizmo.use_draw_scale());
        assert!(gizmo.use_tooltip());
        gizmo.set_use_draw_scale(false);
        assert!(!gizmo.use_draw_scale());
        assert_ne!(gizmo.flag & WM_GIZMO_DRAW_NO_SCALE, 0);
        gizmo.set_hide(true);
        assert!(gizmo.hide());
        gizmo.set_state_select(true);
        assert!(gizmo.state_select());
        assert_eq!(gizmo.select_requests, vec![true]);
    }

    #[test]
    fn color_and_alpha_share_storage() {
        let mut gizmo = Gizmo::default();
        gizmo.set_color_rgb([1.0, 0.5, 0.0]);
        gizmo.set_alpha(0.25);
        assert_eq!(gizmo.color, [1.0, 0.5, 0.0, 0.25]);
        assert_eq!(gizmo.alpha(), 0.25);
    }

    #[test]
    fn matrix_world_composes_space_basis_offset() {
        let mut gizmo = Gizmo::default();
        gizmo.matrix_space = mat4_identity();
        gizmo.matrix_basis = mat4_identity();
        gizmo.matrix_offset = mat4_identity();
        gizmo.matrix_offset[12] = 2.0;
        assert_eq!(gizmo.matrix_world()[12], 2.0);
    }

    #[test]
    fn bl_idname_only_settable_once() {
        let mut gizmo = Gizmo::default();
        gizmo.set_bl_idname("VIEW3D_GT_move").unwrap();
        assert!(gizmo.set_bl_idname("OTHER").is_err());
        assert_eq!(gizmo.refine(), "Gizmo");
    }

    #[test]
    fn group_gizmo_new_validation() {
        let types = vec![
            GizmoType {
                idname: "GT_draw_only".into(),
                callbacks: vec!["draw_select"],
                ..Default::default()
            },
            GizmoType {
                idname: "GT_full".into(),
                callbacks: vec!["draw_select", "test_select"],
                ..Default::default()
            },
        ];
        let mut group = GizmoGroup { type_idname: "GG".into(), ..Default::default() };
        assert!(group.gizmo_new("GT_missing", &types).is_err());
        assert!(group.gizmo_new("GT_draw_only", &types).is_err());
        group.gizmo_new("GT_full", &types).unwrap();
        group.type_flag = WM_GIZMOGROUPTYPE_3D;
        group.gizmo_new("GT_draw_only", &types).unwrap();
        assert_eq!(group.gizmos.len(), 2);
        group.gizmo_remove(0);
        group.gizmo_clear();
        assert!(group.gizmos.is_empty());
    }

    #[test]
    fn registration_validation() {
        let long = "x".repeat(MAX_NAME);
        assert!(matches!(
            validate_gizmo_registration(&long, "GT_x", None, true),
            RegisterOutcome::Failed(_)
        ));
        let builtin = GizmoType {
            idname: "GT_x".into(),
            rna_struct: Some("GT_x".into()),
            builtin: true,
            ..Default::default()
        };
        assert!(matches!(
            validate_gizmo_registration("GT_x", "GT_x", Some(&builtin), true),
            RegisterOutcome::Failed(_)
        ));
        let script = GizmoType {
            idname: "GT_x".into(),
            rna_struct: Some("GT_x".into()),
            builtin: false,
            ..Default::default()
        };
        assert_eq!(
            validate_gizmo_registration("GT_x", "GT_x", Some(&script), true),
            RegisterOutcome::Registered { struct_name: "GT_x".into(), replaced_previous: true }
        );
        assert!(matches!(
            validate_gizmo_group_registration("GG", "GG", None, true, false),
            RegisterOutcome::Failed(_)
        ));
        assert_eq!(
            filled_callbacks(&GIZMO_CALLBACKS, &["draw", "modal", "bogus"]),
            vec!["draw", "modal"]
        );
    }
}
