//! Rust conversion of upstream Blender file `scripts/modules/gpu_extras/batch.py`.
//!
//! Module API (1 functions, 0 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/gpu_extras/batch.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 82;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: gpu.types batch/shader objects omitted; attribute layout and index handling implemented over stand-ins";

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
    ("__all__", "('batch_for_shader',)"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("batch_for_shader", "shader, type, content, indices"),
];

/// One vertex attribute stream for a batch (stand-in for gpu.types data).
#[derive(Debug, Clone, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub components: usize,
    pub data: Vec<f32>,
}

impl Attribute {
    pub fn vertex_count(&self) -> usize {
        if self.components == 0 { 0 } else { self.data.len() / self.components }
    }
}

/// A batch ready for drawing: primitive type, attributes, optional indices.
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    pub primitive: String,
    pub attributes: Vec<Attribute>,
    pub indices: Option<Vec<u32>>,
}

impl Batch {
    pub fn vertex_count(&self) -> usize {
        self.attributes.first().map_or(0, Attribute::vertex_count)
    }
    /// Validate that every attribute agrees on the vertex count and that
    /// indices stay in range (checks the original delegates to gpu).
    pub fn validate(&self) -> ModuleResult<()> {
        let count = self.vertex_count();
        for attr in &self.attributes {
            if attr.vertex_count() != count {
                return Err(ModuleError::InvalidArgument(format!(
                    "attribute {} has {} vertices, expected {count}",
                    attr.name,
                    attr.vertex_count()
                )));
            }
        }
        if let Some(indices) = &self.indices {
            if let Some(&bad) = indices.iter().find(|&&i| (i as usize) >= count) {
                return Err(ModuleError::InvalidArgument(format!("index {bad} out of range")));
            }
        }
        Ok(())
    }
}

/// Build a batch from named attribute streams, mirroring
/// `batch_for_shader`'s content dict handling.
pub fn batch_for_shader(
    primitive: &str,
    content: Vec<Attribute>,
    indices: Option<Vec<u32>>,
) -> ModuleResult<Batch> {
    if content.is_empty() {
        return Err(ModuleError::InvalidArgument("no attributes".to_string()));
    }
    let batch = Batch { primitive: primitive.to_string(), attributes: content, indices };
    batch.validate()?;
    Ok(batch)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_validates_attribute_counts() {
        let ok = batch_for_shader(
            "TRIS",
            vec![Attribute { name: "pos".into(), components: 2, data: vec![0.0, 0.0, 1.0, 0.0, 0.0, 1.0] }],
            Some(vec![0, 1, 2]),
        );
        assert!(ok.is_ok());
        let bad = batch_for_shader(
            "TRIS",
            vec![Attribute { name: "pos".into(), components: 2, data: vec![0.0, 0.0] }],
            Some(vec![0, 1, 2]),
        );
        assert!(bad.is_err());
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
