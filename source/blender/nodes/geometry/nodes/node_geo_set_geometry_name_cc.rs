//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_set_geometry_name.cc` (upstream 7d892b4e).
//! Set Geometry Name: override the debug name of a geometry set.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_set_geometry_name.cc";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Set Geometry Name"];
pub const UI_DESCRIPTION: &str = "Set the name of a geometry for easier debugging";
pub const IDNAMES: &[&str] = &["GeometryNodeSetGeometryName"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];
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

];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Geometry to override the name of" },
    SocketDef { name: "Name", identifier: "Name", socket_type: "String", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all,align_with_previous", description: "" },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometryStandIn { pub name: String, pub components: Vec<&'static str> }
/// Name replaces the previous one verbatim (empty clears it); geometry
/// itself propagates unchanged.
pub fn execute(mut geometry: GeometryStandIn, name: &str) -> GeometryStandIn {
    geometry.name = name.to_string();
    geometry
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn renames() {
        let out = execute(GeometryStandIn::default(), "hero");
        assert_eq!(out.name, "hero");
        assert_eq!(execute(out, "").name, "");
    }
}
