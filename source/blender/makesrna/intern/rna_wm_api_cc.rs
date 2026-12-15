// Rust port of upstream Blender file `source/blender/makesrna/intern/rna_wm_api.cc`.
//
// Window-manager API functions attached to Window, Windows, WindowManager, Operator, Macro, KeyConfig/KeyMap/KeyMapItem collections and friends: cursor and event simulation, timers, progress, popups, keymap/keyconfig editing, gizmo-group ensure/unlink, asset-library loading status.
//
// Upstream commit: 7d892b4e. Write-only conversion phase: this file is
// self-contained, neighbouring types are duplicated locally, and module
// wiring/deduplication happens in a later phase.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_wm_api.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 1896;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: real WM/UI/asset-system calls (cursor, popups, timers, modal handlers, keymap restore, operator popups/dialogs, asset loading status sink) recorded as requests or modelled over stand-ins; RNA runtime registration not wired";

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
];

pub static PROPERTY_DEFS: &[PropertyDef] = &[
    PropertyDef { struct_name: "(generic operator invoke)", identifier: "operator", kind: "pointer", extra_args: "", label: "", description: "Operator to call", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Operator"), flags: &["required"] },
    PropertyDef { struct_name: "(generic operator invoke)", identifier: "event", kind: "pointer", extra_args: "", label: "", description: "Event", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Event"), flags: &["required"] },
    PropertyDef { struct_name: "(generic operator invoke)", identifier: "width", kind: "int", extra_args: "", label: "", description: "Width of the popup", sdna: None, range: Some(("0", "INT_MAX")), soft_range: None, step: None, precision: None, default_value: Some("300"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "(generic operator invoke)", identifier: "result", kind: "enum_flag", extra_args: "", label: "result", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("OPERATOR_FINISHED"), enum_items: Some("rna_enum_operator_return_items"), funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
    PropertyDef { struct_name: "WindowManager", identifier: "is_interface_locked", kind: "bool", extra_args: "", label: "Is Interface Locked", description: "If true, the interface is currently locked by a running job and data should not be modified from application timers. Otherwise, the running job might conflict with the handler causing unexpected results or even crashes.", sdna: Some("runtime->is_interface_locked"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
];

pub static FUNCTION_DEFS: &[FunctionDef] = &[
    FunctionDef { struct_name: "Window", identifier: "cursor_warp", callback: "WM_cursor_warp", description: "Set the cursor position", flags: &[], parameters: &[
        PropertyDef { struct_name: "Window", identifier: "x", kind: "int", extra_args: "", label: "", description: "", sdna: None, range: Some(("INT_MIN", "INT_MAX")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "Window", identifier: "y", kind: "int", extra_args: "", label: "", description: "", sdna: None, range: Some(("INT_MIN", "INT_MAX")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
    ] },
    FunctionDef { struct_name: "Window", identifier: "cursor_set", callback: "WM_cursor_set", description: "Set the cursor", flags: &[], parameters: &[
        PropertyDef { struct_name: "Window", identifier: "cursor", kind: "enum", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_window_cursor_items"), funcs: &[], update: None, struct_type: None, flags: &["required"] },
    ] },
    FunctionDef { struct_name: "Window", identifier: "cursor_modal_set", callback: "WM_cursor_modal_set", description: "Set the cursor, so the previous cursor can be restored", flags: &[], parameters: &[
        PropertyDef { struct_name: "Window", identifier: "cursor", kind: "enum", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_window_cursor_items"), funcs: &[], update: None, struct_type: None, flags: &["required"] },
    ] },
    FunctionDef { struct_name: "Window", identifier: "cursor_modal_restore", callback: "WM_cursor_modal_restore", description: "Restore the previous cursor after calling ``cursor_modal_set``", flags: &[], parameters: &[
    ] },
    FunctionDef { struct_name: "Window", identifier: "event_simulate", callback: "rna_Window_event_add_simulate", description: "", flags: &["use_reports"], parameters: &[
        PropertyDef { struct_name: "Window", identifier: "type", kind: "enum", extra_args: "", label: "Type", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_event_type_items"), funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "Window", identifier: "value", kind: "enum", extra_args: "", label: "Value", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_event_value_items"), funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "Window", identifier: "unicode", kind: "string", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["never_null(false)"] },
        PropertyDef { struct_name: "Window", identifier: "x", kind: "int", extra_args: "", label: "", description: "", sdna: None, range: Some(("INT_MIN", "INT_MAX")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "Window", identifier: "y", kind: "int", extra_args: "", label: "", description: "", sdna: None, range: Some(("INT_MIN", "INT_MAX")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "Window", identifier: "shift", kind: "bool", extra_args: "", label: "Shift", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "Window", identifier: "ctrl", kind: "bool", extra_args: "", label: "Ctrl", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "Window", identifier: "alt", kind: "bool", extra_args: "", label: "Alt", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "Window", identifier: "oskey", kind: "bool", extra_args: "", label: "OS Key", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "Window", identifier: "hyper", kind: "bool", extra_args: "", label: "Hyper", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "Window", identifier: "event", kind: "pointer", extra_args: "", label: "Item", description: "Added key map item", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Event"), flags: &["never_null", "function_return"] },
    ] },
    FunctionDef { struct_name: "Window", identifier: "find_playing_scene", callback: "rna_Window_find_playing_scene", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "Window", identifier: "scrub", kind: "bool", extra_args: "", label: "Scrubbing", description: "Check if time in the scene is being scrubbed", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "Window", identifier: "scene", kind: "pointer", extra_args: "", label: "Scene", description: "Scene that is currently playing", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Scene"), flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "Windows", identifier: "find_playing", callback: "rna_Windows_find_playing", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "Windows", identifier: "scrub", kind: "bool", extra_args: "", label: "Scrubbing", description: "Check if time in the window is being scrubbed", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "Windows", identifier: "window", kind: "pointer", extra_args: "", label: "Window", description: "Window that is currently playing", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Window"), flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "fileselect_add", callback: "WM_event_add_fileselect", description: "Opens a file selector with an operator.", flags: &[], parameters: &[
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "modal_handler_add", callback: "rna_event_modal_handler_add", description: "Add a modal handler to the window manager, for the given modal operator (called by invoke() with self, just before returning {'RUNNING_MODAL'})", flags: &["use_context", "use_reports", "no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "operator", kind: "pointer", extra_args: "", label: "", description: "Operator to call", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Operator"), flags: &["required"] },
        PropertyDef { struct_name: "WindowManager", identifier: "handle", kind: "bool", extra_args: "", label: "", description: "Whether adding the handler was successful", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("true"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "event_timer_add", callback: "rna_event_timer_add", description: "Add a timer to the given window, to generate periodic 'TIMER' events", flags: &[], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "time_step", kind: "float", extra_args: "", label: "Time Step", description: "Interval in seconds between timer events", sdna: None, range: Some(("0.0", "FLT_MAX")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "WindowManager", identifier: "window", kind: "pointer", extra_args: "", label: "", description: "Window to attach the timer to, or None", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Window"), flags: &[] },
        PropertyDef { struct_name: "WindowManager", identifier: "result", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Timer"), flags: &["never_null", "function_return"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "event_timer_remove", callback: "rna_event_timer_remove", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "timer", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Timer"), flags: &["never_null", "required"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "gizmo_group_type_ensure", callback: "rna_gizmo_group_type_ensure", description: "Activate an existing widget group (when the persistent option isn't set)", flags: &["use_reports", "no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "identifier", kind: "string", extra_args: "", label: "", description: "Gizmo group type name", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "gizmo_group_type_unlink_delayed", callback: "rna_gizmo_group_type_unlink_delayed", description: "Unlink a widget group (when the persistent option is set)", flags: &["use_reports", "no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "identifier", kind: "string", extra_args: "", label: "", description: "Gizmo group type name", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "progress_begin", callback: "rna_progress_begin", description: "Start progress report", flags: &[], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "min", kind: "float", extra_args: "", label: "min", description: "any value in range [0,9999]", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "WindowManager", identifier: "max", kind: "float", extra_args: "", label: "max", description: "any value in range [min+1,9998]", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "progress_update", callback: "rna_progress_update", description: "Update the progress feedback", flags: &[], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "value", kind: "float", extra_args: "", label: "value", description: "Any value between min and max as set in progress_begin()", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "progress_end", callback: "rna_progress_end", description: "Terminate progress report", flags: &[], parameters: &[
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "invoke_props_popup", callback: "rna_Operator_props_popup", description: "Operator popup invoke (show operator properties and execute it automatically on changes)", flags: &[], parameters: &[
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "invoke_props_dialog", callback: "rna_Operator_props_dialog_popup", description: "Operator dialog (non-autoexec popup) invoke (show operator properties and only execute it on click on OK button)", flags: &[], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "title", kind: "string", extra_args: "", label: "Title", description: "Optional text to show as title of the popup", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "WindowManager", identifier: "confirm_text", kind: "string", extra_args: "", label: "Confirm Text", description: "Optional text to show instead to the default \"OK\" confirmation button text", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "WindowManager", identifier: "cancel_default", kind: "bool", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "invoke_search_popup", callback: "rna_Operator_enum_search_invoke", description: "Operator search popup invoke which searches values of the operator's :class:`bpy.types.Operator.bl_property` (which must be an EnumProperty), executing it on confirmation", flags: &[], parameters: &[
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "invoke_popup", callback: "rna_Operator_ui_popup", description: "Operator popup invoke (only shows operator's properties, without executing it)", flags: &[], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "auto_keymap", kind: "bool", extra_args: "", label: "Auto Keymap", description: "Assign accelerator keys to buttons, shown as underlined characters", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "invoke_confirm", callback: "rna_Operator_confirm", description: "Operator confirmation popup (only to let user confirm the execution, no operator properties shown)", flags: &[], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "title", kind: "string", extra_args: "", label: "Title", description: "Optional text to show as title of the popup", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "WindowManager", identifier: "message", kind: "string", extra_args: "", label: "Message", description: "Optional first line of content text", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "WindowManager", identifier: "confirm_text", kind: "string", extra_args: "", label: "Confirm Text", description: "Optional text to show instead to the default \"OK\" confirmation button text", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "WindowManager", identifier: "icon", kind: "enum", extra_args: "", label: "Icon", description: "Optional icon displayed in the dialog", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("int(ui::AlertIcon::None)"), enum_items: Some("rna_operator_popup_icon_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "try_activate_rna_button", callback: "rna_WM_try_activate_rna_button", description: "Attempt to activate an button referencing an RNA property. If any other button in the screen is active, it will be deactivated", flags: &["use_context"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "region", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Region"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "WindowManager", identifier: "data", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("AnyType"), flags: &["never_null", "required", "rna_pointer"] },
        PropertyDef { struct_name: "WindowManager", identifier: "property", kind: "string", extra_args: "", label: "", description: "Identifier of property in data", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "WindowManager", identifier: "state", kind: "enum", extra_args: "", label: "State", description: "Activation state for button. Some states are specific to certain button types; when an incompatible state is provided, the button will be activated with the 'HIGHLIGHT' state.", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_button_activation"), funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "WindowManager", identifier: "warp_cursor_at_button", kind: "bool", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("true"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "WindowManager", identifier: "index", kind: "int", extra_args: "", label: "Index", description: "RNA index of the button when a single member of the referenced RNA property is accessed", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("0"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "WindowManager", identifier: "xy", kind: "int_array", extra_args: "2", label: "xy", description: "The center point of the button in window coordinates when successfully activated", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["dynamic", "output"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "popmenu_begin__internal", callback: "rna_PopMenuBegin", description: "", flags: &["use_context", "use_reports", "no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "title", kind: "string", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "WindowManager", identifier: "icon", kind: "enum", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_icon_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "WindowManager", identifier: "menu", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("UIPopupMenu"), flags: &["never_null", "rna_pointer", "function_return"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "popmenu_end__internal", callback: "rna_PopMenuEnd", description: "", flags: &["use_context", "no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "menu", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("UIPopupMenu"), flags: &["never_null", "required", "rna_pointer"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "popover_begin__internal", callback: "rna_PopoverBegin", description: "", flags: &["use_context", "use_reports", "no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "ui_units_x", kind: "int", extra_args: "PROP_UNSIGNED", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "WindowManager", identifier: "menu", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("UIPopover"), flags: &["never_null", "rna_pointer", "function_return"] },
        PropertyDef { struct_name: "WindowManager", identifier: "from_active_button", kind: "bool", extra_args: "", label: "Use Button", description: "Use the active button for positioning", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "WindowManager", identifier: "auto_keymap", kind: "bool", extra_args: "", label: "Auto Keymap", description: "Assign accelerator keys to buttons, shown as underlined characters", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "popover_end__internal", callback: "rna_PopoverEnd", description: "", flags: &["use_context", "no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "menu", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("UIPopover"), flags: &["never_null", "required", "rna_pointer"] },
        PropertyDef { struct_name: "WindowManager", identifier: "keymap", kind: "pointer", extra_args: "", label: "Key Map", description: "Active key map", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMap"), flags: &[] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "piemenu_begin__internal", callback: "rna_PieMenuBegin", description: "", flags: &["use_context", "use_reports", "no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "title", kind: "string", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "WindowManager", identifier: "icon", kind: "enum", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_icon_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "WindowManager", identifier: "event", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Event"), flags: &["never_null", "rna_pointer"] },
        PropertyDef { struct_name: "WindowManager", identifier: "menu_pie", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("UIPieMenu"), flags: &["never_null", "rna_pointer", "function_return"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "piemenu_end__internal", callback: "rna_PieMenuEnd", description: "", flags: &["use_context", "no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "menu", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("UIPieMenu"), flags: &["never_null", "required", "rna_pointer"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "operator_properties_last", callback: "rna_WindoManager_operator_properties_last", description: "", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "operator", kind: "string", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "WindowManager", identifier: "result", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("OperatorProperties"), flags: &["never_null", "rna_pointer", "function_return"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "print_undo_steps", callback: "rna_WindowManager_print_undo_steps", description: "", flags: &[], parameters: &[
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "tag_script_reload", callback: "rna_WindowManager_tag_script_reload", description: "Tag for refreshing the interface after scripts have been reloaded", flags: &["no_self"], parameters: &[
    ] },
    FunctionDef { struct_name: "Operator", identifier: "report", callback: "rna_Operator_report", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "Operator", identifier: "type", kind: "enum_flag", extra_args: "", label: "Type", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_wm_report_items"), funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "Operator", identifier: "message", kind: "string", extra_args: "", label: "Report Message", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
    ] },
    FunctionDef { struct_name: "Operator", identifier: "is_repeat", callback: "rna_Operator_is_repeat", description: "", flags: &["use_context"], parameters: &[
        PropertyDef { struct_name: "Operator", identifier: "result", kind: "bool", extra_args: "", label: "result", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "Operator", identifier: "poll", callback: "", description: "Test if the operator can be called or not", flags: &["no_self", "registerable_optional"], parameters: &[
        PropertyDef { struct_name: "Operator", identifier: "visible", kind: "bool", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
        PropertyDef { struct_name: "Operator", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
    ] },
    FunctionDef { struct_name: "Operator", identifier: "execute", callback: "", description: "Execute the operator", flags: &["registerable_optional", "allow_write"], parameters: &[
        PropertyDef { struct_name: "Operator", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "Operator", identifier: "result", kind: "enum_flag", extra_args: "", label: "result", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("OPERATOR_FINISHED"), enum_items: Some("rna_enum_operator_return_items"), funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "Operator", identifier: "check", callback: "", description: "Check the operator settings, return True to signal a change to redraw", flags: &["registerable_optional", "allow_write"], parameters: &[
        PropertyDef { struct_name: "Operator", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "Operator", identifier: "result", kind: "bool", extra_args: "", label: "result", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "Operator", identifier: "invoke", callback: "", description: "Invoke the operator", flags: &["registerable_optional", "allow_write"], parameters: &[
        PropertyDef { struct_name: "Operator", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "Operator", identifier: "event", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Event"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "Operator", identifier: "result", kind: "enum_flag", extra_args: "", label: "result", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("OPERATOR_FINISHED"), enum_items: Some("rna_enum_operator_return_items"), funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "Operator", identifier: "modal", callback: "", description: "Modal operator function", flags: &["registerable_optional", "allow_write"], parameters: &[
        PropertyDef { struct_name: "Operator", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "Operator", identifier: "event", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Event"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "Operator", identifier: "result", kind: "enum_flag", extra_args: "", label: "result", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("OPERATOR_FINISHED"), enum_items: Some("rna_enum_operator_return_items"), funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "Operator", identifier: "draw", callback: "", description: "Draw function for the operator", flags: &["registerable_optional"], parameters: &[
        PropertyDef { struct_name: "Operator", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
    ] },
    FunctionDef { struct_name: "Operator", identifier: "cancel", callback: "", description: "Called when the operator is canceled", flags: &["registerable_optional", "allow_write"], parameters: &[
        PropertyDef { struct_name: "Operator", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
    ] },
    FunctionDef { struct_name: "Operator", identifier: "description", callback: "", description: "Compute a description string that depends on parameters", flags: &["no_self", "registerable_optional"], parameters: &[
        PropertyDef { struct_name: "Operator", identifier: "result", kind: "string", extra_args: "", label: "result", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["buffer(4096)", "never_null(false)", "function_output"] },
        PropertyDef { struct_name: "Operator", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "Operator", identifier: "properties", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("OperatorProperties"), flags: &["never_null", "required", "rna_pointer"] },
    ] },
    FunctionDef { struct_name: "Macro", identifier: "report", callback: "rna_Operator_report", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "Macro", identifier: "type", kind: "enum_flag", extra_args: "", label: "Type", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_wm_report_items"), funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "Macro", identifier: "message", kind: "string", extra_args: "", label: "Report Message", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
    ] },
    FunctionDef { struct_name: "Macro", identifier: "poll", callback: "", description: "Test if the operator can be called or not", flags: &["no_self", "registerable_optional"], parameters: &[
        PropertyDef { struct_name: "Macro", identifier: "visible", kind: "bool", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
        PropertyDef { struct_name: "Macro", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
    ] },
    FunctionDef { struct_name: "Macro", identifier: "draw", callback: "", description: "Draw function for the operator", flags: &["registerable_optional"], parameters: &[
        PropertyDef { struct_name: "Macro", identifier: "context", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Context"), flags: &["never_null", "required"] },
    ] },
    FunctionDef { struct_name: "KeyMap", identifier: "active", callback: "rna_keymap_active", description: "", flags: &["use_context"], parameters: &[
        PropertyDef { struct_name: "KeyMap", identifier: "keymap", kind: "pointer", extra_args: "", label: "Key Map", description: "Active key map", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMap"), flags: &["never_null", "function_return"] },
    ] },
    FunctionDef { struct_name: "KeyMap", identifier: "restore_to_default", callback: "rna_keymap_restore_to_default", description: "", flags: &["use_context"], parameters: &[
    ] },
    FunctionDef { struct_name: "KeyMap", identifier: "restore_item_to_default", callback: "rna_keymap_restore_item_to_default", description: "", flags: &["use_context"], parameters: &[
        PropertyDef { struct_name: "KeyMap", identifier: "item", kind: "pointer", extra_args: "", label: "Item", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMapItem"), flags: &["never_null", "required"] },
    ] },
    FunctionDef { struct_name: "KeyMapItem", identifier: "compare", callback: "rna_KeyMapItem_compare", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "KeyMapItem", identifier: "item", kind: "pointer", extra_args: "", label: "Item", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMapItem"), flags: &["required"] },
        PropertyDef { struct_name: "KeyMapItem", identifier: "result", kind: "bool", extra_args: "", label: "Comparison result", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "KeyMapItem", identifier: "to_string", callback: "rna_KeyMapItem_to_string", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "KeyMapItem", identifier: "compact", kind: "bool", extra_args: "", label: "Compact", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItem", identifier: "result", kind: "string", extra_args: "", label: "result", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["buffer(UI_MAX_SHORTCUT_STR)", "function_output"] },
    ] },
    FunctionDef { struct_name: "KeyMapItems", identifier: "new", callback: "rna_KeyMap_item_new", description: "", flags: &["use_reports"], parameters: &[
        PropertyDef { struct_name: "KeyMapItems", identifier: "idname", kind: "string", extra_args: "", label: "Operator Identifier", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "type", kind: "enum", extra_args: "", label: "Type", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_event_type_items"), funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "value", kind: "enum", extra_args: "", label: "Value", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_event_value_items"), funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "any", kind: "bool", extra_args: "", label: "Any", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "shift", kind: "int", extra_args: "", label: "Shift", description: "", sdna: None, range: Some(("KM_ANY", "KM_MOD_HELD")), soft_range: None, step: None, precision: None, default_value: Some("KM_NOTHING"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "ctrl", kind: "int", extra_args: "", label: "Ctrl", description: "", sdna: None, range: Some(("KM_ANY", "KM_MOD_HELD")), soft_range: None, step: None, precision: None, default_value: Some("KM_NOTHING"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "alt", kind: "int", extra_args: "", label: "Alt", description: "", sdna: None, range: Some(("KM_ANY", "KM_MOD_HELD")), soft_range: None, step: None, precision: None, default_value: Some("KM_NOTHING"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "oskey", kind: "int", extra_args: "", label: "OS Key", description: "", sdna: None, range: Some(("KM_ANY", "KM_MOD_HELD")), soft_range: None, step: None, precision: None, default_value: Some("KM_NOTHING"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "hyper", kind: "int", extra_args: "", label: "Hyper", description: "", sdna: None, range: Some(("KM_ANY", "KM_MOD_HELD")), soft_range: None, step: None, precision: None, default_value: Some("KM_NOTHING"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "key_modifier", kind: "enum", extra_args: "", label: "Key Modifier", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_event_type_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "direction", kind: "enum", extra_args: "", label: "Direction", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("KM_ANY"), enum_items: Some("rna_enum_event_direction_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "repeat", kind: "bool", extra_args: "", label: "Repeat", description: "When set, accept key-repeat events", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "head", kind: "bool", extra_args: "", label: "At Head", description: "Force item to be added at start (not end) of key map so that it doesn't get blocked by an existing key map item", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "item", kind: "pointer", extra_args: "", label: "Item", description: "Added key map item", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMapItem"), flags: &["never_null", "function_return"] },
    ] },
    FunctionDef { struct_name: "KeyMapItems", identifier: "new_modal", callback: "rna_KeyMap_item_new_modal", description: "", flags: &["use_reports"], parameters: &[
        PropertyDef { struct_name: "KeyMapItems", identifier: "propvalue", kind: "string", extra_args: "", label: "Property Value", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "type", kind: "enum", extra_args: "", label: "Type", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_event_type_items"), funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "value", kind: "enum", extra_args: "", label: "Value", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_event_value_items"), funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "any", kind: "bool", extra_args: "", label: "Any", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "shift", kind: "int", extra_args: "", label: "Shift", description: "", sdna: None, range: Some(("KM_ANY", "KM_MOD_HELD")), soft_range: None, step: None, precision: None, default_value: Some("KM_NOTHING"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "ctrl", kind: "int", extra_args: "", label: "Ctrl", description: "", sdna: None, range: Some(("KM_ANY", "KM_MOD_HELD")), soft_range: None, step: None, precision: None, default_value: Some("KM_NOTHING"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "alt", kind: "int", extra_args: "", label: "Alt", description: "", sdna: None, range: Some(("KM_ANY", "KM_MOD_HELD")), soft_range: None, step: None, precision: None, default_value: Some("KM_NOTHING"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "oskey", kind: "int", extra_args: "", label: "OS Key", description: "", sdna: None, range: Some(("KM_ANY", "KM_MOD_HELD")), soft_range: None, step: None, precision: None, default_value: Some("KM_NOTHING"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "hyper", kind: "int", extra_args: "", label: "Hyper", description: "", sdna: None, range: Some(("KM_ANY", "KM_MOD_HELD")), soft_range: None, step: None, precision: None, default_value: Some("KM_NOTHING"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "key_modifier", kind: "enum", extra_args: "", label: "Key Modifier", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_event_type_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "direction", kind: "enum", extra_args: "", label: "Direction", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("KM_ANY"), enum_items: Some("rna_enum_event_direction_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "repeat", kind: "bool", extra_args: "", label: "Repeat", description: "When set, accept key-repeat events", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "item", kind: "pointer", extra_args: "", label: "Item", description: "Added key map item", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMapItem"), flags: &["never_null", "function_return"] },
    ] },
    FunctionDef { struct_name: "KeyMapItems", identifier: "new_from_item", callback: "rna_KeyMap_item_new_from_item", description: "", flags: &["use_reports"], parameters: &[
        PropertyDef { struct_name: "KeyMapItems", identifier: "item", kind: "pointer", extra_args: "", label: "Item", description: "Item to use as a reference", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMapItem"), flags: &["never_null", "required"] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "head", kind: "bool", extra_args: "", label: "At Head", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "result", kind: "pointer", extra_args: "", label: "Item", description: "Added key map item", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMapItem"), flags: &["never_null", "function_return"] },
    ] },
    FunctionDef { struct_name: "KeyMapItems", identifier: "remove", callback: "rna_KeyMap_item_remove", description: "", flags: &["use_reports"], parameters: &[
        PropertyDef { struct_name: "KeyMapItems", identifier: "item", kind: "pointer", extra_args: "", label: "Item", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMapItem"), flags: &["never_null", "required", "rna_pointer_ref"] },
    ] },
    FunctionDef { struct_name: "KeyMapItems", identifier: "from_id", callback: "WM_keymap_item_find_id", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "KeyMapItems", identifier: "id", kind: "int", extra_args: "", label: "id", description: "ID of the item", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "item", kind: "pointer", extra_args: "", label: "Item", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMapItem"), flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "KeyMapItems", identifier: "find_from_operator", callback: "rna_KeyMap_item_find_from_operator", description: "", flags: &["use_self_id"], parameters: &[
        PropertyDef { struct_name: "KeyMapItems", identifier: "idname", kind: "string", extra_args: "", label: "Operator Identifier", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "properties", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("OperatorProperties"), flags: &["rna_pointer"] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "include", kind: "enum_flag", extra_args: "", label: "Include", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("EVT_TYPE_MASK_ALL"), enum_items: Some("rna_enum_event_type_mask_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "exclude", kind: "enum_flag", extra_args: "", label: "Exclude", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_event_type_mask_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "item", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMapItem"), flags: &["rna_pointer", "function_return"] },
    ] },
    FunctionDef { struct_name: "KeyMapItems", identifier: "find_match", callback: "rna_KeyMap_item_find_match", description: "", flags: &["use_self_id", "use_reports"], parameters: &[
        PropertyDef { struct_name: "KeyMapItems", identifier: "keymap", kind: "pointer", extra_args: "", label: "", description: "The matching keymap", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMap"), flags: &["required"] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "item", kind: "pointer", extra_args: "", label: "", description: "The matching keymap item", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMapItem"), flags: &["required"] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "result", kind: "pointer", extra_args: "", label: "", description: "The keymap item from this keymap which matches the keymap item from the arguments passed in", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMapItem"), flags: &["rna_pointer", "function_return"] },
    ] },
    FunctionDef { struct_name: "KeyMapItems", identifier: "match_event", callback: "rna_KeyMap_item_match_event", description: "", flags: &["use_self_id", "use_context"], parameters: &[
        PropertyDef { struct_name: "KeyMapItems", identifier: "event", kind: "pointer", extra_args: "", label: "", description: "Event to match against", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("Event"), flags: &["required"] },
        PropertyDef { struct_name: "KeyMapItems", identifier: "item", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMapItem"), flags: &["rna_pointer", "function_return"] },
    ] },
    FunctionDef { struct_name: "KeyMaps", identifier: "new", callback: "rna_KeyMaps_new", description: "Ensure the keymap exists. This will return the one with the given name/space type/region type, or create a new one if it does not exist yet.", flags: &["use_reports"], parameters: &[
        PropertyDef { struct_name: "KeyMaps", identifier: "name", kind: "string", extra_args: "", label: "Name", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "KeyMaps", identifier: "space_type", kind: "enum", extra_args: "", label: "Space Type", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("SPACE_EMPTY"), enum_items: Some("rna_enum_space_type_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMaps", identifier: "region_type", kind: "enum", extra_args: "", label: "Region Type", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("RGN_TYPE_WINDOW"), enum_items: Some("rna_enum_region_type_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMaps", identifier: "modal", kind: "bool", extra_args: "", label: "Modal", description: "Keymap for modal operators. Modal keymaps are not supported for :class:`KeyConfigs.addons`.", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMaps", identifier: "tool", kind: "bool", extra_args: "", label: "Tool", description: "Keymap for active tools", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMaps", identifier: "keymap", kind: "pointer", extra_args: "", label: "Key Map", description: "Added key map", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMap"), flags: &["never_null", "function_return"] },
    ] },
    FunctionDef { struct_name: "KeyMaps", identifier: "remove", callback: "rna_KeyMaps_remove", description: "", flags: &["use_reports"], parameters: &[
        PropertyDef { struct_name: "KeyMaps", identifier: "keymap", kind: "pointer", extra_args: "", label: "Key Map", description: "Removed key map", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMap"), flags: &["never_null", "required", "rna_pointer_ref"] },
    ] },
    FunctionDef { struct_name: "KeyMaps", identifier: "clear", callback: "rna_KeyMaps_clear", description: "Remove all keymaps.", flags: &[], parameters: &[
    ] },
    FunctionDef { struct_name: "KeyMaps", identifier: "find", callback: "rna_KeyMaps_find", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "KeyMaps", identifier: "name", kind: "string", extra_args: "", label: "Name", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "KeyMaps", identifier: "space_type", kind: "enum", extra_args: "", label: "Space Type", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("SPACE_EMPTY"), enum_items: Some("rna_enum_space_type_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMaps", identifier: "region_type", kind: "enum", extra_args: "", label: "Region Type", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("RGN_TYPE_WINDOW"), enum_items: Some("rna_enum_region_type_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyMaps", identifier: "keymap", kind: "pointer", extra_args: "", label: "Key Map", description: "Corresponding key map", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMap"), flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "KeyMaps", identifier: "find_match", callback: "rna_KeyMaps_find_match", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "KeyMaps", identifier: "keymap", kind: "pointer", extra_args: "", label: "Key Map", description: "The key map for comparison", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMap"), flags: &["required"] },
        PropertyDef { struct_name: "KeyMaps", identifier: "result", kind: "pointer", extra_args: "", label: "Key Map", description: "Corresponding key map", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMap"), flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "KeyMaps", identifier: "find_modal", callback: "rna_KeyMaps_find_modal", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "KeyMaps", identifier: "name", kind: "string", extra_args: "", label: "Operator Name", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "KeyMaps", identifier: "keymap", kind: "pointer", extra_args: "", label: "Key Map", description: "Corresponding key map", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMap"), flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "KeyConfigurations", identifier: "new", callback: "rna_KeyConfig_new", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "KeyConfigurations", identifier: "name", kind: "string", extra_args: "", label: "Name", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "KeyConfigurations", identifier: "keyconfig", kind: "pointer", extra_args: "", label: "Key Configuration", description: "Added key configuration", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyConfig"), flags: &["never_null", "function_return"] },
    ] },
    FunctionDef { struct_name: "KeyConfigurations", identifier: "remove", callback: "rna_KeyConfig_remove", description: "", flags: &["use_reports"], parameters: &[
        PropertyDef { struct_name: "KeyConfigurations", identifier: "keyconfig", kind: "pointer", extra_args: "", label: "Key Configuration", description: "Removed key configuration", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyConfig"), flags: &["never_null", "required", "rna_pointer_ref"] },
    ] },
    FunctionDef { struct_name: "KeyConfigurations", identifier: "find_item_from_operator", callback: "rna_KeyConfig_find_item_from_operator", description: "", flags: &["use_context"], parameters: &[
        PropertyDef { struct_name: "KeyConfigurations", identifier: "idname", kind: "string", extra_args: "", label: "Operator Identifier", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "KeyConfigurations", identifier: "context", kind: "enum", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_operator_context_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyConfigurations", identifier: "properties", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("OperatorProperties"), flags: &["rna_pointer"] },
        PropertyDef { struct_name: "KeyConfigurations", identifier: "include", kind: "enum_flag", extra_args: "", label: "Include", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("EVT_TYPE_MASK_ALL"), enum_items: Some("rna_enum_event_type_mask_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyConfigurations", identifier: "exclude", kind: "enum_flag", extra_args: "", label: "Exclude", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_event_type_mask_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "KeyConfigurations", identifier: "keymap", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMap"), flags: &["output", "rna_pointer"] },
        PropertyDef { struct_name: "KeyConfigurations", identifier: "item", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("KeyMapItem"), flags: &["rna_pointer", "function_return"] },
    ] },
    FunctionDef { struct_name: "KeyConfigurations", identifier: "update", callback: "rna_KeyConfig_update", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "KeyConfigurations", identifier: "keep_properties", kind: "bool", extra_args: "", label: "Keep Properties", description: "Operator properties are kept to allow the operators to be registered again in the future", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "asset_library_status_begin_loading", callback: "rna_asset_library_status_begin_loading", description: "Inform the asset system that the asset library at the given URL is being loaded.", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "library_url", kind: "string", extra_args: "", label: "URL", description: "The URL identifying the asset library being loaded", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "WindowManager", identifier: "timeout", kind: "float", extra_args: "", label: "Timeout", description: "Maximum time in seconds after which the asset library loading will be considered cancelled, if no further status reporting is done (e.g. by repeated calls to `asset_library_status_ping_still_loading()`).", sdna: None, range: Some(("0.0", "FLT_MAX")), soft_range: None, step: Some("1"), precision: None, default_value: Some("0.3"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "asset_library_status_ping_still_loading", callback: "rna_asset_library_status_ping_still_loading", description: "Inform the asset system that the loading is still ongoing. Call this regularly to prevent the loading status to timeout.", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "library_url", kind: "string", extra_args: "", label: "URL", description: "The URL identifying the asset library being loaded", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "asset_library_status_ping_metafiles_in_place", callback: "rna_asset_library_status_ping_metafiles_in_place", description: "Inform the asset system that the asset meta files (_asset-library-meta.json, asset-listing.json, blender_assets.cats.txt) are in place and ready to be loaded", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "library_url", kind: "string", extra_args: "", label: "URL", description: "The URL identifying the asset library being loaded", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "asset_library_status_ping_loaded_new_pages", callback: "rna_asset_library_status_ping_loaded_new_pages", description: "Inform the asset system that new content", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "library_url", kind: "string", extra_args: "", label: "URL", description: "The URL identifying the asset library being loaded", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "asset_library_status_ping_loaded_new_preview", callback: "rna_asset_library_status_ping_loaded_new_preview", description: "Inform the asset system that a new preview is available and ready for display", flags: &["use_context", "no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "preview_full_path", kind: "string", extra_args: "", label: "URL", description: "The full path (not URL!) pointing to the asset preview that should be available now", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "asset_library_status_ping_asset_file_progress", callback: "rna_asset_library_status_ping_asset_file_progress", description: "Inform the asset system about the current progress of an asset file.", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "absolute_file_url", kind: "string", extra_args: "", label: "URL", description: "The absolute URL this file was downloaded from", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "WindowManager", identifier: "size_written_high", kind: "int", extra_args: "", label: "Size Written to Disk (high bits)", description: "The high 31 bits of the number of bytes written to disk (after uncompressing the download data, if needed)", sdna: None, range: Some(("0", "INT_MAX")), soft_range: Some(("0", "0")), step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "WindowManager", identifier: "size_written_low", kind: "int", extra_args: "", label: "Size Written to Disk (low bits)", description: "The low 31 bits of the number of bytes written to disk (after uncompressing the download data, if needed)", sdna: None, range: Some(("0", "INT_MAX")), soft_range: Some(("0", "0")), step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "asset_library_status_ping_asset_file_succeeded", callback: "rna_asset_library_status_ping_asset_file_succeeded", description: "Inform the asset system that a single asset file download has finished successfully.", flags: &["use_context", "no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "library_url", kind: "string", extra_args: "", label: "URL", description: "The URL identifying the asset library being loaded", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "WindowManager", identifier: "absolute_file_url", kind: "string", extra_args: "", label: "URL", description: "The absolute URL this file was downloaded from", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "WindowManager", identifier: "local_file_abspath", kind: "string", extra_args: "", label: "Local Path", description: "The absolute path this file was downloaded to", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "asset_library_status_ping_asset_file_failed", callback: "rna_asset_library_status_ping_asset_file_failed", description: "Inform the asset system that a single asset file download has stopped because of some failure.", flags: &["use_context", "no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "library_url", kind: "string", extra_args: "", label: "URL", description: "The URL identifying the asset library being loaded", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "WindowManager", identifier: "absolute_file_url", kind: "string", extra_args: "", label: "URL", description: "The absolute URL this file was downloaded from", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "WindowManager", identifier: "local_file_abspath", kind: "string", extra_args: "", label: "Local Path", description: "The absolute path this file was supposed to be downloaded to", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "asset_library_status_ping_finished_download_queue", callback: "rna_asset_library_status_ping_finished_download_queue", description: "Inform the asset system that there are no more pending asset file downloads for any asset library.", flags: &["use_context", "no_self"], parameters: &[
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "asset_library_status_finished_loading", callback: "rna_asset_library_status_finished_loading", description: "Inform the asset system that the asset library at the given URL has successfully finished loading.", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "library_url", kind: "string", extra_args: "", label: "URL", description: "The URL identifying the asset library being loaded", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "asset_library_status_failed_loading", callback: "rna_asset_library_status_failed_loading", description: "Inform the asset system that the asset library at the given URL failed loading, and should be aborted.", flags: &["no_self"], parameters: &[
        PropertyDef { struct_name: "WindowManager", identifier: "library_url", kind: "string", extra_args: "", label: "URL", description: "The URL identifying the asset library being loaded", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "WindowManager", identifier: "message", kind: "string", extra_args: "", label: "Message", description: "An error message to show to users", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    ] },
    FunctionDef { struct_name: "WindowManager", identifier: "register_node_group_operators", callback: "rna_register_node_group_operators", description: "Trigger manual re-registration of node group operators. Useful in background mode where this doesn't happen automatically.", flags: &["use_context", "no_self"], parameters: &[
    ] },
];

/// Enum items from `rna_enum_window_cursor_items_data` (value resolved from DNA/RNA headers where possible).
pub static ENUM_RNA_ENUM_WINDOW_CURSOR_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(1), value_expr: "WM_CURSOR_DEFAULT", identifier: "DEFAULT", icon: "0", name: "Default", description: "" },
    EnumItem { value: Some(38), value_expr: "WM_CURSOR_NONE", identifier: "NONE", icon: "0", name: "None", description: "" },
    EnumItem { value: Some(3), value_expr: "WM_CURSOR_WAIT", identifier: "WAIT", icon: "0", name: "Wait", description: "" },
    EnumItem { value: Some(5), value_expr: "WM_CURSOR_EDIT", identifier: "CROSSHAIR", icon: "0", name: "Crosshair", description: "" },
    EnumItem { value: Some(22), value_expr: "WM_CURSOR_X_MOVE", identifier: "MOVE_X", icon: "0", name: "Move-X", description: "" },
    EnumItem { value: Some(23), value_expr: "WM_CURSOR_Y_MOVE", identifier: "MOVE_Y", icon: "0", name: "Move-Y", description: "" },
    EnumItem { value: Some(15), value_expr: "WM_CURSOR_KNIFE", identifier: "KNIFE", icon: "0", name: "Knife", description: "" },
    EnumItem { value: Some(2), value_expr: "WM_CURSOR_TEXT_EDIT", identifier: "TEXT", icon: "0", name: "Text", description: "" },
    EnumItem { value: Some(18), value_expr: "WM_CURSOR_PAINT_BRUSH", identifier: "PAINT_BRUSH", icon: "0", name: "Paint Brush", description: "" },
    EnumItem { value: Some(12), value_expr: "WM_CURSOR_PAINT", identifier: "PAINT_CROSS", icon: "0", name: "Paint Cross", description: "" },
    EnumItem { value: Some(13), value_expr: "WM_CURSOR_DOT", identifier: "DOT", icon: "0", name: "Dot Cursor", description: "" },
    EnumItem { value: Some(19), value_expr: "WM_CURSOR_ERASER", identifier: "ERASER", icon: "0", name: "Eraser", description: "" },
    EnumItem { value: Some(8), value_expr: "WM_CURSOR_HAND", identifier: "HAND", icon: "0", name: "Open Hand", description: "" },
    EnumItem { value: Some(10), value_expr: "WM_CURSOR_HAND_POINT", identifier: "HAND_POINT", icon: "0", name: "Pointing Hand", description: "" },
    EnumItem { value: Some(9), value_expr: "WM_CURSOR_HAND_CLOSED", identifier: "HAND_CLOSED", icon: "0", name: "Closed Hand", description: "" },
    EnumItem { value: Some(35), value_expr: "WM_CURSOR_EW_SCROLL", identifier: "SCROLL_X", icon: "0", name: "Scroll-X", description: "" },
    EnumItem { value: Some(34), value_expr: "WM_CURSOR_NS_SCROLL", identifier: "SCROLL_Y", icon: "0", name: "Scroll-Y", description: "" },
    EnumItem { value: Some(33), value_expr: "WM_CURSOR_NSEW_SCROLL", identifier: "SCROLL_XY", icon: "0", name: "Scroll-XY", description: "" },
    EnumItem { value: Some(20), value_expr: "WM_CURSOR_EYEDROPPER", identifier: "EYEDROPPER", icon: "0", name: "Eyedropper", description: "" },
    EnumItem { value: Some(40), value_expr: "WM_CURSOR_PICK_AREA", identifier: "PICK_AREA", icon: "0", name: "Pick Area", description: "" },
    EnumItem { value: Some(4), value_expr: "WM_CURSOR_STOP", identifier: "STOP", icon: "0", name: "Stop", description: "" },
    EnumItem { value: Some(6), value_expr: "WM_CURSOR_COPY", identifier: "COPY", icon: "0", name: "Copy", description: "" },
    EnumItem { value: Some(11), value_expr: "WM_CURSOR_CROSS", identifier: "CROSS", icon: "0", name: "Cross", description: "" },
    EnumItem { value: Some(39), value_expr: "WM_CURSOR_MUTE", identifier: "MUTE", icon: "0", name: "Mute", description: "" },
    EnumItem { value: Some(36), value_expr: "WM_CURSOR_ZOOM_IN", identifier: "ZOOM_IN", icon: "0", name: "Zoom In", description: "" },
    EnumItem { value: Some(37), value_expr: "WM_CURSOR_ZOOM_OUT", identifier: "ZOOM_OUT", icon: "0", name: "Zoom Out", description: "" },
];

/// Enum items from `rna_operator_popup_icon_items` (value resolved from DNA/RNA headers where possible).
pub static ENUM_RNA_OPERATOR_POPUP_ICON_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(-1), value_expr: "int(ui::AlertIcon::None)", identifier: "NONE", icon: "0", name: "None", description: "" },
    EnumItem { value: Some(0), value_expr: "int(ui::AlertIcon::Warning)", identifier: "WARNING", icon: "0", name: "Warning", description: "" },
    EnumItem { value: Some(1), value_expr: "int(ui::AlertIcon::Question)", identifier: "QUESTION", icon: "0", name: "Question", description: "" },
    EnumItem { value: Some(2), value_expr: "int(ui::AlertIcon::Error)", identifier: "ERROR", icon: "0", name: "Error", description: "" },
    EnumItem { value: Some(3), value_expr: "int(ui::AlertIcon::Info)", identifier: "INFO", icon: "0", name: "Info", description: "" },
];

/// Enum items from `rna_button_activation` (value resolved from DNA/RNA headers where possible).
pub static ENUM_RNA_BUTTON_ACTIVATION: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "int(ui::ActivationButtonState::Highlight)", identifier: "HIGHLIGHT", icon: "0", name: "HIGHLIGHT", description: "" },
    EnumItem { value: Some(1), value_expr: "int(ui::ActivationButtonState::WaitKeyEvent)", identifier: "WAIT_KEY_EVENT", icon: "0", name: "WAIT_KEY_EVENT", description: "" },
    EnumItem { value: Some(2), value_expr: "int(ui::ActivationButtonState::NumEditing)", identifier: "NUM_EDITING", icon: "0", name: "NUM_EDITING", description: "" },
    EnumItem { value: Some(3), value_expr: "int(ui::ActivationButtonState::TextEditing)", identifier: "TEXT_EDITING", icon: "0", name: "TEXT_EDITING", description: "" },
];

// ---------------------------------------------------------------------------
// Runtime behaviour over local window-manager stand-ins: keymap editing,
// progress reporting, event simulation validation, popup handles and
// asset-library loading status. Calls into the real window manager, UI
// and asset system are recorded as requests.
// ---------------------------------------------------------------------------

/// Event values (WM_types.hh).
pub const KM_ANY: i32 = -1;
pub const KM_NOTHING: i32 = 0;
pub const KM_PRESS: i32 = 1;
pub const KM_RELEASE: i32 = 2;
pub const KM_MOD_HELD: i32 = 1;

/// Modifier bits (WM_types.hh).
pub const KM_SHIFT: i32 = 1 << 0;
pub const KM_CTRL: i32 = 1 << 1;
pub const KM_ALT: i32 = 1 << 2;
pub const KM_OSKEY: i32 = 1 << 3;
pub const KM_HYPER: i32 = 1 << 4;

/// Keymap / keymap-item flag bits (DNA_windowmanager_types.h).
pub const KEYMAP_MODAL: i32 = 1 << 0;
pub const KEYMAP_TOOL: i32 = 1 << 7;
pub const KMI_REPEAT_IGNORE: i32 = 1 << 4;

/// Event type ranges (wm_event_types.hh).
pub const LEFTMOUSE: i32 = 0x0001;
pub const MOUSEMOVE: i32 = 0x0004;
pub const INBETWEEN_MOUSEMOVE: i32 = 0x0011;
pub const EVT_KEYBOARD_MIN: i32 = 0x0020;
pub const EVT_KEYBOARD_MAX: i32 = 0x00ff;
pub const EVT_F1KEY: i32 = 0x012c;
pub const EVT_F24KEY: i32 = 0x0143;
pub const KM_TEXTINPUT: i32 = -2;

pub fn is_keyboard(event_type: i32) -> bool {
    (EVT_KEYBOARD_MIN..=EVT_KEYBOARD_MAX).contains(&event_type)
        || (EVT_F1KEY..=EVT_F24KEY).contains(&event_type)
}
pub fn is_mouse_button(event_type: i32) -> bool {
    // LEFTMOUSE, MIDDLEMOUSE, RIGHTMOUSE, BUTTON4..7MOUSE.
    matches!(event_type, 0x0001 | 0x0002 | 0x0003 | 0x0007 | 0x0008 | 0x0012 | 0x0013)
}
pub fn is_mouse_motion(event_type: i32) -> bool {
    event_type == MOUSEMOVE || event_type == INBETWEEN_MOUSEMOVE
}

/// Convert a Python operator idname (`mesh.move`) to the internal form
/// (`MESH_OT_move`). Without a dot the name is returned unchanged.
pub fn operator_bl_idname(py_idname: &str) -> String {
    match py_idname.split_once('.') {
        Some((module, name)) => format!("{}_OT_{}", module.to_ascii_uppercase(), name),
        None => py_idname.to_string(),
    }
}

/// Convert an internal operator idname back to the Python form.
pub fn operator_py_idname(bl_idname: &str) -> String {
    match bl_idname.split_once("_OT_") {
        Some((module, name)) => format!("{}.{}", module.to_ascii_lowercase(), name),
        None => bl_idname.to_string(),
    }
}

/// Modifier bitfield from the `any`/shift/ctrl/... arguments of the
/// keymap-item constructors. Held modifiers set their bit; `KM_ANY`
/// modifiers set the bit shifted into the "any" half of the field.
pub fn keymap_item_modifier_flag(
    any: bool,
    shift: i32,
    ctrl: i32,
    alt: i32,
    oskey: i32,
    hyper: i32,
) -> i32 {
    if any {
        return KM_ANY;
    }
    let mut modifier = 0;
    for (value, flag) in [
        (shift, KM_SHIFT),
        (ctrl, KM_CTRL),
        (alt, KM_ALT),
        (oskey, KM_OSKEY),
        (hyper, KM_HYPER),
    ] {
        if value == KM_MOD_HELD {
            modifier |= flag;
        } else if value == KM_ANY {
            modifier |= flag << 8;
        }
    }
    modifier
}

/// Local stand-in for `wmKeyMapItem`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyMapItem {
    pub idname: String,
    pub event_type: i32,
    pub value: i32,
    pub modifier: i32,
    pub keymodifier: i32,
    pub direction: i32,
    pub flag: i32,
    pub propvalue: i32,
    pub propvalue_str: String,
}

/// Local stand-in for `wmKeyMap`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyMap {
    pub idname: String,
    pub space_id: i32,
    pub region_id: i32,
    pub flag: i32,
    pub items: Vec<KeyMapItem>,
    /// Modal enum items, once lazily initialised.
    pub modal_items: Option<Vec<(i32, String)>>,
}

impl KeyMap {
    pub fn is_modal(&self) -> bool {
        self.flag & KEYMAP_MODAL != 0
    }
    fn insert_item(&mut self, item: KeyMapItem, head: bool) -> &KeyMapItem {
        if head {
            self.items.insert(0, item);
            &self.items[0]
        } else {
            self.items.push(item);
            self.items.last().expect("just pushed")
        }
    }
    /// `rna_KeyMap_item_new` (non-modal maps only).
    #[allow(clippy::too_many_arguments)]
    pub fn item_new(
        &mut self,
        idname: &str,
        event_type: i32,
        value: i32,
        any: bool,
        shift: i32,
        ctrl: i32,
        alt: i32,
        oskey: i32,
        hyper: i32,
        keymodifier: i32,
        direction: i32,
        repeat: bool,
        head: bool,
    ) -> Result<&KeyMapItem, String> {
        if self.is_modal() {
            return Err("Not a non-modal keymap".to_string());
        }
        let mut item = KeyMapItem {
            idname: operator_bl_idname(idname),
            event_type,
            value,
            modifier: keymap_item_modifier_flag(any, shift, ctrl, alt, oskey, hyper),
            keymodifier,
            direction,
            ..Default::default()
        };
        if !repeat {
            item.flag |= KMI_REPEAT_IGNORE;
        }
        Ok(self.insert_item(item, head))
    }
    /// `rna_KeyMap_item_new_from_item`: modal and non-modal items must
    /// not mix. An item counts as non-modal when it has an operator name.
    pub fn item_new_from_item(
        &mut self,
        source: &KeyMapItem,
        head: bool,
    ) -> Result<&KeyMapItem, String> {
        if self.is_modal() == !source.idname.is_empty() {
            return Err("Cannot mix modal/non-modal items".to_string());
        }
        Ok(self.insert_item(source.clone(), head))
    }
    /// `rna_KeyMap_item_new_modal` (modal maps only). Before the modal
    /// enum is initialised the property value is stored as a string for
    /// delayed lookup; afterwards it is resolved immediately, warning
    /// when the identifier is unknown.
    #[allow(clippy::too_many_arguments)]
    pub fn item_new_modal(
        &mut self,
        propvalue_str: &str,
        event_type: i32,
        value: i32,
        any: bool,
        shift: i32,
        ctrl: i32,
        alt: i32,
        oskey: i32,
        hyper: i32,
        keymodifier: i32,
        direction: i32,
        repeat: bool,
    ) -> Result<(&KeyMapItem, Option<String>), String> {
        if !self.is_modal() {
            return Err("Not a modal keymap".to_string());
        }
        let mut warning = None;
        let (propvalue, stored_str) = match &self.modal_items {
            None => (0, propvalue_str.to_string()),
            Some(items) => match items.iter().find(|(_, id)| id == propvalue_str) {
                Some((value, _)) => (*value, String::new()),
                None => {
                    warning = Some("Property value not in enumeration".to_string());
                    (0, String::new())
                }
            },
        };
        let mut item = KeyMapItem {
            event_type,
            value,
            modifier: keymap_item_modifier_flag(any, shift, ctrl, alt, oskey, hyper),
            keymodifier,
            direction,
            propvalue,
            propvalue_str: stored_str,
            ..Default::default()
        };
        if !repeat {
            item.flag |= KMI_REPEAT_IGNORE;
        }
        self.items.push(item);
        Ok((self.items.last().expect("just pushed"), warning))
    }
    pub fn item_remove(&mut self, index: usize) -> Result<KeyMapItem, String> {
        if index >= self.items.len() {
            return Err(format!(
                "KeyMapItem not found in KeyMap '{}'",
                self.idname
            ));
        }
        Ok(self.items.remove(index))
    }
    /// First item bound to an operator, honouring modifier masks: an item
    /// matches when every masked modifier bit it carries is allowed.
    pub fn item_find_from_operator(
        &self,
        idname: &str,
        include_mask: i32,
        exclude_mask: i32,
    ) -> Option<&KeyMapItem> {
        let bl_idname = operator_bl_idname(idname);
        self.items.iter().find(|item| {
            item.idname == bl_idname
                && item.modifier & include_mask == include_mask
                && item.modifier & exclude_mask == 0
        })
    }
}

/// Local stand-in for `wmKeyConfig`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyConfig {
    pub idname: String,
    pub keymaps: Vec<KeyMap>,
    pub is_addon: bool,
}

impl KeyConfig {
    /// `rna_KeyMaps_new`: ensure a keymap exists. Add-on key-configs may
    /// not define modal keymaps.
    pub fn keymap_new(
        &mut self,
        idname: &str,
        space_id: i32,
        region_id: i32,
        modal: bool,
        tool: bool,
    ) -> Result<&mut KeyMap, String> {
        if modal && self.is_addon {
            return Err("Modal key-maps not supported for add-on key-config".to_string());
        }
        if let Some(index) = self.keymaps.iter().position(|km| {
            km.idname == idname
                && (modal || (km.space_id == space_id && km.region_id == region_id))
        }) {
            if tool {
                self.keymaps[index].flag |= KEYMAP_TOOL;
            }
            return Ok(&mut self.keymaps[index]);
        }
        let mut keymap = KeyMap {
            idname: idname.to_string(),
            space_id,
            region_id,
            ..Default::default()
        };
        if modal {
            keymap.flag |= KEYMAP_MODAL;
        }
        if tool {
            keymap.flag |= KEYMAP_TOOL;
        }
        self.keymaps.push(keymap);
        Ok(self.keymaps.last_mut().expect("just pushed"))
    }
    pub fn keymap_find(&self, idname: &str, space_id: i32, region_id: i32) -> Option<&KeyMap> {
        self.keymaps
            .iter()
            .find(|km| km.idname == idname && km.space_id == space_id && km.region_id == region_id)
    }
    pub fn keymap_find_match(&self, other: &KeyMap) -> Option<&KeyMap> {
        self.keymap_find(&other.idname, other.space_id, other.region_id)
    }
    pub fn keymap_remove(&mut self, idname: &str) -> Result<KeyMap, String> {
        match self.keymaps.iter().position(|km| km.idname == idname) {
            Some(index) => Ok(self.keymaps.remove(index)),
            None => Err(format!(
                "KeyMap '{idname}' not found in KeyConfig '{}'",
                self.idname
            )),
        }
    }
    pub fn clear(&mut self) {
        self.keymaps.clear();
    }
}

/// Progress-bar placeholder state (`progress_begin/update/end`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ProgressState {
    pub min: f32,
    pub max: f32,
    pub is_valid: bool,
}

impl ProgressState {
    pub fn begin(&mut self, min: f32, max: f32) {
        if max - min != 0.0 {
            self.min = min;
            self.max = max;
            self.is_valid = true;
        } else {
            self.is_valid = false;
        }
    }
    /// Map a value to the 0..1 cursor-progress factor, when active.
    pub fn update(&self, value: f32) -> Option<f32> {
        if self.is_valid {
            Some((value - self.min) / (self.max - self.min))
        } else {
            None
        }
    }
    /// Ending restores the cursor and clears validity, but only when a
    /// window is active; without one the state stays valid upstream.
    pub fn end(&mut self, has_active_window: bool) -> bool {
        if self.is_valid && has_active_window {
            self.is_valid = false;
            true
        } else {
            false
        }
    }
}

/// A simulated event built by `Window.event_simulate`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SimulatedEvent {
    pub event_type: i32,
    pub value: i32,
    pub x: i32,
    pub y: i32,
    pub modifier: i32,
    pub unicode: String,
}

/// Validate and build a simulated event, mirroring the checks in
/// `rna_Window_event_add_simulate`.
#[allow(clippy::too_many_arguments)]
pub fn event_add_simulate(
    simulate_enabled: bool,
    event_type: i32,
    value: i32,
    unicode: Option<&str>,
    x: i32,
    y: i32,
    shift: bool,
    ctrl: bool,
    alt: bool,
    oskey: bool,
    hyper: bool,
) -> Result<SimulatedEvent, String> {
    if !simulate_enabled {
        return Err("Not running with '--enable-event-simulate' enabled".to_string());
    }
    if !matches!(value, KM_PRESS | KM_RELEASE | KM_NOTHING) {
        return Err("Value: only 'PRESS/RELEASE/NOTHING' are supported".to_string());
    }
    if (is_keyboard(event_type) || is_mouse_button(event_type))
        && !matches!(value, KM_PRESS | KM_RELEASE)
    {
        return Err("Value: must be 'PRESS/RELEASE' for keyboard/buttons".to_string());
    }
    if is_mouse_motion(event_type) && value != KM_NOTHING {
        return Err("Value: must be 'NOTHING' for motion".to_string());
    }
    if let Some(text) = unicode {
        if value != KM_PRESS {
            return Err("Value: must be 'PRESS' when unicode is set".to_string());
        }
        if text.chars().count() > 1 {
            return Err("Only a single character supported".to_string());
        }
    }
    let mut modifier = 0;
    for (held, flag) in [
        (shift, KM_SHIFT),
        (ctrl, KM_CTRL),
        (alt, KM_ALT),
        (oskey, KM_OSKEY),
        (hyper, KM_HYPER),
    ] {
        if held {
            modifier |= flag;
        }
    }
    Ok(SimulatedEvent {
        event_type,
        value,
        x,
        y,
        modifier,
        unicode: unicode.unwrap_or("").to_string(),
    })
}

/// Which window (if any) is playing animation, for
/// `Windows.find_playing`: a scrubbing screen only counts when scrubbing
/// was asked for.
pub fn find_playing_window<'a>(
    windows: &'a [(String, bool, bool)],
    scrub: bool,
) -> Option<&'a str> {
    // (name, animation playing, screen scrubbing)
    let (name, _, scrubbing) = windows.iter().find(|(_, playing, _)| *playing)?;
    if scrub && !scrubbing {
        return None;
    }
    Some(name.as_str())
}

/// Popup/popover/pie-menu handle creation requires a window in context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PopupHandle {
    Menu { title: String, icon: i32 },
    Popover { width_units: i32, from_active_button: bool, auto_keymap: bool },
    PieMenu { title: String, icon: i32 },
}

pub fn popup_menu_begin(
    has_window: bool,
    title: &str,
    icon: i32,
) -> Result<PopupHandle, String> {
    if !has_window {
        return Err("context \"window\" is None".to_string());
    }
    Ok(PopupHandle::Menu { title: title.to_string(), icon })
}

pub fn popover_begin(
    has_window: bool,
    ui_units_x: i32,
    from_active_button: bool,
    auto_keymap: bool,
) -> Result<PopupHandle, String> {
    if !has_window {
        return Err("context \"window\" is None".to_string());
    }
    Ok(PopupHandle::Popover { width_units: ui_units_x, from_active_button, auto_keymap })
}

pub fn pie_menu_begin(has_window: bool, title: &str, icon: i32) -> Result<PopupHandle, String> {
    if !has_window {
        return Err("context \"window\" is None".to_string());
    }
    Ok(PopupHandle::PieMenu { title: title.to_string(), icon })
}

/// Gizmo-group ensure/unlink guard: the group must exist and must not be
/// persistent.
pub fn gizmo_group_type_for_add_remove(
    idname: &str,
    known_groups: &[(&str, bool)],
) -> Result<(), String> {
    match known_groups.iter().find(|(name, _)| *name == idname) {
        None => Err(format!("Gizmo group type '{idname}' not found!")),
        Some((_, true)) => Err(format!(
            "Gizmo group '{idname}' has 'PERSISTENT' option set!"
        )),
        Some((_, false)) => Ok(()),
    }
}

/// Asset-library loading status reports, in arrival order.
#[derive(Debug, Clone, PartialEq)]
pub enum AssetLibraryStatus {
    BeginLoading { url: String, timeout: f32 },
    StillLoading { url: String },
    MetafilesInPlace { url: String },
    LoadedNewPages { url: String },
    LoadedNewPreview { path: String },
    FileProgress { url: String, size_bytes: i64 },
    FileSucceeded { library_url: String, file_url: String, local_path: String },
    FileFailed { library_url: String, file_url: String, local_path: String },
    FinishedDownloadQueue,
    FinishedLoading { url: String },
    FailedLoading { url: String, message: Option<String> },
}

/// Join the split 32-bit halves of a file size. The high half is shifted
/// by 31, not 32, matching the upstream workaround.
pub fn asset_file_size_bytes(high: i32, low: i32) -> i64 {
    ((high as i64) << 31) + low as i64
}

pub fn asset_library_failed_loading(url: &str, message: &str) -> AssetLibraryStatus {
    AssetLibraryStatus::FailedLoading {
        url: url.to_string(),
        message: if message.is_empty() {
            None
        } else {
            Some(message.to_string())
        },
    }
}

/// Generic operator-invoke parameter flags (`rna_generic_op_invoke`).
pub const WM_GEN_INVOKE_EVENT: i32 = 1 << 0;
pub const WM_GEN_INVOKE_SIZE: i32 = 1 << 1;
pub const WM_GEN_INVOKE_RETURN: i32 = 1 << 2;

/// Parameter identifiers the generic invoke helper adds for a flag set,
/// beyond the always-present `operator` parameter.
pub fn generic_invoke_parameters(flag: i32) -> Vec<&'static str> {
    let mut params = vec!["operator"];
    if flag & WM_GEN_INVOKE_EVENT != 0 {
        params.push("event");
    }
    if flag & WM_GEN_INVOKE_SIZE != 0 {
        params.push("width");
    }
    if flag & WM_GEN_INVOKE_RETURN != 0 {
        params.push("result");
    }
    params
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definitions() {
        assert_eq!(FUNCTION_DEFS.len(), 79);
        assert_eq!(find_function("Window", "cursor_warp").unwrap().callback, "WM_cursor_warp");
        assert_eq!(find_function("WindowManager", "progress_begin").unwrap().parameters.len(), 2);
        assert_eq!(PROPERTY_DEFS.len(), 5);
        // Four generic-invoke parameters plus `is_interface_locked`,
        // which upstream defines on WindowManager itself
        // (`srna.add_bool("is_interface_locked")` in RNA_api_wm).
        assert_eq!(
            PROPERTY_DEFS
                .iter()
                .filter(|p| p.struct_name == "(generic operator invoke)")
                .count(),
            4
        );
        assert_eq!(
            find_property("WindowManager", "is_interface_locked").unwrap().kind,
            "bool"
        );
        let cursor = enum_item_by_identifier(ENUM_RNA_ENUM_WINDOW_CURSOR_ITEMS_DATA, "DEFAULT").unwrap();
        assert_eq!(cursor.value, Some(1));
        assert_eq!(
            enum_item_by_identifier(ENUM_RNA_OPERATOR_POPUP_ICON_ITEMS, "WARNING").unwrap().value,
            Some(0)
        );
    }

    #[test]
    fn idname_conversion_round_trips() {
        assert_eq!(operator_bl_idname("mesh.move"), "MESH_OT_move");
        assert_eq!(operator_py_idname("MESH_OT_move"), "mesh.move");
        assert_eq!(operator_bl_idname("plain"), "plain");
    }

    #[test]
    fn modifier_flag_encoding() {
        assert_eq!(keymap_item_modifier_flag(true, 0, 0, 0, 0, 0), KM_ANY);
        assert_eq!(
            keymap_item_modifier_flag(false, KM_MOD_HELD, KM_ANY, 0, 0, 0),
            KM_SHIFT | (KM_CTRL << 8)
        );
    }

    #[test]
    fn keymap_item_creation_rules() {
        let mut keymap = KeyMap { idname: "3D View".into(), ..Default::default() };
        let item = keymap
            .item_new("mesh.move", 0x47, KM_PRESS, false, KM_MOD_HELD, 0, 0, 0, 0, 0, 0, false, false)
            .unwrap()
            .clone();
        assert_eq!(item.idname, "MESH_OT_move");
        assert_ne!(item.flag & KMI_REPEAT_IGNORE, 0);
        keymap.flag |= KEYMAP_MODAL;
        assert!(keymap
            .item_new("mesh.move", 0x47, KM_PRESS, false, 0, 0, 0, 0, 0, 0, 0, true, false)
            .is_err());
        // Modal item with delayed propvalue lookup.
        let (item, warning) = keymap
            .item_new_modal("CONFIRM", LEFTMOUSE, KM_PRESS, false, 0, 0, 0, 0, 0, 0, 0, true)
            .unwrap();
        assert_eq!(item.propvalue_str, "CONFIRM");
        assert!(warning.is_none());
        keymap.modal_items = Some(vec![(1, "CONFIRM".into())]);
        let (item, _) = keymap
            .item_new_modal("CONFIRM", LEFTMOUSE, KM_PRESS, false, 0, 0, 0, 0, 0, 0, 0, true)
            .unwrap();
        assert_eq!(item.propvalue, 1);
        let (_, warning) = keymap
            .item_new_modal("NOPE", LEFTMOUSE, KM_PRESS, false, 0, 0, 0, 0, 0, 0, 0, true)
            .unwrap();
        assert!(warning.is_some());
    }

    #[test]
    fn keyconfig_rules() {
        let mut config = KeyConfig { idname: "addon".into(), is_addon: true, ..Default::default() };
        assert!(config.keymap_new("Modal Map", 0, 0, true, false).is_err());
        config.keymap_new("3D View", 1, 0, false, true).unwrap();
        assert_ne!(config.keymaps[0].flag & KEYMAP_TOOL, 0);
        assert!(config.keymap_find("3D View", 1, 0).is_some());
        assert!(config.keymap_remove("Missing").is_err());
    }

    #[test]
    fn progress_state() {
        let mut progress = ProgressState::default();
        progress.begin(0.0, 0.0);
        assert!(!progress.is_valid);
        progress.begin(10.0, 20.0);
        assert_eq!(progress.update(15.0), Some(0.5));
        assert!(!progress.end(false));
        assert!(progress.is_valid);
        assert!(progress.end(true));
        assert_eq!(progress.update(15.0), None);
    }

    #[test]
    fn event_simulate_validation() {
        assert!(event_add_simulate(false, LEFTMOUSE, KM_PRESS, None, 0, 0, false, false, false, false, false).is_err());
        assert!(event_add_simulate(true, LEFTMOUSE, KM_NOTHING, None, 0, 0, false, false, false, false, false).is_err());
        assert!(event_add_simulate(true, MOUSEMOVE, KM_PRESS, None, 0, 0, false, false, false, false, false).is_err());
        assert!(event_add_simulate(true, 0x41, KM_PRESS, Some("ab"), 0, 0, false, false, false, false, false).is_err());
        let event = event_add_simulate(true, 0x41, KM_PRESS, Some("a"), 3, 4, true, false, false, false, false).unwrap();
        assert_eq!(event.modifier, KM_SHIFT);
        assert_eq!(event.unicode, "a");
    }

    #[test]
    fn misc_helpers() {
        let windows = vec![("main".to_string(), true, false)];
        assert_eq!(find_playing_window(&windows, false), Some("main"));
        assert_eq!(find_playing_window(&windows, true), None);
        assert!(popup_menu_begin(false, "Title", 0).is_err());
        assert!(gizmo_group_type_for_add_remove("GG", &[("GG", true)]).is_err());
        assert_eq!(asset_file_size_bytes(1, 5), (1i64 << 31) + 5);
        assert_eq!(
            generic_invoke_parameters(WM_GEN_INVOKE_EVENT | WM_GEN_INVOKE_RETURN),
            vec!["operator", "event", "result"]
        );
    }
}
