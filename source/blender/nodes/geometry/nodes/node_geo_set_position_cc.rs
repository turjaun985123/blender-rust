//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_set_position.cc` (upstream 7d892b4e).
//! Set Position: position+offset fields across mesh, curves, points, instances, grease pencil.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_set_position.cc";
pub const ORIGINAL_LINES: u32 = 208;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Set Position"];
pub const UI_DESCRIPTION: &str = "Set the location of each point";
pub const IDNAMES: &[&str] = &["GeometryNodeSetPosition"];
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
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Points to modify the positions of" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Position", identifier: "Position", socket_type: "Vector", structure_type: "Field", default_value: "", min: "", max: "", flags: "evaluated_geometry_field", description: "" },
    SocketDef { name: "Offset", identifier: "Offset", socket_type: "Vector", structure_type: "Field", default_value: "", min: "", max: "", flags: "evaluated_geometry_field,subtype=PROP_TRANSLATION", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
];

#[derive(Clone, Debug, PartialEq)]
pub struct ComponentStandIn {
    pub kind: &'static str, // mesh/curves/pointcloud/grease_pencil/instances
    pub positions: Vec<[f32; 3]>,
    /// Instance transforms: only translation is touched for instances.
    pub instance_translations: Vec<[f32; 3]>,
}
/// Position defaults to the current position attribute; final =
/// position + offset where selected. For instances the translation part
/// of each selected instance transform is set the same way.
pub fn execute(mut components: Vec<ComponentStandIn>, selection: &[bool],
               position: Option<&[[f32; 3]]>, offset: &[[f32; 3]]) -> Vec<ComponentStandIn> {
    for comp in components.iter_mut() {
        let targets = if comp.kind == "instances" { &mut comp.instance_translations }
                      else { &mut comp.positions };
        for (i, slot) in targets.iter_mut().enumerate() {
            if !selection.get(i).copied().unwrap_or(true) { continue; }
            let base = position.and_then(|v| v.get(i).copied()).unwrap_or(*slot);
            let off = offset.get(i).copied().unwrap_or([0.0; 3]);
            *slot = [base[0] + off[0], base[1] + off[1], base[2] + off[2]];
        }
    }
    components
}
/// Upstream detects a plain position-attribute field to skip re-evaluation.
pub fn is_position_field(attribute_name: Option<&str>) -> bool { attribute_name == Some("position") }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn offset_only() {
        let c = ComponentStandIn { kind: "mesh", positions: vec![[1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
                                   instance_translations: vec![] };
        let out = execute(vec![c], &[true, false], None, &[[0.0, 1.0, 0.0], [9.0; 3]]);
        assert_eq!(out[0].positions, vec![[1.0, 1.0, 0.0], [2.0, 0.0, 0.0]]);
    }
    #[test] fn instances_translation() {
        let c = ComponentStandIn { kind: "instances", positions: vec![],
                                   instance_translations: vec![[0.0; 3]] };
        let out = execute(vec![c], &[true], Some(&[[3.0, 0.0, 0.0]]), &[]);
        assert_eq!(out[0].instance_translations, vec![[3.0, 0.0, 0.0]]);
    }
}
