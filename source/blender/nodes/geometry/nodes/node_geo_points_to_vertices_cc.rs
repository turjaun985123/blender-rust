//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_points_to_vertices.cc` (upstream 7d892b4e).
//! Points to Vertices: mesh vertex per selected point.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_points_to_vertices.cc";
pub const ORIGINAL_LINES: u32 = 125;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Points to Vertices"];
pub const UI_DESCRIPTION: &str = "Generate a mesh vertex for each point cloud point";
pub const IDNAMES: &[&str] = &["GeometryNodePointsToVertices", "GeometryNodePointsToVertices"];
pub const ENUM_NAME_LEGACY: &[&str] = &["POINTS_TO_VERTICES"];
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
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Points", identifier: "Points", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Points that are converted to vertices in a mesh" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry", description: "" },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh { pub positions: Vec<[f32;3]>, pub source_indices: Vec<usize> }
/// Selected points become loose mesh vertices (no edges/faces); other
/// components pass through upstream, represented here by source indices.
pub fn execute(positions: &[[f32;3]], selection: &[bool]) -> Mesh {
    let mut m = Mesh::default();
    for (i, p) in positions.iter().enumerate() {
        if selection.get(i).copied().unwrap_or(true) {
            m.positions.push(*p); m.source_indices.push(i);
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn selected_only() { let m=execute(&[[0.0;3],[1.0,0.0,0.0],[2.0,0.0,0.0]],
        &[true,false,true]);
        assert_eq!(m.positions.len(),2); assert_eq!(m.source_indices,vec![0,2]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 2);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
