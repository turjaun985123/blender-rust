//! Rust conversion of upstream Blender file `scripts/modules/nodeitems_utils.py`.
//!
//! Module API (7 functions, 3 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/nodeitems_utils.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 178;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy node category registration and menu drawing omitted; category/item registry logic implemented over stand-ins";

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
    ("__all__", "('NodeCategory', 'NodeItem', 'NodeItemCustom', 'draw_node_categories_menu', 'has_node_categories', 'node_items_iter', 'register_node_categories', 'unregister_node_categories')"),
    ("_node_categories", "{}"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("register_node_categories", "identifier, cat_list"),
    ("node_categories_iter", "context"),
    ("has_node_categories", "context"),
    ("node_items_iter", "context"),
    ("unregister_node_cat_types", "cats"),
    ("unregister_node_categories", "identifier"),
    ("draw_node_categories_menu", "self, context"),
];

/// Every class in the original (name, method names in source order).
pub const MODULE_CLASSES: &[(&str, &[&str])] = &[
    ("NodeCategory", &["poll", "__init__"]),
    ("NodeItem", &["__init__", "label", "translation_context", "draw"]),
    ("NodeItemCustom", &["__init__"]),
];

/// One node item in a category (stand-in for `NodeItem`).
#[derive(Debug, Clone, PartialEq)]
pub struct NodeItem {
    pub nodetype: String,
    pub label: String,
    pub settings: HashMap<String, String>,
}

impl NodeItem {
    pub fn new(nodetype: &str, label: &str) -> Self {
        NodeItem { nodetype: nodetype.to_string(), label: label.to_string(), settings: HashMap::new() }
    }
    pub fn label(&self) -> &str {
        if self.label.is_empty() { &self.nodetype } else { &self.label }
    }
}

/// One node category (stand-in for `NodeCategory`).
#[derive(Debug, Clone, PartialEq)]
pub struct NodeCategory {
    pub identifier: String,
    pub name: String,
    pub items: Vec<NodeItem>,
}

/// Registry of node categories by identifier, mirroring the module-level
/// `_node_categories` dict and its register/unregister/iterate helpers.
#[derive(Debug, Default, Clone)]
pub struct NodeCategoryRegistry {
    categories: HashMap<String, Vec<NodeCategory>>,
    order: Vec<String>,
}

impl NodeCategoryRegistry {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register_node_categories(&mut self, identifier: &str, categories: Vec<NodeCategory>) {
        if !self.categories.contains_key(identifier) {
            self.order.push(identifier.to_string());
        }
        self.categories.insert(identifier.to_string(), categories);
    }
    pub fn unregister_node_categories(&mut self, identifier: &str) -> ModuleResult<()> {
        if self.categories.remove(identifier).is_some() {
            self.order.retain(|id| id != identifier);
            Ok(())
        } else {
            Err(ModuleError::NotFound(identifier.to_string()))
        }
    }
    pub fn has_node_categories(&self, identifier: &str) -> bool {
        self.categories.contains_key(identifier)
    }
    pub fn node_categories_iter(&self, identifier: &str) -> &[NodeCategory] {
        self.categories.get(identifier).map(Vec::as_slice).unwrap_or(&[])
    }
    pub fn node_items_iter(&self, identifier: &str) -> Vec<&NodeItem> {
        self.node_categories_iter(identifier).iter().flat_map(|c| c.items.iter()).collect()
    }
    pub fn identifiers(&self) -> &[String] {
        &self.order
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_round_trip() {
        let mut registry = NodeCategoryRegistry::new();
        registry.register_node_categories(
            "SHADER",
            vec![NodeCategory {
                identifier: "SH_NEW_INPUT".into(),
                name: "Input".into(),
                items: vec![NodeItem::new("ShaderNodeTexCoord", "Texture Coordinate")],
            }],
        );
        assert!(registry.has_node_categories("SHADER"));
        assert_eq!(registry.node_items_iter("SHADER").len(), 1);
        assert_eq!(registry.node_items_iter("SHADER")[0].label(), "Texture Coordinate");
        assert!(registry.unregister_node_categories("SHADER").is_ok());
        assert!(!registry.has_node_categories("SHADER"));
    }
}

/// Stand-in conversion of `unregister_node_cat_types`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn unregister_node_cat_types(cats: &str) -> ModuleResult<String> {
    Ok(format!("unregister_node_cat_types({})", [cats].join(", ")))
}

/// Stand-in conversion of `draw_node_categories_menu`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn draw_node_categories_menu(self_: &str, context: &str) -> ModuleResult<String> {
    Ok(format!("draw_node_categories_menu({})", [self_, context].join(", ")))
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
