//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_object_info.cc` (upstream 7d892b4e).
//! Object Info: object transform/geometry, original or relative space.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_object_info.cc";
pub const ORIGINAL_LINES: u32 = 297;
pub const STATUS: &str = "written-partial: depsgraph object evaluation/instancing represented by stand-in object record";

pub const UI_NAMES: &[&str] = &["Object Info"];
pub const UI_DESCRIPTION: &str = "Retrieve information from an object";
pub const IDNAMES: &[&str] = &["GeometryNodeObjectInfo"];
pub const ENUM_NAME_LEGACY: &[&str] = &["OBJECT_INFO"];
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
    PropertyDef { name: "transform_space", kind: "enum", default_value: "ORIGINAL", items: "ORIGINAL,RELATIVE" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Object", identifier: "Object", socket_type: "Object", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "As Instance", identifier: "As Instance", socket_type: "Bool", structure_type: "Single", default_value: "", min: "", max: "", flags: "available", description: "Output the entire object as single instance. This allows instancing non-geometry object types" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Transform", identifier: "Transform", socket_type: "Matrix", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Transformation matrix containing the location, rotation and scale of the object" },
    SocketDef { name: "Location", identifier: "Location", socket_type: "Vector", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Rotation", identifier: "Rotation", socket_type: "Rotation", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Scale", identifier: "Scale", socket_type: "Vector", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "available", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum TransformSpace { Original, Relative }
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectRecord {
    pub name: String,
    pub location: [f32;3], pub rotation_euler: [f32;3], pub scale: [f32;3],
    pub has_geometry: bool, pub is_edited_object: bool, pub is_modifier_object: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ExecResult {
    pub location: [f32;3], pub rotation_euler: [f32;3], pub scale: [f32;3],
    pub geometry_present: bool, pub as_instance: bool, pub warning: Option<&'static str>,
}
/// RELATIVE space subtracts the modifier object's transform (component
/// wise stand-in for matrix inversion). Geometry is withheld with a
/// warning for the edited object itself or the modifier object, unless
/// As Instance is on (then the whole object is one instance).
pub fn execute(obj: Option<&ObjectRecord>, as_instance: bool, space: TransformSpace,
               modifier: Option<&ObjectRecord>) -> ExecResult {
    let Some(o) = obj else {
        return ExecResult { location: [0.0;3], rotation_euler: [0.0;3], scale: [1.0;3],
            geometry_present: false, as_instance, warning: None };
    };
    let (mut loc, mut rot, mut scl) = (o.location, o.rotation_euler, o.scale);
    if space == TransformSpace::Relative {
        if let Some(m) = modifier {
            for k in 0..3 { loc[k] -= m.location[k]; rot[k] -= m.rotation_euler[k];
                scl[k] = if m.scale[k] != 0.0 { scl[k] / m.scale[k] } else { scl[k] }; }
        }
    }
    let (present, warning) = if as_instance { (true, None) }
        else if o.is_edited_object {
            (false, Some("Geometry cannot be retrieved from the edited object itself")) }
        else if o.is_modifier_object {
            (false, Some("Geometry cannot be retrieved from the modifier object")) }
        else { (o.has_geometry, None) };
    ExecResult { location: loc, rotation_euler: rot, scale: scl,
                 geometry_present: present, as_instance, warning }
}

#[cfg(test)]
mod tests {
    use super::*;
fn obj() -> ObjectRecord { ObjectRecord { name: "Cube".into(), location: [1.0,2.0,3.0],
        rotation_euler: [0.0;3], scale: [2.0;3], has_geometry: true,
        is_edited_object: false, is_modifier_object: false } }
    #[test] fn original_and_relative() {
        let r=execute(Some(&obj()),false,TransformSpace::Original,None);
        assert_eq!(r.location,[1.0,2.0,3.0]); assert!(r.geometry_present);
        let mut m=obj(); m.location=[1.0,0.0,0.0]; m.scale=[2.0,1.0,1.0];
        let r=execute(Some(&obj()),false,TransformSpace::Relative,Some(&m));
        assert_eq!(r.location,[0.0,2.0,3.0]); assert_eq!(r.scale,[1.0,2.0,2.0]); }
    #[test] fn self_geometry_blocked() { let mut o=obj(); o.is_edited_object=true;
        let r=execute(Some(&o),false,TransformSpace::Original,None);
        assert!(!r.geometry_present); assert!(r.warning.is_some());
        assert!(execute(Some(&o),true,TransformSpace::Original,None).geometry_present); }
    #[test] fn no_object() { let r=execute(None,false,TransformSpace::Original,None);
        assert_eq!(r.scale,[1.0;3]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 2);
        assert_eq!(OUTPUTS.len(), 5);
        assert!(!UI_NAMES.is_empty());
    }
}
