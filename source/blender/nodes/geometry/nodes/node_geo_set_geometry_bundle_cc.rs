//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_set_geometry_bundle.cc` (upstream 7d892b4e).
//! Set Geometry Bundle: replace the bundle attached to a geometry set.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_set_geometry_bundle.cc";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Set Geometry Bundle"];
pub const UI_DESCRIPTION: &str = "Set the bundle of a geometry";
pub const IDNAMES: &[&str] = &["GeometryNodeSetGeometryBundle"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];
pub const DEFAULT_WIDTH: u32 = 160;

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

];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Geometry to override the bundle of" },
    SocketDef { name: "Bundle", identifier: "Bundle", socket_type: "Bundle", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all,align_with_previous", description: "" },
];

use std::collections::BTreeMap;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometryStandIn {
    pub components: Vec<&'static str>,
    pub bundle: BTreeMap<String, String>,
}
/// Output geometry is the input with its bundle overridden wholesale;
/// components and attributes propagate unchanged.
pub fn execute(mut geometry: GeometryStandIn, bundle: BTreeMap<String, String>) -> GeometryStandIn {
    geometry.bundle = bundle;
    geometry
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn overrides_bundle_only() {
        let g = GeometryStandIn { components: vec!["mesh"], bundle: BTreeMap::new() };
        let mut b = BTreeMap::new(); b.insert("k".to_string(), "v".to_string());
        let out = execute(g, b);
        assert_eq!(out.components, vec!["mesh"]);
        assert_eq!(out.bundle["k"], "v");
    }
}
