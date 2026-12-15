//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_translate_instances.cc` (upstream 7d892b4e).
//! Translate Instances: per-instance translation in local or global space.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_translate_instances.cc";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Translate Instances"];
pub const UI_DESCRIPTION: &str = "Move top-level geometry instances in local or global space";
pub const IDNAMES: &[&str] = &["GeometryNodeTranslateInstances"];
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
    SocketDef { name: "Instances", identifier: "Instances", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Instances to translate individually" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Translation", identifier: "Translation", socket_type: "Vector", structure_type: "Field", default_value: "", min: "", max: "", flags: "evaluated_geometry_field,subtype=PROP_TRANSLATION", description: "" },
    SocketDef { name: "Local Space", identifier: "Local Space", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "evaluated_geometry_field", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Instances", identifier: "Instances", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
];

pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY: Mat4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
/// Local space: translation is rotated/scaled by the instance basis
/// (transform * translation). Global: added directly to the translation.
pub fn translate_instance(transform: &mut Mat4, translation: [f32; 3], local_space: bool) {
    let delta = if local_space {
        [transform[0][0]*translation[0] + transform[1][0]*translation[1] + transform[2][0]*translation[2],
         transform[0][1]*translation[0] + transform[1][1]*translation[1] + transform[2][1]*translation[2],
         transform[0][2]*translation[0] + transform[1][2]*translation[1] + transform[2][2]*translation[2]]
    } else { translation };
    transform[3][0] += delta[0];
    transform[3][1] += delta[1];
    transform[3][2] += delta[2];
}
pub fn execute(mut instances: Vec<Mat4>, selection: &[bool],
               translation: &[[f32; 3]], local_space: &[bool]) -> Vec<Mat4> {
    for (i, m) in instances.iter_mut().enumerate() {
        if selection.get(i).copied().unwrap_or(true) {
            let t = translation.get(i).copied().unwrap_or([0.0; 3]);
            let local = local_space.get(i).copied().unwrap_or(true);
            translate_instance(m, t, local);
        }
    }
    instances
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn local_vs_global() {
        let mut scaled = IDENTITY; scaled[0][0] = 2.0;
        let out = execute(vec![scaled, scaled], &[true, true],
                          &[[1.0, 0.0, 0.0], [1.0, 0.0, 0.0]], &[true, false]);
        assert_eq!(out[0][3][0], 2.0);
        assert_eq!(out[1][3][0], 1.0);
    }
}
