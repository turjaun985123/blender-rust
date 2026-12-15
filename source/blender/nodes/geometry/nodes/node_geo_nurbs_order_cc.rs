//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_nurbs_order.cc` (upstream 7d892b4e).
//! NURBS Order: spline order attribute field.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_nurbs_order.cc";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["NURBS Order"];
pub const UI_DESCRIPTION: &str = "Retrieve how many curve control points influence each evaluated point";
pub const IDNAMES: &[&str] = &["GeometryNodeNURBSOrder", "GeometryNodeNURBSOrder"];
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
    SocketDef { name: "Order", identifier: "Order", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "" },
];

/// Field output reads the "nurbs_order" spline-domain attribute; splines
/// without it (non-NURBS) yield the default order 3 upstream attribute
/// fallback. Values are clamped to the valid NURBS range 2..=6.
pub const ATTRIBUTE: &str = "nurbs_order";
pub const DEFAULT_ORDER: i32 = 3;
pub fn execute(orders: &[Option<i32>]) -> Vec<i32> {
    orders.iter().map(|o| o.unwrap_or(DEFAULT_ORDER).clamp(2, 6)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn orders() { assert_eq!(execute(&[Some(4),None,Some(99)]), vec![4,3,6]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 0);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
