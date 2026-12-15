//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_armature.hh` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_armature.hh";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written";


use std::collections::HashMap;
#[derive(Clone,Debug,Default)] pub struct Bone{pub name:String,pub parent:Option<String>,pub length:f32,pub deform:bool}
/// Armature writer declaration: deform-bone map filled on first frame.
#[derive(Clone,Debug,Default)] pub struct UsdArmatureWriter{pub usd_path:String,pub deform_map:HashMap<String,Bone>,pub frame_has_been_written:bool}
impl UsdArmatureWriter{
 pub fn new(usd_path:String)->Self{Self{usd_path,..Default::default()}}
 pub fn init_deform_bones_map(&mut self,bones:&[Bone],only_deform:bool){
  self.deform_map.clear();
  if only_deform{for b in bones{if b.deform{self.deform_map.insert(b.name.clone(),b.clone());}}}}
 pub fn check_is_animated(object_type:&str,has_anim_data:bool)->bool{object_type=="ARMATURE"&&has_anim_data}
}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let mut w=UsdArmatureWriter::new("/S".into());
 w.init_deform_bones_map(&[Bone{name:"a".into(),deform:true,..Default::default()},Bone{name:"b".into(),..Default::default()}],true);
 assert_eq!(w.deform_map.len(),1);assert!(UsdArmatureWriter::check_is_animated("ARMATURE",true));}}
