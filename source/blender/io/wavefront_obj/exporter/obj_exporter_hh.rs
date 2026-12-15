//! Rust equivalent of upstream `source/blender/io/wavefront_obj/exporter/obj_exporter.hh` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/exporter/obj_exporter.hh";
pub const ORIGINAL_LINES: u32 = 101;
pub const STATUS: &str = "written-partial: depsgraph/collection types replaced by local scene model";

#[derive(Clone,Debug,Default,PartialEq)]
pub struct ExportObject{pub name:String,pub kind:String,pub selected:bool,pub material_names:Vec<Option<String>>}
#[derive(Clone,Debug,Default)]
pub struct ObjDepsgraph{pub eval_mode:i32,pub collection:Option<String>,pub frame:i32}
impl ObjDepsgraph{pub fn update_for_newframe(&mut self,frame:i32){self.frame=frame;}}
pub fn append_frame_to_filename(filepath:&str,frame:i32,frame_digits:usize)->String{
 let (base,ext)=filepath.rsplit_once('.').unwrap_or((filepath,"obj"));
 format!("{}_{:0width$}.{}",base,frame,ext,width=frame_digits.max(1))}
#[cfg(test)]mod tests{use super::*;#[test]fn frame_name(){assert_eq!(append_frame_to_filename("/tmp/a.obj",7,4),"/tmp/a_0007.obj");}}
