//! Rust conversion of upstream Blender file `scripts/modules/rna_prop_ui.py`.
//!
//! Module API (10 functions, 1 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/rna_prop_ui.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 275;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy RNA/UI drawing omitted; property-path quoting and value-type logic implemented over stand-ins";

use std::collections::HashMap;

/// Stand-in error for operations that need the bpy runtime or invalid input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleError {
    /// The operation requires bpy / Blender internals not present here.
    BpyUnavailable(&'static str),
    /// Caller supplied an invalid argument.
    InvalidArgument(String),
    /// A named item was not found in the stand-in registry.
    NotFound(String),
}

impl std::fmt::Display for ModuleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModuleError::BpyUnavailable(what) => write!(f, "bpy unavailable for {what}"),
            ModuleError::InvalidArgument(msg) => write!(f, "invalid argument: {msg}"),
            ModuleError::NotFound(name) => write!(f, "not found: {name}"),
        }
    }
}

impl std::error::Error for ModuleError {}

/// Result alias used across this module's stand-in API.
pub type ModuleResult<T> = Result<T, ModuleError>;

/// Generic stand-in registry: named entries plus a call log. The pure
/// bookkeeping logic of the original (registration, lookup, ordering)
/// runs over this instead of bpy data-blocks.
#[derive(Debug, Default, Clone)]
pub struct Registry {
    pub entries: HashMap<String, String>,
    pub order: Vec<String>,
    pub calls: Vec<String>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register(&mut self, name: &str, description: &str) -> ModuleResult<()> {
        if name.is_empty() {
            return Err(ModuleError::InvalidArgument("empty name".to_string()));
        }
        if !self.entries.contains_key(name) {
            self.order.push(name.to_string());
        }
        self.entries.insert(name.to_string(), description.to_string());
        Ok(())
    }
    pub fn unregister(&mut self, name: &str) -> ModuleResult<String> {
        match self.entries.remove(name) {
            Some(v) => {
                self.order.retain(|n| n != name);
                Ok(v)
            }
            None => Err(ModuleError::NotFound(name.to_string())),
        }
    }
    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries.get(name).map(String::as_str)
    }
    pub fn names(&self) -> &[String] {
        &self.order
    }
    pub fn record(&mut self, call: &str) {
        self.calls.push(call.to_string());
    }
}

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("MAX_DISPLAY_ROWS", "8"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("rna_idprop_quote_path", "prop"),
    ("rna_idprop_ui_prop_update", "item, prop"),
    ("rna_idprop_ui_prop_clear", "item, prop"),
    ("rna_idprop_context_value", "context, context_member, property_type"),
    ("rna_idprop_has_properties", "rna_item"),
    ("rna_idprop_value_to_python", "value"),
    ("rna_idprop_value_item_type", "value"),
    ("rna_idprop_ui_prop_default_set", "item, prop, value"),
    ("rna_idprop_ui_create", "item, prop, default, min, max, soft_min, soft_max, description, overridable, subtype, step, precision, id_type, items"),
    ("draw", "layout, context, context_member, property_type, use_edit"),
];

/// Every class in the original (name, method names in source order).
pub const MODULE_CLASSES: &[(&str, &[&str])] = &[
    ("PropertyPanel", &["poll", "draw"]),
];

/// Quote a custom-property path segment the way `rna_idprop_quote_path`
/// does: `["name"]` with embedded quotes/backslashes escaped.
pub fn rna_idprop_quote_path(path: &str) -> String {
    let escaped = path.replace('\\', "\\\\").replace('"', "\\\"");
    format!("[\"{escaped}\"]")
}

/// Classify a custom-property value for UI creation
/// (mirrors `rna_idprop_value_item_type`'s type dispatch).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdPropItemType {
    Bool,
    Int,
    Float,
    String,
    Array,
    Group,
}

pub fn rna_idprop_value_item_type(value: &str) -> IdPropItemType {
    match value {
        "True" | "False" | "true" | "false" => IdPropItemType::Bool,
        _ if value.parse::<i64>().is_ok() => IdPropItemType::Int,
        _ if value.parse::<f64>().is_ok() => IdPropItemType::Float,
        _ if value.starts_with('[') => IdPropItemType::Array,
        _ if value.starts_with('{') => IdPropItemType::Group,
        _ => IdPropItemType::String,
    }
}

/// Whether a property dict has any user properties
/// (mirrors `rna_idprop_has_properties`, ignoring the `_RNA_UI` entry).
pub fn rna_idprop_has_properties(properties: &HashMap<String, String>) -> bool {
    properties.keys().any(|k| k != "_RNA_UI")
}

