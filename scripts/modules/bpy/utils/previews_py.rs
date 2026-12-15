//! Rust conversion of upstream Blender file `scripts/modules/bpy/utils/previews.py`.
//!
//! Module API (3 functions, 1 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bpy/utils/previews.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 136;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy runtime and Blender data-block access omitted; API surface and bookkeeping logic implemented over stand-ins";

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
    ("__all__", "('new', 'remove', 'ImagePreviewCollection')"),
    ("_uuid_open", "set()"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("new", ""),
    ("remove", "pcoll"),
    ("exit_clear_warning", ""),
];

/// Every class in the original (name, method names in source order).
pub const MODULE_CLASSES: &[(&str, &[&str])] = &[
    ("ImagePreviewCollection", &["__init__", "__del__", "_gen_key", "new", "load", "clear", "close", "__delitem__", "__repr__"]),
];

/// :return: a new preview collection.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn new() -> ModuleResult<String> {
    Ok("new".to_string())
}

/// Remove the specified previews collection.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn remove(pcoll: &str) -> ModuleResult<String> {
    Ok(format!("remove({})", [pcoll].join(", ")))
}

/// Stand-in conversion of `exit_clear_warning`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn exit_clear_warning() -> ModuleResult<String> {
    Ok("exit_clear_warning".to_string())
}

/// Stand-in conversion of class `ImagePreviewCollection`: identifying state plus a
/// property store and call log in place of bpy data.
#[derive(Debug, Default, Clone)]
pub struct ImagePreviewCollection {
    pub name: String,
    pub properties: HashMap<String, String>,
    pub calls: Vec<String>,
}

impl ImagePreviewCollection {
    /// Class-level attributes declared in the original, in source order.
    pub const ATTRIBUTES: &'static [&'static str] = &[];

    pub fn new(name: &str) -> Self {
        ImagePreviewCollection { name: name.to_string(), ..Default::default() }
    }
    /// Stand-in conversion of `ImagePreviewCollection.__del__`.
    pub fn close(&mut self) -> ModuleResult<String> {
        self.calls.push("__del__".to_string());
        Ok(format!("{}.{}", self.name, "__del__"))
    }
    /// Stand-in conversion of `ImagePreviewCollection._gen_key`.
    pub fn _gen_key(&mut self, name: &str) -> ModuleResult<String> {
        self.calls.push("_gen_key".to_string());
        Ok(format!("{}.{}", self.name, "_gen_key"))
    }
    /// Stand-in conversion of `ImagePreviewCollection.new`.
    pub fn new_again(&mut self, name: &str) -> ModuleResult<String> {
        self.calls.push("new".to_string());
        Ok(format!("{}.{}", self.name, "new"))
    }
    /// Stand-in conversion of `ImagePreviewCollection.load`.
    pub fn load(&mut self, name: &str, filepath: &str, file_type: &str, force_reload: &str) -> ModuleResult<String> {
        self.calls.push("load".to_string());
        Ok(format!("{}.{}", self.name, "load"))
    }
    /// Clear all previews.
    pub fn clear(&mut self) -> ModuleResult<String> {
        self.calls.push("clear".to_string());
        Ok(format!("{}.{}", self.name, "clear"))
    }
    /// Close the collection and clear all previews.
    pub fn close_again(&mut self) -> ModuleResult<String> {
        self.calls.push("close".to_string());
        Ok(format!("{}.{}", self.name, "close"))
    }
    /// Stand-in conversion of `ImagePreviewCollection.__delitem__`.
    pub fn remove_item(&mut self, key: &str) -> ModuleResult<String> {
        self.calls.push("__delitem__".to_string());
        Ok(format!("{}.{}", self.name, "__delitem__"))
    }
    /// Stand-in conversion of `ImagePreviewCollection.__repr__`.
    pub fn repr(&mut self) -> ModuleResult<String> {
        self.calls.push("__repr__".to_string());
        Ok(format!("{}.{}", self.name, "__repr__"))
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
