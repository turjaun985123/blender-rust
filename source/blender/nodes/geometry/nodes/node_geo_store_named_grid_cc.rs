//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_store_named_grid.cc` (upstream 7d892b4e).
//! Store Named Grid: add/replace a named grid in volume geometry.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_store_named_grid.cc";
pub const ORIGINAL_LINES: u32 = 154;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Store Named Grid"];
pub const UI_DESCRIPTION: &str = "Store grid data in a volume geometry with the specified name";
pub const IDNAMES: &[&str] = &["GeometryNodeStoreNamedGrid"];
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
    PropertyDef { name: "data_type", kind: "enum", default_value: "FLOAT", items: "FLOAT,VECTOR,INT,BOOLEAN" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Volume", identifier: "Volume", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Volume geometry to add a grid to" },
    SocketDef { name: "Name", identifier: "Name", socket_type: "String", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label,is_volume_grid_name", description: "" },
    SocketDef { name: "Grid", identifier: "Grid", socket_type: "Dynamic", structure_type: "Grid", default_value: "", min: "", max: "", flags: "hide_value", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Volume", identifier: "Volume", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "align_with_previous", description: "" },
];

use std::collections::BTreeMap;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VolumeStandIn {
    /// grid name -> grid type tag (Float/Vector/Int/Bool)
    pub grids: BTreeMap<String, &'static str>,
}
/// Empty name or empty grid: geometry passes through unchanged. Storing
/// under an existing name replaces that grid (type may change).
pub fn execute(mut volume: VolumeStandIn, name: &str,
               grid: Option<&'static str>) -> VolumeStandIn {
    if name.is_empty() { return volume; }
    if let Some(grid_type) = grid { volume.grids.insert(name.to_string(), grid_type); }
    volume
}
/// Link search adopts the grid socket type (custom1 = VolumeGridType).
pub fn grid_type_for_socket(socket_type: &str) -> Option<&'static str> {
    match socket_type { "Float" => Some("Float"), "Vector" => Some("Vector"),
                        "Int" => Some("Int"), "Bool" => Some("Bool"), _ => None }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn store_replace_passthrough() {
        let v = execute(VolumeStandIn::default(), "density", Some("Float"));
        assert_eq!(v.grids["density"], "Float");
        let v = execute(v, "density", Some("Vector"));
        assert_eq!(v.grids["density"], "Vector");
        assert_eq!(execute(v.clone(), "", Some("Float")), v);
        assert_eq!(execute(v.clone(), "x", None), v);
    }
}
