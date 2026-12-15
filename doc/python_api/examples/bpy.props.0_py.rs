//! Assign custom float property to existing Material type.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.props.0.py";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written-partial: bpy.props.FloatProperty on bpy.types.Material (property assignment over stand-ins)";
#[derive(Clone,Copy,Debug,PartialEq)] pub struct PropDef{ pub owner_type:&'static str,
    pub attr:&'static str, pub kind:&'static str, pub name:&'static str }
pub const CUSTOM_FLOAT:PropDef=PropDef{owner_type:"Material",attr:"custom_float",
    kind:"FloatProperty",name:"Test Property"};
#[derive(Clone,Debug,Default,PartialEq)] pub struct Material{ pub custom_float:f64 }
pub fn example()->Material{ let mut m=Material::default(); m.custom_float=5.0; m }
pub const ASSIGNABLE_TO:[&str;3]=["ID subclass","Bone","PoseBone"];
pub const WARNING:&str="access may happen in threaded context, per data-block";
#[cfg(test)] mod tests{ use super::*;
    #[test] fn assigns(){ assert_eq!(example().custom_float,5.0); } }
