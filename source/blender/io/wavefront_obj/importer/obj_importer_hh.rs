//! Rust equivalent of upstream `source/blender/io/wavefront_obj/importer/obj_importer.hh` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/importer/obj_importer.hh";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written-partial: context/geometry-set types replaced by local model";

#[derive(Clone,Debug,Default,PartialEq)]
pub struct ImportedGeometry{pub name:String,pub kind:String,pub vertex_count:usize,pub face_count:usize}
pub fn collection_name_for(geometry_name:&str,separator:char)->Option<String>{
 if separator=='\0'{return None;}
 geometry_name.rfind(separator).map(|pos|geometry_name[..pos].to_string()).filter(|s|!s.is_empty())}
#[cfg(test)]mod tests{use super::*;#[test]fn collection(){assert_eq!(collection_name_for("Col/Cube",'/').unwrap(),"Col");}}
