//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_realize_instances.cc` (upstream 7d892b4e).
//! Realize Instances: flatten selected instances to real geometry (depth-limited).
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_realize_instances.cc";
pub const ORIGINAL_LINES: u32 = 140;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Realize Instances"];
pub const UI_DESCRIPTION: &str = "Convert instances into real geometry data";
pub const IDNAMES: &[&str] = &["GeometryNodeRealizeInstances", "GeometryNodeRealizeInstances"];
pub const ENUM_NAME_LEGACY: &[&str] = &["REALIZE_INSTANCES"];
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
    PropertyDef { name: "realize_to_point_domain", kind: "bool", default_value: "false", items: "" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Geometry whose instances are (partially) realized" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "Which top-level instances to realize" },
    SocketDef { name: "Realize All", identifier: "Realize All", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "evaluated_geometry_field", description: "Realize all levels of nested instances for a top-level instances. Overrides the value of the Depth input" },
    SocketDef { name: "Depth", identifier: "Depth", socket_type: "Int", structure_type: "Field", default_value: "0", min: "0", max: "", flags: "evaluated_geometry_field", description: "Number of levels of nested instances to realize for each top-level instance" },
    SocketDef { name: "Preserve Normals", identifier: "Preserve Normals", socket_type: "Bool", structure_type: "Single", default_value: "false", min: "", max: "", flags: "", description: "Preserve the apparent face orientation of mirrored mesh instances" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "align_with_previous,propagate_all_geometry", description: "" },
];

#[derive(Clone, Debug, PartialEq)]
pub struct Instance { pub name: String, pub point_count: usize, pub children: Vec<Instance> }
#[derive(Clone, Debug, PartialEq)]
pub struct Realized { pub name: String, pub point_count: usize, pub depth: usize }
/// Selection applies to top-level instances. Depth: 0 realizes nothing
/// below the top level selection... upstream semantics: negative depth
/// realizes all levels; depth N realizes N levels of nesting. Realize
/// All overrides selection. Unselected instances stay instances (not in
/// the output list); realized leaves report their point counts (point
/// domain realization keeps one point per instance element stand-in).
pub fn execute(instances: &[Instance], selection: &[bool], realize_all: bool,
               depth: i32) -> Vec<Realized> {
    fn walk(inst: &Instance, level: usize, depth: i32, out: &mut Vec<Realized>) {
        if depth >= 0 && level > depth as usize { return; }
        if inst.children.is_empty() || (depth >= 0 && level == depth as usize) {
            out.push(Realized { name: inst.name.clone(),
                                point_count: inst.point_count, depth: level });
            return;
        }
        for c in &inst.children { walk(c, level + 1, depth, out); }
    }
    let mut out = Vec::new();
    for (i, inst) in instances.iter().enumerate() {
        if realize_all || selection.get(i).copied().unwrap_or(true) {
            walk(inst, 0, depth, &mut out);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
fn tree() -> Vec<Instance> { vec![Instance { name: "A".into(), point_count: 10,
        children: vec![Instance { name: "A1".into(), point_count: 3, children: vec![] },
                       Instance { name: "A2".into(), point_count: 4, children: vec![] }] },
        Instance { name: "B".into(), point_count: 5, children: vec![] }] }
    #[test] fn all_levels() { let r=execute(&tree(),&[],false,-1);
        assert_eq!(r.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), vec!["A1","A2","B"]); }
    #[test] fn depth_and_selection() { let r=execute(&tree(),&[true,false],false,0);
        assert_eq!(r.len(),1); assert_eq!(r[0].name,"A");
        let r=execute(&tree(),&[false,false],true,-1); assert_eq!(r.len(),3); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 5);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
