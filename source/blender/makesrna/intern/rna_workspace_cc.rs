// Rust port of upstream Blender file `source/blender/makesrna/intern/rna_workspace.cc`.
//
// WorkSpace data-block, its owner-id tags and tools, and the WorkSpaceTool type with mode/brush-type item selection.
//
// Upstream commit: 7d892b4e. Write-only conversion phase: this file is
// self-contained, neighbouring types are duplicated locally, and module
// wiring/deduplication happens in a later phase.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_workspace.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 505;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: paint/brush system answers (use_paint_canvas, brush-type items), asset-library reference conversion, sequencer scene/time sync, notifier delivery and RNA runtime registration not wired; accessors and collections modelled over stand-ins";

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
    StructDef { name: "wmOwnerID", parent: None, label: "Work Space UI Tag", description: "", sdna: Some("wmOwnerID"), nested: None, icon: None, flags: &[] },
    StructDef { name: "wmOwnerIDs", parent: None, label: "WorkSpace UI Tags", description: "", sdna: Some("WorkSpace"), nested: None, icon: None, flags: &[] },
    StructDef { name: "WorkSpaceTool", parent: None, label: "Work Space Tool", description: "", sdna: Some("bToolRef"), nested: None, icon: None, flags: &[] },
    StructDef { name: "wmTools", parent: None, label: "WorkSpace UI Tags", description: "", sdna: Some("WorkSpace"), nested: None, icon: None, flags: &[] },
    StructDef { name: "WorkSpace", parent: Some("ID"), label: "Workspace", description: "Workspace data-block, defining the working environment for the user", sdna: Some("WorkSpace"), nested: None, icon: Some("ICON_WORKSPACE"), flags: &[] },
];