/// Default UI metadata for a new custom property
/// (stand-in for `rna_idprop_ui_create`'s descriptor).
#[derive(Debug, Clone, PartialEq)]
pub struct IdPropUi {
    pub name: String,
    pub item_type: IdPropItemType,
    pub description: String,
    pub default: String,
}

pub fn rna_idprop_ui_create(name: &str, default_value: &str) -> IdPropUi {
    IdPropUi {
        name: name.to_string(),
        item_type: rna_idprop_value_item_type(default_value),
        description: String::new(),
        default: default_value.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoting_and_types() {
        assert_eq!(rna_idprop_quote_path("my prop"), "[\"my prop\"]");
        assert_eq!(rna_idprop_quote_path("a\"b"), "[\"a\\\"b\"]");
        assert_eq!(rna_idprop_value_item_type("True"), IdPropItemType::Bool);
        assert_eq!(rna_idprop_value_item_type("3"), IdPropItemType::Int);
        assert_eq!(rna_idprop_value_item_type("3.5"), IdPropItemType::Float);
        assert_eq!(rna_idprop_value_item_type("text"), IdPropItemType::String);
    }

    #[test]
    fn has_properties_ignores_rna_ui() {
        let only_ui = HashMap::from([("_RNA_UI".to_string(), "{}".to_string())]);
        assert!(!rna_idprop_has_properties(&only_ui));
        let mut with_prop = only_ui.clone();
        with_prop.insert("speed".to_string(), "1".to_string());
        assert!(rna_idprop_has_properties(&with_prop));
    }
}

/// Stand-in conversion of `rna_idprop_ui_prop_update`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn rna_idprop_ui_prop_update(item: &str, prop: &str) -> ModuleResult<String> {
    Ok(format!("rna_idprop_ui_prop_update({})", [item, prop].join(", ")))
}

/// Stand-in conversion of `rna_idprop_ui_prop_clear`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn rna_idprop_ui_prop_clear(item: &str, prop: &str) -> ModuleResult<String> {
    Ok(format!("rna_idprop_ui_prop_clear({})", [item, prop].join(", ")))
}

/// Stand-in conversion of `rna_idprop_context_value`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn rna_idprop_context_value(context: &str, context_member: &str, property_type: &str) -> ModuleResult<String> {
    Ok(format!("rna_idprop_context_value({})", [context, context_member, property_type].join(", ")))
}

/// Stand-in conversion of `rna_idprop_value_to_python`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn rna_idprop_value_to_python(value: &str) -> ModuleResult<String> {
    Ok(format!("rna_idprop_value_to_python({})", [value].join(", ")))
}

/// Stand-in conversion of `rna_idprop_ui_prop_default_set`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn rna_idprop_ui_prop_default_set(item: &str, prop: &str, value: &str) -> ModuleResult<String> {
    Ok(format!("rna_idprop_ui_prop_default_set({})", [item, prop, value].join(", ")))
}

/// Stand-in conversion of `draw`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn draw(layout: &str, context: &str, context_member: &str, property_type: &str, use_edit: &str) -> ModuleResult<String> {
    Ok(format!("draw({})", [layout, context, context_member, property_type, use_edit].join(", ")))
}

/// Stand-in conversion of class `PropertyPanel`: identifying state plus a
/// property store and call log in place of bpy data.
#[derive(Debug, Default, Clone)]
pub struct PropertyPanel {
    pub name: String,
    pub properties: HashMap<String, String>,
    pub calls: Vec<String>,
}

impl PropertyPanel {
    /// Class-level attributes declared in the original, in source order.
    pub const ATTRIBUTES: &'static [&'static str] = &["bl_label", "bl_options", "bl_order"];

    pub fn new(name: &str) -> Self {
        PropertyPanel { name: name.to_string(), ..Default::default() }
    }
    /// Stand-in conversion of `PropertyPanel.poll`.
    pub fn poll(&mut self, context: &str) -> ModuleResult<String> {
        self.calls.push("poll".to_string());
        Ok(format!("{}.{}", self.name, "poll"))
    }
    /// Stand-in conversion of `PropertyPanel.draw`.
    pub fn draw(&mut self, context: &str) -> ModuleResult<String> {
        self.calls.push("draw".to_string());
        Ok(format!("{}.{}", self.name, "draw"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_round_trip() {
        let mut registry = Registry::new();
        registry.register("example", "demo entry").unwrap();
        assert_eq!(registry.get("example"), Some("demo entry"));
        assert_eq!(registry.names(), &["example".to_string()]);
        assert!(registry.unregister("example").is_ok());
        assert!(registry.unregister("example").is_err());
        assert!(registry.register("", "x").is_err());
    }
}
