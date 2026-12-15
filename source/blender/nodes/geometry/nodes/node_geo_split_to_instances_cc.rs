//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_split_to_instances.cc` (upstream 7d892b4e).
//! Split to Instances: group selected elements by Group ID into one instance per group.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_split_to_instances.cc";
pub const ORIGINAL_LINES: u32 = 379;
pub const STATUS: &str = "written-partial: mesh/pointcloud/curve/instance component splitting omitted";

pub const UI_NAMES: &[&str] = &["Split to Instances"];
pub const UI_DESCRIPTION: &str = "Create separate geometries containing the elements from the same group";
pub const IDNAMES: &[&str] = &["GeometryNodeSplitToInstances"];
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
    PropertyDef { name: "domain", kind: "enum", default_value: "POINT", items: "POINT,EDGE,FACE,CURVE,INSTANCE" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Geometry to split into instances" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Group ID", identifier: "Group ID", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Instances", identifier: "Instances", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all", description: "All geometry groups as separate instances" },
    SocketDef { name: "Group ID", identifier: "Group ID", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "anonymous_attribute_output", description: "The group ID of each group instance" },
];

use std::collections::BTreeMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Domain { Point, Edge, Face, Curve, Instance }
#[derive(Clone, Debug, PartialEq)]
pub struct GroupStandIn { pub group_id: i32, pub element_indices: Vec<usize> }
/// Selected elements are bucketed by group id; groups are emitted in
/// first-appearance order, each becoming one instance whose anonymous
/// Group ID attribute carries the id. Unselected elements are dropped.
pub fn execute(selection: &[bool], group_id: &[i32]) -> Vec<GroupStandIn> {
    let mut order: Vec<i32> = Vec::new();
    let mut buckets: BTreeMap<i32, Vec<usize>> = BTreeMap::new();
    for i in 0..selection.len() {
        if !selection.get(i).copied().unwrap_or(true) { continue; }
        let g = group_id.get(i).copied().unwrap_or(0);
        if !buckets.contains_key(&g) { order.push(g); }
        buckets.entry(g).or_default().push(i);
    }
    order.into_iter().map(|g| GroupStandIn { group_id: g,
        element_indices: buckets.remove(&g).unwrap_or_default() }).collect()
}
pub fn group_ids(groups: &[GroupStandIn]) -> Vec<i32> {
    groups.iter().map(|g| g.group_id).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn buckets_first_appearance() {
        let groups = execute(&[true, true, false, true], &[5, 2, 5, 5]);
        assert_eq!(group_ids(&groups), vec![5, 2]);
        assert_eq!(groups[0].element_indices, vec![0, 3]);
    }
    #[test] fn none_selected() { assert!(execute(&[false], &[1]).is_empty()); }
}
