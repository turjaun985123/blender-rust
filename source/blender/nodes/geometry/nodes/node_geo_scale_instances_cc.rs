//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_scale_instances.cc` (upstream 7d892b4e).
//! Scale Instances: per-instance scale about a centre, local/global.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_scale_instances.cc";
pub const ORIGINAL_LINES: u32 = 98;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Scale Instances"];
pub const UI_DESCRIPTION: &str = "Scale geometry instances in local or global space";
pub const IDNAMES: &[&str] = &["GeometryNodeScaleInstances", "GeometryNodeScaleInstances"];
pub const ENUM_NAME_LEGACY: &[&str] = &["SCALE_INSTANCES"];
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
    SocketDef { name: "Instances", identifier: "Instances", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Instances to scale individually" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Scale", identifier: "Scale", socket_type: "Vector", structure_type: "Field", default_value: "{1, 1, 1}", min: "", max: "", flags: "evaluated_geometry_field", description: "" },
    SocketDef { name: "Center", identifier: "Center", socket_type: "Vector", structure_type: "Field", default_value: "", min: "", max: "", flags: "evaluated_geometry_field", description: "" },
    SocketDef { name: "Local Space", identifier: "Local Space", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "evaluated_geometry_field", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Instances", identifier: "Instances", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "align_with_previous,propagate_all_geometry", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Instance { pub translation: [f32;3], pub scale: [f32;3] }
/// Selected instances scale about Center: translation moves relative to
/// the centre and instance scale multiplies. Local Space keeps the
/// translation fixed and only multiplies scale (centre in instance
/// space stand-in).
pub fn execute(instances: &mut [Instance], selection: &[bool], scales: &[[f32;3]],
               centres: &[[f32;3]], local_space: &[bool]) {
    for (i, inst) in instances.iter_mut().enumerate() {
        if !selection.get(i).copied().unwrap_or(true) { continue; }
        let s = scales.get(i).copied().unwrap_or([1.0;3]);
        let c = centres.get(i).copied().unwrap_or([0.0;3]);
        let local = local_space.get(i).copied().unwrap_or(false);
        for k in 0..3 {
            if !local { inst.translation[k] = c[k] + (inst.translation[k]-c[k])*s[k]; }
            inst.scale[k] *= s[k];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn global_scale() { let mut v=vec![Instance{translation:[2.0,0.0,0.0],scale:[1.0;3]}];
        execute(&mut v,&[true],&[[0.5,1.0,1.0]],&[[0.0;3]],&[false]);
        assert_eq!(v[0].translation,[1.0,0.0,0.0]); assert_eq!(v[0].scale,[0.5,1.0,1.0]); }
    #[test] fn local_keeps_translation() { let mut v=vec![Instance{translation:[2.0,0.0,0.0],scale:[1.0;3]}];
        execute(&mut v,&[true],&[[2.0;3]],&[[0.0;3]],&[true]);
        assert_eq!(v[0].translation,[2.0,0.0,0.0]); assert_eq!(v[0].scale,[2.0;3]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 5);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
