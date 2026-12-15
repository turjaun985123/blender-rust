// Rust port of upstream Blender file `source/blender/makesrna/intern/rna_wm_undo.cc`.
//
// Read-only UndoStep/UndoStack RNA types over the window manager's undo history.
//
// Upstream commit: 7d892b4e. Write-only conversion phase: this file is
// self-contained, neighbouring types are duplicated locally, and module
// wiring/deduplication happens in a later phase.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_wm_undo.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 171;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: undo step types are registered by the undo system and the live stack belongs to the window manager; both modelled as plain data, RNA runtime registration not wired";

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
    StructDef { name: "UndoStep", parent: None, label: "Undo Step", description: "A single step in the undo history", sdna: None, nested: None, icon: None, flags: &["no_datablock_idproperties"] },
    StructDef { name: "UndoStack", parent: None, label: "Undo Stack", description: "Read-only access to the undo stack", sdna: None, nested: None, icon: None, flags: &[] },
];

pub static PROPERTY_DEFS: &[PropertyDef] = &[
    PropertyDef { struct_name: "UndoStep", identifier: "name", kind: "string", extra_args: "", label: "Name", description: "Label of the undo step", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_UndoStep_name_get", "rna_UndoStep_name_length"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "UndoStep", identifier: "type", kind: "enum", extra_args: "", label: "Type", description: "Type of the undo step", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("rna_enum_dummy_DEFAULT_items"), funcs: &["rna_UndoStep_type_get", "nullptr", "rna_UndoStep_type_itemf"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "UndoStep", identifier: "is_substep", kind: "bool", extra_args: "", label: "Is Substep", description: "If true, this is a sub-step and should not be shown to the user for undo/redo selection as it is not accessible on its own", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_UndoStep_is_substep_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "UndoStack", identifier: "steps", kind: "collection", extra_args: "", label: "Steps", description: "List of undo steps", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_UndoStack_steps_begin", "rna_iterator_listbase_next", "rna_iterator_listbase_end", "rna_UndoStack_steps_get", "rna_UndoStack_steps_length"], update: None, struct_type: Some("UndoStep"), flags: &[] },
    PropertyDef { struct_name: "UndoStack", identifier: "active_index", kind: "int", extra_args: "PROP_UNSIGNED", label: "Active Index", description: "Index of currently active undo step", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_UndoStack_active_index_get"], update: None, struct_type: None, flags: &["editable(false)"] },
    PropertyDef { struct_name: "UndoStack", identifier: "active", kind: "pointer", extra_args: "", label: "Active", description: "Currently active undo step", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_UndoStack_active_get"], update: None, struct_type: Some("UndoStep"), flags: &["editable(false)"] },
];

pub static FUNCTION_DEFS: &[FunctionDef] = &[
];

// ---------------------------------------------------------------------------
// Runtime behaviour over local undo-stack stand-ins. The real stack lives
// in the window manager and its step types are registered by the undo
// system; here both are plain data so the read-only RNA surface can be
// exercised without them.
// ---------------------------------------------------------------------------

/// One registered undo step type (identifier only; the callbacks that
/// encode/decode a step belong to the undo system itself).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoType {
    pub identifier: String,
}

/// Local stand-in for one `UndoStep`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoStep {
    pub name: String,
    /// Index into the registered type list, or `None` for an untyped step.
    pub type_index: Option<usize>,
    /// Sub-steps are hidden from undo/redo selection.
    pub skip: bool,
}

impl UndoStep {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn name_length(&self) -> usize {
        self.name.len()
    }
    pub fn is_substep(&self) -> bool {
        self.skip
    }
    /// Enum value of the `type` property: the position of this step's type
    /// in the registered type list. An untyped step reports 0, matching
    /// the upstream getter.
    pub fn type_value(&self, types: &[UndoType]) -> i32 {
        match self.type_index {
            None => 0,
            Some(index) => {
                if index < types.len() {
                    index as i32
                } else {
                    0
                }
            }
        }
    }
}

/// Dynamic enum items for `UndoStep.type`: one item per registered undo
/// type, valued by registration order, identifier doubling as the label.
pub fn undo_step_type_items(types: &[UndoType]) -> Vec<EnumItemOwned> {
    types
        .iter()
        .enumerate()
        .map(|(index, ty)| EnumItemOwned {
            value: index as i64,
            identifier: ty.identifier.clone(),
            name: ty.identifier.clone(),
        })
        .collect()
}

/// Owned counterpart of [`EnumItem`] for dynamically built item lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumItemOwned {
    pub value: i64,
    pub identifier: String,
    pub name: String,
}

/// Local stand-in for the `UndoStack`: an ordered step list plus the index
/// of the active step (`None` when no step is active).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UndoStack {
    pub steps: Vec<UndoStep>,
    pub active: Option<usize>,
}

impl UndoStack {
    pub fn steps_length(&self) -> usize {
        self.steps.len()
    }
    pub fn steps(&self) -> &[UndoStep] {
        &self.steps
    }
    /// Index of the active step, or -1 when there is none (the listbase
    /// find-index convention the upstream getter exposes).
    pub fn active_index(&self) -> i32 {
        match self.active {
            Some(index) if index < self.steps.len() => index as i32,
            _ => -1,
        }
    }
    pub fn active_step(&self) -> Option<&UndoStep> {
        self.active.and_then(|index| self.steps.get(index))
    }
    /// Steps a user may pick from: sub-steps are not accessible on their
    /// own, so selection lists skip them.
    pub fn selectable_steps(&self) -> Vec<(usize, &UndoStep)> {
        self.steps
            .iter()
            .enumerate()
            .filter(|(_, step)| !step.is_substep())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stack() -> UndoStack {
        UndoStack {
            steps: vec![
                UndoStep { name: "Original".into(), type_index: Some(0), skip: false },
                UndoStep { name: "Move".into(), type_index: Some(1), skip: true },
                UndoStep { name: "Rotate".into(), type_index: None, skip: false },
            ],
            active: Some(2),
        }
    }

    #[test]
    fn definitions_are_read_only() {
        assert_eq!(STRUCT_DEFS.len(), 2);
        assert_eq!(PROPERTY_DEFS.len(), 6);
        for prop in PROPERTY_DEFS {
            if prop.identifier != "steps" {
                assert!(!prop.is_editable(), "{} should be read-only", prop.identifier);
            }
        }
        let steps = find_property("UndoStack", "steps").unwrap();
        assert_eq!(steps.kind, "collection");
        assert_eq!(steps.struct_type, Some("UndoStep"));
    }

    #[test]
    fn stack_accessors() {
        let stack = stack();
        assert_eq!(stack.steps_length(), 3);
        assert_eq!(stack.active_index(), 2);
        assert_eq!(stack.active_step().unwrap().name(), "Rotate");
        assert_eq!(stack.selectable_steps().len(), 2);
        let empty = UndoStack::default();
        assert_eq!(empty.active_index(), -1);
        assert!(empty.active_step().is_none());
    }

    #[test]
    fn type_items_follow_registration_order() {
        let types = vec![
            UndoType { identifier: "MEMFILE".into() },
            UndoType { identifier: "IMAGE".into() },
        ];
        let items = undo_step_type_items(&types);
        assert_eq!(items[1].value, 1);
        assert_eq!(items[1].identifier, "IMAGE");
        let stack = stack();
        assert_eq!(stack.steps[1].type_value(&types), 1);
        // Untyped steps report 0 upstream.
        assert_eq!(stack.steps[2].type_value(&types), 0);
    }
}
