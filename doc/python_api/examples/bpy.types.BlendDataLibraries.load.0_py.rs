//! Load/link data-blocks from a library blend file.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.BlendDataLibraries.load.0.py";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written-partial: bpy.data.libraries.load context manager (selection logic over stand-ins)";
use std::collections::BTreeMap;
pub const FILEPATH:&str="//link_library.blend";
pub type Library=BTreeMap<String,Vec<String>>;
pub fn load_named(src:&Library,attr:&str,names:&[&str])->Vec<Option<String>>{
    names.iter().map(|n|src.get(attr).filter(|v|v.iter().any(|x|x==n))
        .map(|_|n.to_string())).collect() }
pub fn load_all(src:&Library,attr:&str)->Vec<Option<String>>{
    src.get(attr).cloned().unwrap_or_default().into_iter().map(Some).collect() }
pub fn link_starting_with(src:&Library,attr:&str,prefix:&str)->Vec<String>{
    src.get(attr).cloned().unwrap_or_default().into_iter()
        .filter(|n|n.starts_with(prefix)).collect() }
pub fn append_everything(src:&Library)->Library{ src.clone() }
pub fn loaded_mesh_names(dst:&[Option<String>])->Vec<&str>{
    dst.iter().filter_map(|m|m.as_deref()).collect() }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn selections(){ let mut src=Library::new();
        src.insert("scenes".into(),vec!["Scene".into()]);
        src.insert("objects".into(),vec!["Apple".into(),"Berry".into()]);
        assert_eq!(load_named(&src,"scenes",&["Scene","Missing"]),
            vec![Some("Scene".to_string()),None]);
        assert_eq!(link_starting_with(&src,"objects","A"),vec!["Apple".to_string()]); } }
