//! Keyframe the hovered button property.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.context.property.0.py";
pub const ORIGINAL_LINES: u32 = 16;
pub const STATUS: &str = "written-partial: bpy.context.property and keyframe_insert (tuple handling over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct ActiveProperty{ pub datablock:String,
    pub data_path:String, pub index:i32 }
pub fn keyframe_call(active:Option<&ActiveProperty>)->Option<String>{
    active.map(|p|format!("{}.keyframe_insert(data_path={:?}, index={}, frame=1)",
        p.datablock,p.data_path,p.index)) }
pub const NOTE:&str="non-ID data may be returned, e.g. operator properties";
#[cfg(test)] mod tests{ use super::*;
    #[test] fn inserts(){ assert_eq!(keyframe_call(None),None);
        let p=ActiveProperty{datablock:"Cube".into(),data_path:"location".into(),index:2};
        assert!(keyframe_call(Some(&p)).unwrap().contains("frame=1")); } }
