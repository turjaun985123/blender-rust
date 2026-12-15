//! Rust equivalent of upstream `source/blender/io/wavefront_obj/importer/obj_import_file_reader.hh` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/importer/obj_import_file_reader.hh";
pub const ORIGINAL_LINES: u32 = 80;
pub const STATUS: &str = "written-partial: mmap file handling replaced by in-memory text";

#[derive(Clone,Debug,Default,PartialEq)]
pub struct ObjParser{pub use_split_objects:bool,pub use_split_groups:bool,pub mtl_libraries:Vec<String>}
impl ObjParser{pub fn new(split_objects:bool,split_groups:bool)->Self{Self{use_split_objects:split_objects,use_split_groups:split_groups,mtl_libraries:Vec::new()}}
 pub fn add_mtl_library(&mut self,path:&str){if !path.is_empty(){self.mtl_libraries.push(path.to_string());}}
 pub fn add_default_mtl_library(&mut self,obj_filepath:&str){
  let base=obj_filepath.rsplit_once('.').map(|(b,_)|b).unwrap_or(obj_filepath);
  self.add_mtl_library(&format!("{}.mtl",base));}}
#[derive(Clone,Debug,Default)]
pub struct MtlParser{pub mtl_dir_path:String}
#[cfg(test)]mod tests{use super::*;#[test]fn default_lib(){let mut p=ObjParser::new(true,false);p.add_default_mtl_library("/tmp/a.obj");assert_eq!(p.mtl_libraries,vec!["/tmp/a.mtl"]);}
}
