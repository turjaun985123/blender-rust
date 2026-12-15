//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Extension containers for export.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/com/gltf2_io_extensions.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 30;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::BTreeMap;

/// Minimal JSON-like value for extension payloads.
#[derive(Debug, Clone, PartialEq)]
pub enum ExtensionValue {
    Null, Bool(bool), Number(f64), String(String),
    List(Vec<ExtensionValue>),
    Dict(BTreeMap<String, ExtensionValue>),
}

/// Container for an extension; `required` decides whether it lands in
/// extensionsRequired as well as extensionsUsed. The class-level
/// `extension = True` marker in the original (used instead of
/// isinstance after script reloads) is `IS_EXTENSION`.
#[derive(Debug, Clone, PartialEq)]
pub struct Extension {
    pub name: String,
    pub extension: BTreeMap<String, ExtensionValue>,
    pub required: bool,
}
impl Extension {
    pub const IS_EXTENSION: bool = true;
    pub fn new(name: &str, extension: BTreeMap<String, ExtensionValue>) -> Self {
        Self { name: name.to_string(), extension, required: true }
    }
    pub fn with_required(name: &str,
                         extension: BTreeMap<String, ExtensionValue>,
                         required: bool) -> Self {
        Self { name: name.to_string(), extension, required }
    }
}

/// Extension entity to append to a list inside a root extension,
/// e.g. path ["lights"] for KHR_lights_punctual; converted to an index
/// reference after insertion.
#[derive(Debug, Clone, PartialEq)]
pub struct ChildOfRootExtension {
    pub path: Vec<String>,
    pub name: String,
    pub extension: BTreeMap<String, ExtensionValue>,
    pub required: bool,
}
impl ChildOfRootExtension {
    pub fn new(path: Vec<String>, name: &str,
               extension: BTreeMap<String, ExtensionValue>) -> Self {
        Self { path, name: name.to_string(), extension, required: true }
    }
    pub fn as_extension(&self) -> Extension {
        Extension { name: self.name.clone(), extension: self.extension.clone(),
                    required: self.required }
    }
    /// Insert into the root extension dict at `path`, returning the
    /// index reference. Creates intermediate dicts/lists as needed.
    pub fn insert_into(&self, root: &mut BTreeMap<String, ExtensionValue>)
        -> Option<usize> {
        fn descend<'a>(map: &'a mut BTreeMap<String, ExtensionValue>,
                       path: &[String]) -> Option<&'a mut Vec<ExtensionValue>> {
            if path.len() == 1 {
                let entry = map.entry(path[0].clone())
                    .or_insert_with(|| ExtensionValue::List(vec![]));
                if let ExtensionValue::List(list) = entry { return Some(list); }
                return None;
            }
            let entry = map.entry(path[0].clone())
                .or_insert_with(|| ExtensionValue::Dict(BTreeMap::new()));
            if let ExtensionValue::Dict(inner) = entry {
                return descend(inner, &path[1..]);
            }
            None
        }
        if self.path.is_empty() { return None; }
        let list = descend(root, &self.path)?;
        list.push(ExtensionValue::Dict(self.extension.clone()));
        Some(list.len() - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_required() {
        let ext = Extension::new("KHR_lights_punctual", BTreeMap::new());
        assert!(ext.required);
        assert!(Extension::IS_EXTENSION);
    }
    #[test]
    fn child_insertion() {
        let child = ChildOfRootExtension::new(
            vec!["lights".into()], "KHR_lights_punctual", BTreeMap::new());
        let mut root = BTreeMap::new();
        assert_eq!(child.insert_into(&mut root), Some(0));
        assert_eq!(child.insert_into(&mut root), Some(1));
    }
}
