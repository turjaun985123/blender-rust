//! FBX operator declarations.
//! Stand-ins replace DNA/WM/RNA types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_fbx_ops.hh";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,Default)] pub struct WmOperatorType{pub idname:String,pub name:String}
pub const WM_OT_FBX_IMPORT:&str="WM_OT_fbx_import";
pub fn wm_ot_fbx_import(ot:&mut WmOperatorType){
 ot.idname=WM_OT_FBX_IMPORT.into();ot.name="Import FBX".into();}
pub mod ed_io{
 pub fn fbx_file_handler_add()->(&'static str,&'static str){(".fbx","WM_OT_fbx_import")}}
pub fn register_all()->Vec<WmOperatorType>{
 let mut ot=WmOperatorType::default();wm_ot_fbx_import(&mut ot);vec![ot]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn declarations(){assert_eq!(register_all()[0].idname,"WM_OT_fbx_import");
  assert_eq!(ed_io::fbx_file_handler_add().0,".fbx");}}
