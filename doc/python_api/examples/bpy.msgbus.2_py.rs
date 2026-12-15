//! Subscribe key via path_resolve without converting property.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.msgbus.2.py";
pub const ORIGINAL_LINES: u32 = 8;
pub const STATUS: &str = "written-partial: bpy path_resolve subscription key (key construction over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct SubscribeKey{ pub datablock:String,
    pub property:String, pub resolve:bool }
pub fn subscribe_to(object_name:&str)->SubscribeKey{
    // path_resolve("name", False): avoid conversion to a plain Python object.
    SubscribeKey{datablock:object_name.into(),property:"name".into(),resolve:false} }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn key(){ let k=subscribe_to("Cube");
        assert_eq!((k.property.as_str(),k.resolve),("name",false)); } }
