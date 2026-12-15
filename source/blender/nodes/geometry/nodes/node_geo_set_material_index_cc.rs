//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_set_material_index.cc` (upstream 7d892b4e).
//! Set Material Index: integer index field (min 0) on mesh faces and grease-pencil strokes.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_set_material_index.cc";
pub const ORIGINAL_LINES: u32 = 100;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Set Material Index"];
pub const UI_DESCRIPTION: &str = "Set the material index for each selected geometry element";
pub const IDNAMES: &[&str] = &["GeometryNodeSetMaterialIndex"];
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
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Geometry to update the material indices on" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Material Index", identifier: "Material Index", socket_type: "Int", structure_type: "Field", default_value: "", min: "0", max: "", flags: "evaluated_geometry_field", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ComponentStandIn {
    pub kind: &'static str,
    pub material_indices: Vec<i32>,
    pub slot_count: usize,
}
/// Indices are clamped to >= 0; slots are extended with empty entries so
/// the largest assigned index is addressable (upstream ensures slots).
pub fn execute(mut components: Vec<ComponentStandIn>, selection: &[bool],
               index_field: &[i32]) -> Vec<ComponentStandIn> {
    for comp in components.iter_mut() {
        let mut needed = comp.slot_count;
        for (i, idx) in comp.material_indices.iter_mut().enumerate() {
            if selection.get(i).copied().unwrap_or(true) {
                if let Some(&v) = index_field.get(i) {
                    *idx = v.max(0);
                    needed = needed.max((*idx as usize) + 1);
                }
            }
        }
        comp.slot_count = needed;
    }
    components
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn clamps_and_extends() {
        let c = ComponentStandIn { kind: "mesh", material_indices: vec![0, 0], slot_count: 1 };
        let out = execute(vec![c], &[true, true], &[-3, 4]);
        assert_eq!(out[0].material_indices, vec![0, 4]);
        assert_eq!(out[0].slot_count, 5);
    }
}
