//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_self_object.cc` (upstream 7d892b4e).
//! Self Object: the object the modifier/node group is evaluated on.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_self_object.cc";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Self Object"];
pub const UI_DESCRIPTION: &str = "Retrieve the object that contains the geometry nodes modifier currently being executed";
pub const IDNAMES: &[&str] = &["GeometryNodeSelfObject", "GeometryNodeSelfObject"];
pub const ENUM_NAME_LEGACY: &[&str] = &["SELF_OBJECT"];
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
    SocketDef { name: "Self Object", identifier: "Self Object", socket_type: "Object", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

#[derive(Clone, Debug, PartialEq)]
pub struct ObjectRecord { pub name: String, pub has_geometry: bool }
/// Output is the self object reference; in a tool context or without an
/// owner object it is empty (None).
pub fn execute(self_object: Option<&ObjectRecord>) -> Option<ObjectRecord> {
    self_object.cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn passthrough() { let o=ObjectRecord{name:"Cube".into(),has_geometry:true};
        assert_eq!(execute(Some(&o)),Some(o)); assert_eq!(execute(None),None); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 0);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
