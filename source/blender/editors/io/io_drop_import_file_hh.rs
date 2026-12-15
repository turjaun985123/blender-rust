//! Drop-import operator declarations.
//! Stand-ins replace DNA/WM/RNA types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_drop_import_file.hh";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,Default)] pub struct WmOperatorType{pub idname:String,pub name:String}
pub const WM_OT_DROP_IMPORT_FILE:&str="WM_OT_drop_import_file";
pub fn wm_ot_drop_import_file(ot:&mut WmOperatorType){
 ot.idname=WM_OT_DROP_IMPORT_FILE.into();ot.name="Drop to Import File".into();}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct DropBoxRegistration{
 pub map:&'static str,pub space:&'static str,pub region:&'static str,pub operator:&'static str}
pub fn ed_dropbox_drop_import_file()->DropBoxRegistration{DropBoxRegistration{
 map:"Window",space:"SPACE_EMPTY",region:"RGN_TYPE_WINDOW",operator:WM_OT_DROP_IMPORT_FILE}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn declarations(){let mut ot=WmOperatorType::default();wm_ot_drop_import_file(&mut ot);
  assert_eq!(ot.idname,"WM_OT_drop_import_file");
  assert_eq!(ed_dropbox_drop_import_file().map,"Window");}}
