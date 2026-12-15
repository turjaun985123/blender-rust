//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_set_material.cc` (upstream 7d892b4e).
//! Set Material: assign material to selected faces/curves, extending material slots.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_set_material.cc";
pub const ORIGINAL_LINES: u32 = 207;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Set Material"];
pub const UI_DESCRIPTION: &str = "Assign a material to geometry elements";
pub const IDNAMES: &[&str] = &["GeometryNodeSetMaterial"];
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
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Material", identifier: "Material", socket_type: "Material", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "Geometry to assign a material to" },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ComponentStandIn {
    pub kind: &'static str, // mesh / curves / grease_pencil / instances / volume / pointcloud
    pub material_slots: Vec<Option<String>>,
    pub material_indices: Vec<i32>, // per face/curve; empty if unsupported
}
pub struct ExecResult { pub components: Vec<ComponentStandIn>, pub warnings: Vec<&'static str> }

/// The material is appended to the slot list if absent; selected elements
/// get its index. Components without material support warn (info) and are
/// left alone; a null material clears selected indices to -1 upstream
/// via an empty slot.
pub fn execute(mut components: Vec<ComponentStandIn>, selection: &[bool],
               material: Option<&str>) -> ExecResult {
    let mut warnings = Vec::new();
    for comp in components.iter_mut() {
        if comp.material_indices.is_empty() {
            if matches!(comp.kind, "volume" | "pointcloud") {
                warnings.push("Material cannot be assigned to this component type");
            }
            continue;
        }
        let slot = match material {
            Some(name) => match comp.material_slots.iter().position(|s| s.as_deref() == Some(name)) {
                Some(i) => i as i32,
                None => { comp.material_slots.push(Some(name.to_string()));
                          (comp.material_slots.len() - 1) as i32 }
            },
            None => -1,
        };
        for (i, idx) in comp.material_indices.iter_mut().enumerate() {
            if selection.get(i).copied().unwrap_or(true) { *idx = slot; }
        }
    }
    ExecResult { components, warnings }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn appends_slot() {
        let c = ComponentStandIn { kind: "mesh", material_slots: vec![None],
                                   material_indices: vec![0, 0] };
        let r = execute(vec![c], &[true, false], Some("Red"));
        assert_eq!(r.components[0].material_indices, vec![1, 0]);
        assert_eq!(r.components[0].material_slots.len(), 2);
    }
    #[test] fn unsupported_warns() {
        let c = ComponentStandIn { kind: "volume", ..Default::default() };
        assert_eq!(execute(vec![c], &[], Some("Red")).warnings.len(), 1);
    }
}
