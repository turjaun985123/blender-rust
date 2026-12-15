//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_separate_geometry.cc` (upstream 7d892b4e).
//! Separate Geometry: split by selection into selected/inverted outputs.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_separate_geometry.cc";
pub const ORIGINAL_LINES: u32 = 133;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Separate Geometry"];
pub const UI_DESCRIPTION: &str = "Split a geometry into two geometry outputs based on a selection";
pub const IDNAMES: &[&str] = &["GeometryNodeSeparateGeometry", "GeometryNodeSeparateGeometry"];
pub const ENUM_NAME_LEGACY: &[&str] = &["SEPARATE_GEOMETRY"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];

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
    PropertyDef { name: "domain", kind: "enum", default_value: "POINT", items: "POINT,EDGE,FACE,CORNER,CURVE,INSTANCE" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Geometry to split into two parts" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "The parts of the geometry that go into the first output" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all", description: "The parts of the geometry in the selection" },
    SocketDef { name: "Inverted", identifier: "Inverted", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all", description: "The parts of the geometry not in the selection" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Domain { Point, Edge, Face, Corner, Curve, Instance }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Split { pub selected: Vec<usize>, pub inverted: Vec<usize> }
/// Element indices of the domain partitioned by the selection field;
/// missing selection values default to selected (socket default true).
/// (Geometry rebuilding/attribute propagation upstream is represented by
/// the index partition.)
pub fn execute(domain_size: usize, selection: &[bool]) -> Split {
    let mut split = Split::default();
    for i in 0..domain_size {
        if selection.get(i).copied().unwrap_or(true) { split.selected.push(i); }
        else { split.inverted.push(i); }
    }
    split
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn partition() { let s=execute(5,&[true,false,true]);
        assert_eq!(s.selected,vec![0,2,3,4]); assert_eq!(s.inverted,vec![1]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 2);
        assert_eq!(OUTPUTS.len(), 2);
        assert!(!UI_NAMES.is_empty());
    }
}
