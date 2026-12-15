//! Rust conversion of upstream Blender file `scripts/modules/bpy_extras/keyconfig_utils.py`.
//!
//! Module API (3 functions, 0 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bpy_extras/keyconfig_utils.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 155;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy window-manager keyconfig access omitted; addon keymap register/unregister bookkeeping implemented over stand-ins";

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
    ("__all__", "('addon_keymap_register', 'addon_keymap_unregister', 'keyconfig_test')"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("addon_keymap_register", "keymap_data"),
    ("addon_keymap_unregister", "keymap_data"),
    ("keyconfig_test", "kc"),
];

/// One addon keymap binding (stand-in for a keymap item).
#[derive(Debug, Clone, PartialEq)]
pub struct AddonKeymapItem {
    pub keymap_name: String,
    pub operator: String,
    pub event_type: String,
    pub value: String,
}

/// Registry mirroring `addon_keymap_register`/`addon_keymap_unregister`:
/// bindings are grouped by keymap name and removed as a group.
#[derive(Debug, Default, Clone)]
pub struct AddonKeymaps {
    pub items: Vec<AddonKeymapItem>,
}

impl AddonKeymaps {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn addon_keymap_register(&mut self, item: AddonKeymapItem) {
        self.items.push(item);
    }
    /// Remove every binding registered for `keymap_name`; returns count.
    pub fn addon_keymap_unregister(&mut self, keymap_name: &str) -> usize {
        let before = self.items.len();
        self.items.retain(|item| item.keymap_name != keymap_name);
        before - self.items.len()
    }
    pub fn items_for(&self, keymap_name: &str) -> Vec<&AddonKeymapItem> {
        self.items.iter().filter(|item| item.keymap_name == keymap_name).collect()
    }
    /// Sanity check mirroring `keyconfig_test`: every binding must name
    /// an operator and an event type.
    pub fn keyconfig_test(&self) -> ModuleResult<usize> {
        for item in &self.items {
            if item.operator.is_empty() || item.event_type.is_empty() {
                return Err(ModuleError::InvalidArgument(format!(
                    "incomplete binding in keymap {}",
                    item.keymap_name
                )));
            }
        }
        Ok(self.items.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_unregister_by_keymap() {
        let mut keymaps = AddonKeymaps::new();
        keymaps.addon_keymap_register(AddonKeymapItem {
            keymap_name: "3D View".into(), operator: "mesh.add".into(),
            event_type: "A".into(), value: "PRESS".into(),
        });
        keymaps.addon_keymap_register(AddonKeymapItem {
            keymap_name: "Window".into(), operator: "wm.save".into(),
            event_type: "S".into(), value: "PRESS".into(),
        });
        assert_eq!(keymaps.keyconfig_test().unwrap(), 2);
        assert_eq!(keymaps.addon_keymap_unregister("3D View"), 1);
        assert_eq!(keymaps.items_for("Window").len(), 1);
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
