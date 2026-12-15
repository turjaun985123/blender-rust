//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_separate_components.cc` (upstream 7d892b4e).
//! Separate Components: split geometry by component type.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_separate_components.cc";
pub const ORIGINAL_LINES: u32 = 95;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Separate Components"];
pub const UI_DESCRIPTION: &str = "Split a geometry into a separate output for each type of data in the geometry";
pub const IDNAMES: &[&str] = &["GeometryNodeSeparateComponents", "GeometryNodeSeparateComponents"];
pub const ENUM_NAME_LEGACY: &[&str] = &["SEPARATE_COMPONENTS"];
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
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Geometry to split into separate components" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry", description: "" },
    SocketDef { name: "Curve", identifier: "Curve", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry", description: "" },
    SocketDef { name: "Grease Pencil", identifier: "Grease Pencil", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry", description: "" },
    SocketDef { name: "Point Cloud", identifier: "Point Cloud", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry", description: "" },
    SocketDef { name: "Volume", identifier: "Volume", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry", description: "" },
    SocketDef { name: "Instances", identifier: "Instances", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComponentType { Mesh, Curve, GreasePencil, PointCloud, Volume, Instances }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometrySet { pub components: Vec<ComponentType> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Separated { pub mesh: bool, pub curve: bool, pub grease_pencil: bool,
                       pub point_cloud: bool, pub volume: bool, pub instances: bool }
/// Each output contains only its component type (presence flags stand in
/// for the component payloads); absent types give empty geometry.
pub fn execute(geo: &GeometrySet) -> Separated {
    let has = |t: ComponentType| geo.components.contains(&t);
    Separated { mesh: has(ComponentType::Mesh), curve: has(ComponentType::Curve),
        grease_pencil: has(ComponentType::GreasePencil),
        point_cloud: has(ComponentType::PointCloud),
        volume: has(ComponentType::Volume), instances: has(ComponentType::Instances) }
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn split() { let g=GeometrySet{components:vec![ComponentType::Mesh,
        ComponentType::Instances]};
        let s=execute(&g); assert!(s.mesh && s.instances);
        assert!(!s.curve && !s.volume && !s.point_cloud && !s.grease_pencil); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 1);
        assert_eq!(OUTPUTS.len(), 6);
        assert!(!UI_NAMES.is_empty());
    }
}
