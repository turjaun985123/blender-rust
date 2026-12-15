//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_set_grease_pencil_depth_mode.cc` (upstream 7d892b4e).
//! Set Grease Pencil Depth: 2D layer order vs 3D location depth order flag.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_set_grease_pencil_depth_mode.cc";
pub const ORIGINAL_LINES: u32 = 76;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Set Grease Pencil Depth"];
pub const UI_DESCRIPTION: &str = "Set the Grease Pencil depth order to use";
pub const IDNAMES: &[&str] = &["GeometryNodeSetGreasePencilDepth"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];
pub const DEFAULT_WIDTH: u32 = 180;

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
    SocketDef { name: "Grease Pencil", identifier: "Grease Pencil", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Grease Pencil to set the depth order of" },
    SocketDef { name: "Depth Order", identifier: "Depth Order", socket_type: "Menu", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label,items=rna_enum_stroke_depth_order_items", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Grease Pencil", identifier: "Grease Pencil", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepthOrder { Layer2d, Location3d }
impl DepthOrder {
    pub fn from_menu(v: i32) -> Self { if v == 1 { Self::Location3d } else { Self::Layer2d } }
    pub fn stroke_order_3d_flag(self) -> bool { self == Self::Location3d }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GreasePencilStandIn { pub stroke_order_3d: bool, pub layer_count: usize }
/// Sets/clears GREASE_PENCIL_STROKE_ORDER_3D on the data-block; a missing
/// grease-pencil component passes through unchanged.
pub fn execute(geometry: Option<GreasePencilStandIn>, order: DepthOrder)
    -> Option<GreasePencilStandIn> {
    geometry.map(|mut gp| { gp.stroke_order_3d = order.stroke_order_3d_flag(); gp })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn flag() {
        let gp = GreasePencilStandIn::default();
        assert!(execute(Some(gp.clone()), DepthOrder::Location3d).unwrap().stroke_order_3d);
        assert!(!execute(Some(gp), DepthOrder::Layer2d).unwrap().stroke_order_3d);
        assert!(execute(None, DepthOrder::Location3d).is_none());
    }
}
