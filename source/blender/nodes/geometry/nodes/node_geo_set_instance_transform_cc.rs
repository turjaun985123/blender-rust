//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_set_instance_transform.cc` (upstream 7d892b4e).
//! Set Instance Transform: per-instance matrix field where selected.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_set_instance_transform.cc";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Set Instance Transform"];
pub const UI_DESCRIPTION: &str = "Set the transformation matrix of every instance";
pub const IDNAMES: &[&str] = &["GeometryNodeSetInstanceTransform", "GeometryNodeSetInstanceTransform"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];
pub const DEFAULT_WIDTH: u32 = 160;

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
    SocketDef { name: "Instances", identifier: "Instances", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Instances to transform individually" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Transform", identifier: "Transform", socket_type: "Matrix", structure_type: "Field", default_value: "", min: "", max: "", flags: "evaluated_geometry_field", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Instances", identifier: "Instances", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
];

pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY: Mat4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
#[derive(Clone, Debug, PartialEq)]
pub struct InstanceStandIn { pub transform: Mat4, pub reference: usize }
/// Selected top-level instances take the field matrix verbatim (no
/// composition with the previous transform).
pub fn execute(mut instances: Vec<InstanceStandIn>, selection: &[bool],
               transform: &[Mat4]) -> Vec<InstanceStandIn> {
    for (i, inst) in instances.iter_mut().enumerate() {
        if selection.get(i).copied().unwrap_or(true) {
            if let Some(&m) = transform.get(i) { inst.transform = m; }
        }
    }
    instances
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn masked() {
        let mut t = IDENTITY; t[3][0] = 5.0;
        let inst = vec![InstanceStandIn { transform: IDENTITY, reference: 0 },
                        InstanceStandIn { transform: IDENTITY, reference: 1 }];
        let out = execute(inst, &[true, false], &[t, t]);
        assert_eq!(out[0].transform[3][0], 5.0);
        assert_eq!(out[1].transform, IDENTITY);
    }
}
