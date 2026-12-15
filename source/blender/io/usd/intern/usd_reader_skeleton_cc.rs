//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_reader_skeleton.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_skeleton.cc";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written-partial: BKE armature/object creation, import_skeleton bone building, xform read";


#[derive(Clone,Debug,Default)] pub struct Armature{pub name:String,pub bones:Vec<String>}
#[derive(Clone,Debug)] pub struct UsdSkeletonReader{pub name:String,pub object_kind:Option<String>,pub armature:Option<Armature>,pub skeleton_imported:bool,pub xform_read:bool}
impl UsdSkeletonReader{
 pub fn new(name:String)->Self{Self{name,object_kind:None,armature:None,skeleton_imported:false,xform_read:false}}
 pub fn create_object(&mut self){self.armature=Some(Armature{name:self.name.clone(),bones:vec![]});self.object_kind=Some("ARMATURE".into());}
 /// No-op without object/data; otherwise import joints then xform.
 pub fn read_object_data(&mut self,joint_names:&[String]){
  if self.object_kind.is_none()||self.armature.is_none(){return;}
  if let Some(a)=&mut self.armature{a.bones=joint_names.to_vec();}
  self.skeleton_imported=true;self.xform_read=true;}
}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let mut r=UsdSkeletonReader::new("S".into());r.read_object_data(&[]);assert!(!r.skeleton_imported);r.create_object();r.read_object_data(&["root".into()]);assert!(r.skeleton_imported&&r.xform_read);}}
