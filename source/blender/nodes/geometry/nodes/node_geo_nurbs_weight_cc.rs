//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_nurbs_weight.cc` (upstream 7d892b4e).
//! NURBS Weight: control-point weight attribute field.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_nurbs_weight.cc";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["NURBS Weight"];
pub const UI_DESCRIPTION: &str = "Retrieve the influence of each NURBS control point on the curve";
pub const IDNAMES: &[&str] = &["GeometryNodeNURBSWeight", "GeometryNodeNURBSWeight"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_INPUT"];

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
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Weight", identifier: "Weight", socket_type: "Float", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "" },
];

/// Field output reads the "nurbs_weight" point-domain attribute; missing
/// values fall back to 1.0. Negative weights are clamped to 0.
pub const ATTRIBUTE: &str = "nurbs_weight";
pub const DEFAULT_WEIGHT: f32 = 1.0;
pub fn execute(weights: &[Option<f32>]) -> Vec<f32> {
    weights.iter().map(|w| w.unwrap_or(DEFAULT_WEIGHT).max(0.0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn weights() { assert_eq!(execute(&[Some(0.5),None,Some(-1.0)]), vec![0.5,1.0,0.0]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 0);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