pub static PROPERTY_DEFS: &[PropertyDef] = &[
    PropertyDef { struct_name: "wmOwnerID", identifier: "name", kind: "string", extra_args: "", label: "Name", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["name_property"] },
    PropertyDef { struct_name: "WorkSpaceTool", identifier: "idname", kind: "string", extra_args: "", label: "Identifier", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["name_property"] },
    PropertyDef { struct_name: "WorkSpaceTool", identifier: "idname_fallback", kind: "string", extra_args: "", label: "Identifier Fallback", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "WorkSpaceTool", identifier: "index", kind: "int", extra_args: "", label: "Index", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_WorkSpaceTool_index_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "WorkSpaceTool", identifier: "space_type", kind: "enum", extra_args: "", label: "Space Type", description: "", sdna: Some("space_type"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_space_type_items"), funcs: &[], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "WorkSpaceTool", identifier: "mode", kind: "enum", extra_args: "", label: "Tool Mode", description: "", sdna: Some("mode"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_dummy_DEFAULT_items"), funcs: &["nullptr", "nullptr", "rna_WorkSpace_tools_mode_itemf"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "WorkSpaceTool", identifier: "use_paint_canvas", kind: "bool", extra_args: "", label: "Use Paint Canvas", description: "Does this tool use a painting canvas", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_WorkSpaceTool_use_paint_canvas_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "WorkSpaceTool", identifier: "has_datablock", kind: "bool", extra_args: "", label: "Has Data-Block", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_WorkSpaceTool_has_datablock_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "WorkSpaceTool", identifier: "use_brushes", kind: "bool", extra_args: "", label: "Uses Brushes", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_WorkSpaceTool_use_brushes_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "WorkSpaceTool", identifier: "brush_type", kind: "enum", extra_args: "", label: "Brush Type", description: "If the tool uses brushes and is limited to a specific brush type, the identifier of the brush type", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_dummy_DEFAULT_items"), funcs: &["rna_WorkSpaceTool_brush_type_get", "nullptr", "rna_WorkSpaceTool_brush_type_itemf"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "WorkSpaceTool", identifier: "widget", kind: "string", extra_args: "", label: "Widget", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_WorkSpaceTool_widget_get", "rna_WorkSpaceTool_widget_length"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "WorkSpace", identifier: "screens", kind: "collection", extra_args: "", label: "Screens", description: "Screen layouts of a workspace", sdna: Some("layouts"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_workspace_screens_begin", "nullptr", "nullptr", "rna_workspace_screens_item_get"], update: None, struct_type: Some("Screen"), flags: &[] },
    PropertyDef { struct_name: "WorkSpace", identifier: "owner_ids", kind: "collection", extra_args: "", label: "UI Tags", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("wmOwnerID"), flags: &[] },
    PropertyDef { struct_name: "WorkSpace", identifier: "tools", kind: "collection", extra_args: "", label: "Tools", description: "", sdna: Some("tools"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("WorkSpaceTool"), flags: &[] },
    PropertyDef { struct_name: "WorkSpace", identifier: "object_mode", kind: "enum", extra_args: "", label: "Object Mode", description: "Switch to this object mode when activating the workspace", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_workspace_object_mode_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
    PropertyDef { struct_name: "WorkSpace", identifier: "use_pin_scene", kind: "bool", extra_args: "", label: "Pin Scene", description: "Remember the last used scene for the workspace and switch to it whenever this workspace is activated again", sdna: Some("flags, WORKSPACE_USE_PIN_SCENE"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("NC_WORKSPACE"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "WorkSpace", identifier: "use_filter_by_owner", kind: "bool", extra_args: "", label: "Use UI Tags", description: "Filter the UI by tags", sdna: Some("flags, WORKSPACE_USE_FILTER_BY_ORIGIN"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_window_update_all"), struct_type: None, flags: &["animatable(false)"] },
    PropertyDef { struct_name: "WorkSpace", identifier: "sequencer_scene", kind: "pointer", extra_args: "", label: "Sequencer Scene", description: "", sdna: Some("sequencer_scene"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("NC_WINDOW"), struct_type: None, flags: &["editable", "no_ownership", "context_update"] },
    PropertyDef { struct_name: "WorkSpace", identifier: "use_scene_time_sync", kind: "bool", extra_args: "", label: "Sync Scene Time", description: "Set the active scene and time based on the current scene strip", sdna: Some("flags, WORKSPACE_SYNC_SCENE_TIME"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("NC_WINDOW"), struct_type: None, flags: &["context_update"] },
    PropertyDef { struct_name: "WorkSpace", identifier: "use_strip_scene_range_for_playback", kind: "bool", extra_args: "", label: "Limit Playback Range to Scene Strip under playhead", description: "In the active workspace, limit playback of a scene used as a strip in the sequencer scene to the frame range of the strip under the playhead", sdna: Some("flags, WORKSPACE_USE_STRIP_SCENE_RANGE_FOR_PLAYBACK"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("NC_WINDOW"), struct_type: None, flags: &["animatable(false)", "context_update"] },
];

pub static FUNCTION_DEFS: &[FunctionDef] = &[
    FunctionDef { struct_name: "wmOwnerIDs", identifier: "new", callback: "rna_WorkSpace_owner_ids_new", description: "Add ui tag", flags: &[], parameters: &[
        PropertyDef { struct_name: "wmOwnerIDs", identifier: "name", kind: "string", extra_args: "", label: "", description: "New name for the tag", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("\"Name\""), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "wmOwnerIDs", identifier: "owner_id", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("wmOwnerID"), flags: &["never_null", "function_return"] },
    ] },
    FunctionDef { struct_name: "wmOwnerIDs", identifier: "remove", callback: "rna_WorkSpace_owner_ids_remove", description: "Remove ui tag", flags: &["use_reports"], parameters: &[
        PropertyDef { struct_name: "wmOwnerIDs", identifier: "owner_id", kind: "pointer", extra_args: "", label: "", description: "Tag to remove", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("wmOwnerID"), flags: &["never_null", "required", "rna_pointer_ref"] },
    ] },
    FunctionDef { struct_name: "wmOwnerIDs", identifier: "clear", callback: "rna_WorkSpace_owner_ids_clear", description: "Remove all tags", flags: &[], parameters: &[
    ] },
    FunctionDef { struct_name: "wmTools", identifier: "from_space_view3d_mode", callback: "rna_WorkSpace_tools_from_space_view3d_mode", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "wmTools", identifier: "mode", kind: "enum", extra_args: "", label: "", description: "Object mode", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_context_mode_items"), funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "wmTools", identifier: "create", kind: "bool", extra_args: "", label: "Create", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "wmTools", identifier: "result", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("WorkSpaceTool"), flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "wmTools", identifier: "from_space_image_mode", callback: "rna_WorkSpace_tools_from_space_image_mode", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "wmTools", identifier: "mode", kind: "enum", extra_args: "", label: "", description: "Image space mode", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_space_image_mode_all_items"), funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "wmTools", identifier: "create", kind: "bool", extra_args: "", label: "Create", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "wmTools", identifier: "result", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("WorkSpaceTool"), flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "wmTools", identifier: "from_space_node", callback: "rna_WorkSpace_tools_from_space_node", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "wmTools", identifier: "create", kind: "bool", extra_args: "", label: "Create", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "wmTools", identifier: "result", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("WorkSpaceTool"), flags: &["function_return"] },
    ] },
    FunctionDef { struct_name: "wmTools", identifier: "from_space_sequencer", callback: "rna_WorkSpace_tools_from_space_sequencer", description: "", flags: &[], parameters: &[
        PropertyDef { struct_name: "wmTools", identifier: "mode", kind: "enum", extra_args: "", label: "", description: "Sequencer view type", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_space_sequencer_view_type_items"), funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "wmTools", identifier: "create", kind: "bool", extra_args: "", label: "Create", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "wmTools", identifier: "result", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("WorkSpaceTool"), flags: &["function_return"] },
    ] },
];

// ---------------------------------------------------------------------------
// Runtime behaviour over local workspace stand-ins.
// ---------------------------------------------------------------------------

/// Space types tools can be keyed by (DNA_space_enums.h).
pub const SPACE_VIEW3D: i32 = 1;
pub const SPACE_IMAGE: i32 = 6;
pub const SPACE_SEQ: i32 = 8;
pub const SPACE_NODE: i32 = 16;

/// `WorkSpace.flags` bits (DNA_workspace_types.h).
pub const WORKSPACE_USE_FILTER_BY_ORIGIN: i32 = 1 << 1;
pub const WORKSPACE_USE_PIN_SCENE: i32 = 1 << 2;
pub const WORKSPACE_SYNC_SCENE_TIME: i32 = 1 << 3;
pub const WORKSPACE_USE_STRIP_SCENE_RANGE_FOR_PLAYBACK: i32 = 1 << 4;

/// Tool runtime flag bits (DNA_workspace_types.h).
pub const TOOLREF_FLAG_FALLBACK_KEYMAP: i32 = 1 << 0;
pub const TOOLREF_FLAG_USE_BRUSHES: i32 = 1 << 1;

/// The `asset_library` property is added by a shared helper in another
/// file, so it is recorded here rather than in the generated table.
pub const ASSET_LIBRARY_PROPERTY: PropertyDef = PropertyDef {
    struct_name: "WorkSpace",
    identifier: "asset_library",
    kind: "enum",
    extra_args: "",
    label: "Asset Library",
    description: "Active asset library to show in the UI, not used by the Asset Browser (which has its own active asset library)",
    sdna: None,
    range: None,
    soft_range: None,
    step: None,
    precision: None,
    default_value: None,
    enum_items: None,
    funcs: &["rna_WorkSpace_asset_library_get", "rna_WorkSpace_asset_library_set"],
    update: None,
    struct_type: None,
    flags: &["update(NC_ASSET | ND_ASSET_LIST_READING)"],
};

/// Notifier kinds raised by the update callbacks in this file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceNotifier {
    Window,
    /// Object/modifier removed (owner-id clear).
    ObjectModifierRemoved,
}

/// Runtime half of a tool reference; only the fields the getters read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToolRefRuntime {
    pub index: i32,
    pub data_block: String,
    pub flag: i32,
    pub brush_type: i32,
    pub gizmo_group: String,
}

/// Local stand-in for `bToolRef` (`WorkSpaceTool`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToolRef {
    pub idname: String,
    pub idname_fallback: String,
    pub space_type: i32,
    pub mode: i32,
    pub runtime: Option<ToolRefRuntime>,
    /// Whether the paint system says this tool uses a canvas. The real
    /// answer comes from the paint/brush system, modelled here as data.
    pub uses_paint_canvas: bool,
}

impl ToolRef {
    pub fn index(&self) -> i32 {
        self.runtime.as_ref().map_or(0, |rt| rt.index)
    }
    pub fn use_paint_canvas(&self) -> bool {
        self.uses_paint_canvas
    }
    pub fn has_datablock(&self) -> bool {
        self.runtime
            .as_ref()
            .map_or(false, |rt| !rt.data_block.is_empty())
    }
    pub fn use_brushes(&self) -> bool {
        self.runtime
            .as_ref()
            .map_or(false, |rt| rt.flag & TOOLREF_FLAG_USE_BRUSHES != 0)
    }
    /// Brush type, or -1 (`ANY`) without a runtime record.
    pub fn brush_type(&self) -> i32 {
        self.runtime.as_ref().map_or(-1, |rt| rt.brush_type)
    }
    pub fn widget(&self) -> &str {
        self.runtime.as_ref().map_or("", |rt| rt.gizmo_group.as_str())
    }
    pub fn widget_length(&self) -> usize {
        self.widget().len()
    }
    /// Which enum table supplies the `mode` items for this tool's space.
    /// Returns the table name; the tables themselves live with the space
    /// definitions. Unknown spaces fall back to the dummy table.
    pub fn mode_items_table(&self) -> &'static str {
        match self.space_type {
            SPACE_VIEW3D => "rna_enum_context_mode_items",
            SPACE_IMAGE => "rna_enum_space_image_mode_all_items",
            SPACE_SEQ => "rna_enum_space_sequencer_view_type_items",
            _ => "rna_enum_dummy_DEFAULT_items",
        }
    }
}

/// One brush-type enum entry for the dynamic `brush_type` items. The list
/// always starts with the `ANY` (-1) entry; paint-mode-specific entries
/// follow when a paint mode is known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrushTypeItem {
    pub value: i32,
    pub identifier: String,
    pub name: String,
    pub description: String,
}

pub fn brush_type_items(paint_mode_items: Option<&[BrushTypeItem]>) -> Vec<BrushTypeItem> {
    let mut items = vec![BrushTypeItem {
        value: -1,
        identifier: "ANY".to_string(),
        name: "Any".to_string(),
        description: "Do not limit this tool to a specific brush type".to_string(),
    }];
    if let Some(extra) = paint_mode_items {
        items.extend(extra.iter().cloned());
    }
    items
}

/// A workspace layout: a name plus the screen it shows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorkSpaceLayout {
    pub name: String,
    pub screen: String,
}

/// Local stand-in for the `WorkSpace` data-block.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorkSpace {
    pub name: String,
    pub layouts: Vec<WorkSpaceLayout>,
    pub owner_ids: Vec<String>,
    pub tools: Vec<ToolRef>,
    pub object_mode: i32,
    pub flags: i32,
    /// Asset-library reference as its enum value.
    pub asset_library: i32,
    pub sequencer_scene: Option<String>,
    pub notifiers: Vec<WorkspaceNotifier>,
    /// Sequencer sync requests recorded by the update callbacks.
    pub sync_scene_time_requests: u32,
    pub sync_strip_range_requests: u32,
}

impl WorkSpace {
    /// Screens shown by the layouts, in layout order.
    pub fn screens(&self) -> Vec<&str> {
        self.layouts.iter().map(|layout| layout.screen.as_str()).collect()
    }

    // -- owner_ids ---------------------------------------------------------
    pub fn owner_ids_new(&mut self, name: &str) -> &str {
        self.owner_ids.push(name.to_string());
        self.notifiers.push(WorkspaceNotifier::Window);
        self.owner_ids.last().expect("just pushed").as_str()
    }
    pub fn owner_ids_remove(&mut self, name: &str) -> Result<(), String> {
        match self.owner_ids.iter().position(|tag| tag == name) {
            Some(index) => {
                self.owner_ids.remove(index);
                self.notifiers.push(WorkspaceNotifier::Window);
                Ok(())
            }
            None => Err(format!(
                "wmOwnerID '{name}' not in workspace '{}'",
                self.name
            )),
        }
    }
    pub fn owner_ids_clear(&mut self) {
        self.owner_ids.clear();
        self.notifiers.push(WorkspaceNotifier::ObjectModifierRemoved);
    }

    // -- tools -------------------------------------------------------------
    fn tool_from_key(&mut self, space_type: i32, mode: i32, create: bool) -> Option<&mut ToolRef> {
        if let Some(index) = self
            .tools
            .iter()
            .position(|tool| tool.space_type == space_type && tool.mode == mode)
        {
            return Some(&mut self.tools[index]);
        }
        if !create {
            return None;
        }
        self.tools.push(ToolRef {
            space_type,
            mode,
            ..Default::default()
        });
        self.tools.last_mut()
    }
    pub fn tool_from_space_view3d_mode(&mut self, mode: i32, create: bool) -> Option<&mut ToolRef> {
        self.tool_from_key(SPACE_VIEW3D, mode, create)
    }
    pub fn tool_from_space_image_mode(&mut self, mode: i32, create: bool) -> Option<&mut ToolRef> {
        self.tool_from_key(SPACE_IMAGE, mode, create)
    }
    pub fn tool_from_space_node(&mut self, create: bool) -> Option<&mut ToolRef> {
        self.tool_from_key(SPACE_NODE, 0, create)
    }
    pub fn tool_from_space_sequencer(&mut self, mode: i32, create: bool) -> Option<&mut ToolRef> {
        self.tool_from_key(SPACE_SEQ, mode, create)
    }

    // -- flags -------------------------------------------------------------
    fn flag(&self, bit: i32) -> bool {
        self.flags & bit != 0
    }
    pub fn use_pin_scene(&self) -> bool {
        self.flag(WORKSPACE_USE_PIN_SCENE)
    }
    pub fn set_use_pin_scene(&mut self, value: bool) {
        set_flag_from_test(&mut self.flags, value, WORKSPACE_USE_PIN_SCENE);
    }
    pub fn use_filter_by_owner(&self) -> bool {
        self.flag(WORKSPACE_USE_FILTER_BY_ORIGIN)
    }
    pub fn set_use_filter_by_owner(&mut self, value: bool) {
        set_flag_from_test(&mut self.flags, value, WORKSPACE_USE_FILTER_BY_ORIGIN);
        // `rna_window_update_all` raises a plain window notifier.
        self.notifiers.push(WorkspaceNotifier::Window);
    }
    pub fn use_scene_time_sync(&self) -> bool {
        self.flag(WORKSPACE_SYNC_SCENE_TIME)
    }
    pub fn set_use_scene_time_sync(&mut self, value: bool) {
        set_flag_from_test(&mut self.flags, value, WORKSPACE_SYNC_SCENE_TIME);
        self.sync_scene_time_update();
    }
    pub fn use_strip_scene_range_for_playback(&self) -> bool {
        self.flag(WORKSPACE_USE_STRIP_SCENE_RANGE_FOR_PLAYBACK)
    }
    pub fn set_use_strip_scene_range_for_playback(&mut self, value: bool) {
        set_flag_from_test(
            &mut self.flags,
            value,
            WORKSPACE_USE_STRIP_SCENE_RANGE_FOR_PLAYBACK,
        );
        self.sync_strip_range_update();
    }
    pub fn set_sequencer_scene(&mut self, scene: Option<String>) {
        self.sequencer_scene = scene;
        self.sync_scene_time_update();
    }
    /// `rna_workspace_sync_scene_time_update`: sync active scene/time with
    /// the scene strip, then sync the strip range.
    fn sync_scene_time_update(&mut self) {
        self.sync_scene_time_requests += 1;
        self.sync_strip_range_requests += 1;
    }
    /// `rna_workspace_strip_scene_range_update`.
    fn sync_strip_range_update(&mut self) {
        self.sync_strip_range_requests += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definitions() {
        assert_eq!(STRUCT_DEFS.len(), 5);
        assert_eq!(find_struct("WorkSpace").unwrap().parent, Some("ID"));
        assert_eq!(properties_of("WorkSpaceTool").count(), 10);
        assert_eq!(FUNCTION_DEFS.len(), 7);
        assert_eq!(ASSET_LIBRARY_PROPERTY.identifier, "asset_library");
        let screens = find_property("WorkSpace", "screens").unwrap();
        assert_eq!(screens.struct_type, Some("Screen"));
    }

    #[test]
    fn owner_id_lifecycle() {
        let mut workspace = WorkSpace { name: "Layout".into(), ..Default::default() };
        workspace.owner_ids_new("Tag");
        assert_eq!(workspace.owner_ids, vec!["Tag".to_string()]);
        assert!(workspace.owner_ids_remove("Missing").is_err());
        workspace.owner_ids_remove("Tag").unwrap();
        workspace.owner_ids_new("A");
        workspace.owner_ids_clear();
        assert!(workspace.owner_ids.is_empty());
        assert_eq!(
            workspace.notifiers.last(),
            Some(&WorkspaceNotifier::ObjectModifierRemoved)
        );
    }

    #[test]
    fn tools_keyed_by_space_and_mode() {
        let mut workspace = WorkSpace::default();
        assert!(workspace.tool_from_space_view3d_mode(1, false).is_none());
        workspace.tool_from_space_view3d_mode(1, true).unwrap().idname = "builtin.move".into();
        assert_eq!(workspace.tool_from_space_view3d_mode(1, false).unwrap().idname, "builtin.move");
        assert!(workspace.tool_from_space_node(true).is_some());
        assert_eq!(workspace.tools.len(), 2);
        assert_eq!(workspace.tools[0].mode_items_table(), "rna_enum_context_mode_items");
        assert_eq!(workspace.tools[1].mode_items_table(), "rna_enum_dummy_DEFAULT_items");
    }

    #[test]
    fn tool_runtime_getters_default_without_runtime() {
        let tool = ToolRef::default();
        assert_eq!(tool.index(), 0);
        assert_eq!(tool.brush_type(), -1);
        assert!(!tool.has_datablock());
        assert!(!tool.use_brushes());
        assert_eq!(tool.widget(), "");
        let items = brush_type_items(None);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].identifier, "ANY");
    }

    #[test]
    fn flag_accessors_and_sync_requests() {
        let mut workspace = WorkSpace::default();
        workspace.set_use_pin_scene(true);
        assert!(workspace.use_pin_scene());
        workspace.set_use_scene_time_sync(true);
        assert!(workspace.use_scene_time_sync());
        assert_eq!(workspace.sync_scene_time_requests, 1);
        assert_eq!(workspace.sync_strip_range_requests, 1);
        workspace.set_use_strip_scene_range_for_playback(true);
        assert_eq!(workspace.sync_strip_range_requests, 2);
    }
}
