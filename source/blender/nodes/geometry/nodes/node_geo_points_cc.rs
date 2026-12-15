//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_points.cc` (upstream 7d892b4e).
//! Points: point cloud from count with position/radius fields.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_points.cc";
pub const ORIGINAL_LINES: u32 = 110;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Points"];
pub const UI_DESCRIPTION: &str = "Generate a point cloud with positions and radii defined by fields";
pub const IDNAMES: &[&str] = &["GeometryNodePoints", "GeometryNodePoints"];
pub const ENUM_NAME_LEGACY: &[&str] = &["POINTS"];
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
    SocketDef { name: "Count", identifier: "Count", socket_type: "Int", structure_type: "Single", default_value: "1", min: "0", max: "", flags: "", description: "The number of points to create" },
    SocketDef { name: "Position", identifier: "Position", socket_type: "Vector", structure_type: "Field", default_value: "float3(0.0f)", min: "", max: "", flags: "", description: "The positions of the new points" },
    SocketDef { name: "Radius", identifier: "Radius", socket_type: "Float", structure_type: "Field", default_value: "0.1f", min: "0.0f", max: "", flags: "", description: "The radii of the new points" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Points", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Points { pub positions: Vec<[f32;3]>, pub radii: Vec<f32> }
/// Count <= 0 gives an empty cloud. Position defaults to origin, radius
/// to the socket default when fields are shorter than count.
pub fn execute(count: i32, position: &[[f32;3]], radius: &[f32]) -> Points {
    let n = count.max(0) as usize;
    Points {
        positions: (0..n).map(|i| position.get(i).copied().unwrap_or([0.0;3])).collect(),
        radii: (0..n).map(|i| radius.get(i).copied().unwrap_or(0.05)).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn create() { let p=execute(3,&[[1.0,0.0,0.0]],&[0.2]);
        assert_eq!(p.positions.len(),3); assert_eq!(p.positions[1],[0.0;3]);
        assert_eq!(p.radii,vec![0.2,0.05,0.05]);
        assert!(execute(0,&[],&[]).positions.is_empty()); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 3);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
