//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_rotate_instances.cc` (upstream 7d892b4e).
//! Rotate Instances: per-instance rotation about a pivot, local/global.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_rotate_instances.cc";
pub const ORIGINAL_LINES: u32 = 119;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Rotate Instances"];
pub const UI_DESCRIPTION: &str = "Rotate geometry instances in local or global space";
pub const IDNAMES: &[&str] = &["GeometryNodeRotateInstances", "GeometryNodeRotateInstances"];
pub const ENUM_NAME_LEGACY: &[&str] = &["ROTATE_INSTANCES"];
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
    SocketDef { name: "Instances", identifier: "Instances", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Instances to rotate individually" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Rotation", identifier: "Rotation", socket_type: "Rotation", structure_type: "Field", default_value: "", min: "", max: "", flags: "evaluated_geometry_field", description: "" },
    SocketDef { name: "Pivot Point", identifier: "Pivot Point", socket_type: "Vector", structure_type: "Field", default_value: "", min: "", max: "", flags: "evaluated_geometry_field", description: "" },
    SocketDef { name: "Local Space", identifier: "Local Space", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "evaluated_geometry_field", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Instances", identifier: "Instances", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "align_with_previous,propagate_all_geometry", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Instance { pub translation: [f32;3], pub rotation_euler: [f32;3], pub scale: [f32;3] }
fn rotate_vec(v: [f32;3], e: [f32;3]) -> [f32;3] {
    // XYZ euler order stand-in.
    let (cx,sx,cy,sy,cz,sz)=(e[0].cos(),e[0].sin(),e[1].cos(),e[1].sin(),e[2].cos(),e[2].sin());
    let v=[v[0], cx*v[1]-sx*v[2], sx*v[1]+cx*v[2]];
    let v=[cy*v[0]+sy*v[2], v[1], -sy*v[0]+cy*v[2]];
    [cz*v[0]-sz*v[1], sz*v[0]+cz*v[1], v[2]]
}
/// Selected instances rotate about Pivot Point: translation moves on the
/// orbit around the pivot and orientation gains the rotation. Local Space
/// rotates in the instance's own frame (pivot relative to instance,
/// rotation composed after existing orientation); global composes before.
pub fn execute(instances: &mut [Instance], selection: &[bool],
               rotations: &[[f32;3]], pivots: &[[f32;3]], local_space: &[bool]) {
    for (i, inst) in instances.iter_mut().enumerate() {
        if !selection.get(i).copied().unwrap_or(true) { continue; }
        let rot = rotations.get(i).copied().unwrap_or([0.0;3]);
        let pivot = pivots.get(i).copied().unwrap_or([0.0;3]);
        let local = local_space.get(i).copied().unwrap_or(false);
        if local {
            // Pivot is in instance space; orbit offset rotates in local frame.
            let rel = rotate_vec(pivot, inst.rotation_euler);
            let orbited = rotate_vec(rel, rot);
            for k in 0..3 { inst.translation[k] += orbited[k] - rel[k];
                             inst.rotation_euler[k] += rot[k]; }
        } else {
            let rel = [inst.translation[0]-pivot[0], inst.translation[1]-pivot[1],
                       inst.translation[2]-pivot[2]];
            let orbited = rotate_vec(rel, rot);
            for k in 0..3 { inst.translation[k] = pivot[k] + orbited[k];
                             inst.rotation_euler[k] += rot[k]; }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn orbit_about_origin() {
        let mut inst=vec![Instance{translation:[1.0,0.0,0.0],rotation_euler:[0.0;3],scale:[1.0;3]}];
        execute(&mut inst,&[true],&[[0.0,0.0,std::f32::consts::FRAC_PI_2]],&[[0.0;3]],&[false]);
        assert!(inst[0].translation[0].abs()<1e-6);
        assert!((inst[0].translation[1]-1.0).abs()<1e-6); }
    #[test] fn unselected_untouched() {
        let mut inst=vec![Instance{translation:[1.0,0.0,0.0],rotation_euler:[0.0;3],scale:[1.0;3]}];
        execute(&mut inst,&[false],&[[0.0,0.0,1.0]],&[[0.0;3]],&[false]);
        assert_eq!(inst[0].translation,[1.0,0.0,0.0]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 5);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
