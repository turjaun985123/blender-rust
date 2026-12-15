// Rust port of upstream Blender file `source/blender/makesrna/intern/rna_workspace_api.cc`.
//
// WorkSpace status-text function and WorkSpaceTool setup/refresh/property-group API functions.
//
// Upstream commit: 7d892b4e. Write-only conversion phase: this file is
// self-contained, neighbouring types are duplicated locally, and module
// wiring/deduplication happens in a later phase.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_workspace_api.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 191;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: tool-system hand-off (WM_toolsystem_ref_set_from_runtime / sync from context), operator/gizmo-group property-group creation in the real registries, and status-bar display modelled over stand-ins; RNA runtime registration not wired";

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
];

pub static FUNCTION_DEFS: &[FunctionDef] = &[
    FunctionDef { struct_name: "WorkSpace", identifier: "status_text_set_internal", callback: "ED_workspace_status_text", description: "Set the status bar text, typically key shortcuts for modal operators", flags: &["use_context", "no_self"], parameters: &[
        PropertyDef { struct_name: "WorkSpace", identifier: "text", kind: "string", extra_args: "", label: "Text", description: "New string for the status bar, None clears the text", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required", "never_null(false)"] },
    ] },
    FunctionDef { struct_name: "WorkSpaceTool", identifier: "setup", callback: "rna_WorkSpaceTool_setup", description: "Set the tool settings", flags: &["use_self_id", "use_context"], parameters: &[
        PropertyDef { struct_name: "WorkSpaceTool", identifier: "idname", kind: "string", extra_args: "", label: "Identifier", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)", "required"] },
        PropertyDef { struct_name: "WorkSpaceTool", identifier: "cursor", kind: "enum", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_window_cursor_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "WorkSpaceTool", identifier: "keymap", kind: "string", extra_args: "", label: "Key Map", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(KMAP_MAX_NAME)"] },
        PropertyDef { struct_name: "WorkSpaceTool", identifier: "gizmo_group", kind: "string", extra_args: "", label: "Gizmo Group", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)"] },
        PropertyDef { struct_name: "WorkSpaceTool", identifier: "brush_type", kind: "enum", extra_args: "", label: "Brush Type", description: "Limit this tool to a specific type of brush", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("-1"), enum_items: Some("rna_enum_dummy_NULL_items"), funcs: &["nullptr", "nullptr", "rna_WorkSpaceTool_brush_type_itemf"], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "WorkSpaceTool", identifier: "data_block", kind: "string", extra_args: "", label: "Data Block", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)"] },
        PropertyDef { struct_name: "WorkSpaceTool", identifier: "operator", kind: "string", extra_args: "", label: "Operator", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)"] },
        PropertyDef { struct_name: "WorkSpaceTool", identifier: "index", kind: "int", extra_args: "", label: "Index", description: "", sdna: None, range: Some(("INT_MIN", "INT_MAX")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "WorkSpaceTool", identifier: "options", kind: "enum_flag", extra_args: "", label: "Tool Options", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("options_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "WorkSpaceTool", identifier: "idname_fallback", kind: "string", extra_args: "", label: "Fallback Identifier", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(MAX_NAME)"] },
        PropertyDef { struct_name: "WorkSpaceTool", identifier: "keymap_fallback", kind: "string", extra_args: "", label: "Fallback Key Map", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["maxlength(KMAP_MAX_NAME)"] },
    ] },
    FunctionDef { struct_name: "WorkSpaceTool", identifier: "operator_properties", callback: "rna_WorkSpaceTool_operator_properties", description: "", flags: &["use_reports"], parameters: &[
        PropertyDef { struct_name: "WorkSpaceTool", identifier: "operator", kind: "string", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "WorkSpaceTool", identifier: "result", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("OperatorProperties"), flags: &["never_null", "rna_pointer", "function_return"] },
    ] },
    FunctionDef { struct_name: "WorkSpaceTool", identifier: "gizmo_group_properties", callback: "rna_WorkSpaceTool_gizmo_group_properties", description: "", flags: &["use_reports"], parameters: &[
        PropertyDef { struct_name: "WorkSpaceTool", identifier: "group", kind: "string", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "WorkSpaceTool", identifier: "result", kind: "pointer", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("GizmoGroupProperties"), flags: &["never_null", "rna_pointer", "function_return"] },
    ] },
    FunctionDef { struct_name: "WorkSpaceTool", identifier: "refresh_from_context", callback: "rna_WorkSpaceTool_refresh_from_context", description: "", flags: &["use_self_id", "use_main"], parameters: &[
    ] },
];

/// Enum items from `options_items` (value resolved from DNA/RNA headers where possible).
pub static ENUM_OPTIONS_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(1), value_expr: "TOOLREF_FLAG_FALLBACK_KEYMAP", identifier: "KEYMAP_FALLBACK", icon: "0", name: "Fallback", description: "" },
    EnumItem { value: Some(2), value_expr: "TOOLREF_FLAG_USE_BRUSHES", identifier: "USE_BRUSHES", icon: "0", name: "Uses Brushes", description: "Allow this tool to use brushes via the asset system" },
];

// ---------------------------------------------------------------------------
// Runtime behaviour: tool setup and status text, over local stand-ins.
// ---------------------------------------------------------------------------

/// `bToolRef_Runtime` flag bits (DNA_workspace_types.h), also the values
/// of the `options` enum-flag parameter of `WorkSpaceTool.setup`.
pub const TOOLREF_FLAG_FALLBACK_KEYMAP: i32 = 1 << 0;
pub const TOOLREF_FLAG_USE_BRUSHES: i32 = 1 << 1;

/// Fixed buffer sizes the setup arguments are copied into. `MAX_NAME` is
/// 64; keymap names allow `KMAP_MAX_NAME` (64 as well in current DNA).
pub const MAX_NAME: usize = 64;
pub const KMAP_MAX_NAME: usize = 64;

/// Runtime half of a workspace tool reference, filled by `setup`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToolRefRuntime {
    pub cursor: i32,
    pub keymap: String,
    pub gizmo_group: String,
    pub data_block: String,
    pub op: String,
    pub brush_type: i32,
    pub index: i32,
    pub flag: i32,
    pub keymap_fallback: String,
}

