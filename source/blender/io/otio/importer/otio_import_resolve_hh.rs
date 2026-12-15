//! Rust equivalent of upstream Blender file `source/blender/io/otio/importer/otio_import_resolve.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/otio/importer/otio_import_resolve.hh";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,Default)] pub struct Scene{pub name:String,pub width:i32,pub height:i32}
#[derive(Clone,Debug,Default)] pub struct ClipInfo{pub name:String,pub generator_kind:Option<String>,pub metadata:Vec<(String,String)>}
pub const RESOLVE_METADATA_KEY:&str="Resolve_OTIO";
pub fn metadata_get<'a>(md:&'a [(String,String)],key:&str)->Option<&'a str>{
 md.iter().find(|(k,_)|k==key).map(|(_,v)|v.as_str())}
#[cfg(test)] mod tests{use super::*;#[test] fn get(){assert_eq!(metadata_get(&[("a".into(),"b".into())],"a"),Some("b"));}}
