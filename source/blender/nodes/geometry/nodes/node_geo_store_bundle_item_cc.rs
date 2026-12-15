//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_store_bundle_item.cc` (upstream 7d892b4e).
//! Store Bundle Item: store a typed item into a bundle at a slash path.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_store_bundle_item.cc";
pub const ORIGINAL_LINES: u32 = 206;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Store Bundle Item"];
pub const UI_DESCRIPTION: &str = "Store a bundle item by path and data type.";
pub const IDNAMES: &[&str] = &["NodeStoreBundleItem"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_CONVERTER"];
pub const DEFAULT_WIDTH: u32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: &'static str,
    pub structure_type: &'static str,
    pub default_value: &'static str,
    pub min: &'static str,
    pub max: &'static str,
    pub flags: &'static str,
    pub description: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
}

pub const PROPERTIES: &[PropertyDef] = &[
    PropertyDef { name: "socket_type", kind: "enum", default_value: "FLOAT", items: "bundle-supported socket types" },
    PropertyDef { name: "structure_type", kind: "enum", default_value: "AUTO", items: "AUTO,SINGLE,FIELD,LIST,GRID" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Bundle", identifier: "Bundle", socket_type: "Bundle", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Path", identifier: "Path", socket_type: "String", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label", description: "" },
    SocketDef { name: "Item", identifier: "Item", socket_type: "Dynamic", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Bundle", identifier: "Bundle", socket_type: "Bundle", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all,align_with_previous", description: "" },
];

use std::collections::BTreeMap;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BundleStandIn { pub items: BTreeMap<String, String> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StructureType { Auto, Single, Field, List, Grid, Dynamic }
pub struct ExecResult { pub bundle: BundleStandIn, pub warning: Option<&'static str> }

/// Path must be non-empty without leading/trailing/double slashes;
/// invalid paths warn ("Invalid bundle path") and pass the bundle through.
/// Auto structure resolves to Dynamic in the declaration.
pub fn is_valid_bundle_path(path: &str) -> bool {
    !path.is_empty() && !path.starts_with('/') && !path.ends_with('/')
        && !path.contains("//") && path.split('/').all(|s| !s.trim().is_empty())
}
pub fn execute(mut bundle: BundleStandIn, path: &str, item: &str) -> ExecResult {
    if !is_valid_bundle_path(path) {
        return ExecResult { bundle, warning: Some("Invalid bundle path") };
    }
    bundle.items.insert(path.to_string(), item.to_string());
    ExecResult { bundle, warning: None }
}
pub fn declared_structure(storage: StructureType) -> StructureType {
    if storage == StructureType::Auto { StructureType::Dynamic } else { storage }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn stores_and_validates() {
        let r = execute(BundleStandIn::default(), "a/b", "1.0");
        assert_eq!(r.bundle.items["a/b"], "1.0");
        for bad in ["", "/a", "a/", "a//b"] {
            assert!(execute(BundleStandIn::default(), bad, "x").warning.is_some(), "{bad}");
        }
    }
}
