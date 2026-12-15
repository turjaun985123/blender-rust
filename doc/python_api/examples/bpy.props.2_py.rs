//! PropertyGroup collecting material settings via PointerProperty.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.props.2.py";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written-partial: bpy PropertyGroup/PointerProperty registration (settings over stand-ins)";
#[derive(Clone,Debug,Default,PartialEq)] pub struct MaterialSettings{
    pub my_int:i64, pub my_float:f64, pub my_string:String }
#[derive(Clone,Debug,Default,PartialEq)] pub struct Material{ pub my_settings:MaterialSettings }
pub const POINTER_PROP:(&str,&str,&str)=("Material","my_settings","MaterialSettings");
pub fn example()->Material{ let mut m=Material::default();
    m.my_settings.my_int=5; m.my_settings.my_float=3.0;
    m.my_settings.my_string="Foo".into(); m }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn settings(){ let m=example();
        assert_eq!((m.my_settings.my_int,m.my_settings.my_float),(5,3.0));
        assert_eq!(m.my_settings.my_string,"Foo"); } }