/// Local stand-in for `bToolRef`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToolRef {
    pub idname: String,
    pub idname_fallback: String,
    pub space_type: i32,
    pub mode: i32,
    pub runtime: Option<ToolRefRuntime>,
    /// Operator/gizmo-group property groups created on demand, by idname.
    pub operator_properties: Vec<String>,
    pub gizmo_group_properties: Vec<String>,
    /// Set by `refresh_from_context`; the real sync reads the context.
    pub refresh_requested: bool,
}

/// Arguments of `WorkSpaceTool.setup`, in parameter order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToolSetupArgs {
    pub idname: String,
    pub cursor: i32,
    pub keymap: String,
    pub gizmo_group: String,
    pub brush_type: i32,
    pub data_block: String,
    pub operator: String,
    pub index: i32,
    pub options: i32,
    pub idname_fallback: String,
    pub keymap_fallback: String,
}

impl ToolRef {
    /// `rna_WorkSpaceTool_setup`: build a runtime record from the
    /// arguments (each string truncated to its DNA buffer), store the
    /// fallback identifier on the tool itself, then hand the record to
    /// the tool system. The hand-off is modelled by installing the
    /// runtime record and adopting `idname`.
    pub fn setup(&mut self, args: &ToolSetupArgs) {
        let runtime = ToolRefRuntime {
            cursor: args.cursor,
            keymap: truncate_utf8(&args.keymap, KMAP_MAX_NAME),
            gizmo_group: truncate_utf8(&args.gizmo_group, MAX_NAME),
            data_block: truncate_utf8(&args.data_block, MAX_NAME),
            op: truncate_utf8(&args.operator, MAX_NAME),
            brush_type: args.brush_type,
            index: args.index,
            flag: args.options,
            keymap_fallback: truncate_utf8(&args.keymap_fallback, KMAP_MAX_NAME),
        };
        self.idname_fallback = truncate_utf8(&args.idname_fallback, MAX_NAME);
        self.idname = truncate_utf8(&args.idname, MAX_NAME);
        self.runtime = Some(runtime);
    }

    /// `rna_WorkSpaceTool_refresh_from_context`.
    pub fn refresh_from_context(&mut self) {
        self.refresh_requested = true;
    }

