//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_set_points_type.cc` (upstream 7d892b4e).
//! Set Point Cloud Type: convert point cloud between Points and Gaussian Splats.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_set_points_type.cc";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Set Point Cloud Type"];
pub const UI_DESCRIPTION: &str = "Change the type of point cloud";
pub const IDNAMES: &[&str] = &["GeometryNodePointsSetType"];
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
    SocketDef { name: "Points", identifier: "Points", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Point cloud to change the type of" },
    SocketDef { name: "Type", identifier: "Type", socket_type: "Menu", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label,items=rna_enum_pointcloud_type_items", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Points", identifier: "Points", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointCloudType { Points, GSplat }
impl PointCloudType {
    pub fn from_menu(v: i32) -> Self { if v == 1 { Self::GSplat } else { Self::Points } }
}
#[derive(Clone, Debug, PartialEq)]
pub struct PointCloudStandIn {
    pub cloud_type: PointCloudType,
    pub positions: Vec<[f32; 3]>,
    /// Splat attributes (scale/rotation/opacity) exist only for GSplat.
    pub has_splat_attributes: bool,
}
/// Converting to GSplat creates default splat attributes; converting back
/// to Points drops them. Positions and other attributes are preserved.
pub fn execute(mut cloud: PointCloudStandIn, dst: PointCloudType) -> PointCloudStandIn {
    cloud.cloud_type = dst;
    cloud.has_splat_attributes = dst == PointCloudType::GSplat;
    cloud
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn convert_roundtrip() {
        let c = PointCloudStandIn { cloud_type: PointCloudType::Points,
            positions: vec![[0.0; 3]], has_splat_attributes: false };
        let g = execute(c, PointCloudType::GSplat);
        assert!(g.has_splat_attributes && g.positions.len() == 1);
        assert!(!execute(g, PointCloudType::Points).has_splat_attributes);
    }
}
