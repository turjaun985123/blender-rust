//! Subscribe to a property on all instances of a type.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.msgbus.3.py";
pub const ORIGINAL_LINES: u32 = 7;
pub const STATUS: &str = "written-partial: bpy.types.Object msgbus subscription (type key over stand-ins)";
#[derive(Clone,Copy,Debug,PartialEq)] pub struct TypeKey{ pub type_name:&'static str,
    pub property:&'static str }
pub const SUBSCRIBE_TO:TypeKey=TypeKey{type_name:"Object",property:"location"};
pub fn matches(type_name:&str,property:&str)->bool{
    SUBSCRIBE_TO.type_name==type_name && SUBSCRIBE_TO.property==property }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn type_key(){ assert!(matches("Object","location"));
        assert!(!matches("Mesh","location")); } }