    /// `rna_WorkSpaceTool_operator_properties`: ensure a property group
    /// for a known operator, otherwise report and return nothing.
    pub fn operator_properties(
        &mut self,
        idname: &str,
        known_operators: &[&str],
    ) -> Result<&str, String> {
        if !known_operators.contains(&idname) {
            return Err(format!("Operator '{idname}' not found!"));
        }
        if !self.operator_properties.iter().any(|name| name == idname) {
            self.operator_properties.push(idname.to_string());
        }
        Ok(self
            .operator_properties
            .iter()
            .find(|name| name.as_str() == idname)
            .expect("just ensured")
            .as_str())
    }

    /// `rna_WorkSpaceTool_gizmo_group_properties`.
    pub fn gizmo_group_properties(
        &mut self,
        idname: &str,
        known_groups: &[&str],
    ) -> Result<&str, String> {
        if !known_groups.contains(&idname) {
            return Err(format!("Gizmo group '{idname}' not found!"));
        }
        if !self.gizmo_group_properties.iter().any(|name| name == idname) {
            self.gizmo_group_properties.push(idname.to_string());
        }
        Ok(self
            .gizmo_group_properties
            .iter()
            .find(|name| name.as_str() == idname)
            .expect("just ensured")
            .as_str())
    }
}

/// Status-bar text holder behind `WorkSpace.status_text_set_internal`.
/// Passing `None` clears the text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatusText {
    pub text: Option<String>,
}

impl StatusText {
    pub fn set_internal(&mut self, text: Option<&str>) {
        self.text = text.map(str::to_string);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn function_definitions() {
        assert_eq!(FUNCTION_DEFS.len(), 5);
        let setup = find_function("WorkSpaceTool", "setup").unwrap();
        assert_eq!(setup.callback, "rna_WorkSpaceTool_setup");
        assert!(setup.has_flag("use_self_id"));
        assert!(setup.has_flag("use_context"));
        assert_eq!(setup.required_parameters().count(), 1);
        let options = setup.parameter("options").unwrap();
        assert_eq!(options.kind, "enum_flag");
        assert_eq!(options.enum_items, Some("options_items"));
        let status = find_function("WorkSpace", "status_text_set_internal").unwrap();
        assert_eq!(status.callback, "ED_workspace_status_text");
    }

    #[test]
    fn options_enum_values() {
        assert_eq!(
            enum_item_by_identifier(ENUM_OPTIONS_ITEMS, "KEYMAP_FALLBACK").unwrap().value,
            Some(TOOLREF_FLAG_FALLBACK_KEYMAP as i64)
        );
        assert_eq!(
            enum_item_by_identifier(ENUM_OPTIONS_ITEMS, "USE_BRUSHES").unwrap().value,
            Some(TOOLREF_FLAG_USE_BRUSHES as i64)
        );
    }

    #[test]
    fn setup_installs_runtime_and_truncates() {
        let mut tool = ToolRef::default();
        let args = ToolSetupArgs {
            idname: "builtin.move".into(),
            keymap: "k".repeat(100),
            options: TOOLREF_FLAG_USE_BRUSHES,
            brush_type: -1,
            ..Default::default()
        };
        tool.setup(&args);
        assert_eq!(tool.idname, "builtin.move");
        let runtime = tool.runtime.as_ref().unwrap();
        assert_eq!(runtime.keymap.len(), KMAP_MAX_NAME - 1);
        assert_eq!(runtime.flag, TOOLREF_FLAG_USE_BRUSHES);
        assert_eq!(runtime.brush_type, -1);
    }

    #[test]
    fn property_groups_ensure_or_report() {
        let mut tool = ToolRef::default();
        assert!(tool.operator_properties("mesh.move", &["mesh.move"]).is_ok());
        assert!(tool.operator_properties("mesh.move", &["mesh.move"]).is_ok());
        assert_eq!(tool.operator_properties.len(), 1);
        assert_eq!(
            tool.operator_properties("nope.op", &[]).unwrap_err(),
            "Operator 'nope.op' not found!"
        );
        assert_eq!(
            tool.gizmo_group_properties("nope", &[]).unwrap_err(),
            "Gizmo group 'nope' not found!"
        );
    }

    #[test]
    fn status_text_clears_with_none() {
        let mut status = StatusText::default();
        status.set_internal(Some("Esc: cancel"));
        assert_eq!(status.text.as_deref(), Some("Esc: cancel"));
        status.set_internal(None);
        assert_eq!(status.text, None);
    }
}
