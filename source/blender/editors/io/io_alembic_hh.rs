//! Alembic operator declarations.
//! Stand-ins replace DNA/WM/RNA types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_alembic.hh";
pub const ORIGINAL_LINES: u32 = 22;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,Default)] pub struct WmOperatorType{pub idname:String,pub name:String}
pub const ALEMBIC_EXPORT_IDNAME:&str="WM_OT_alembic_export";
pub const ALEMBIC_IMPORT_IDNAME:&str="WM_OT_alembic_import";
pub fn wm_ot_alembic_export(ot:&mut WmOperatorType){
 ot.idname=ALEMBIC_EXPORT_IDNAME.into();ot.name="Export Alembic".into();}
pub fn wm_ot_alembic_import(ot:&mut WmOperatorType){
 ot.idname=ALEMBIC_IMPORT_IDNAME.into();ot.name="Import Alembic".into();}
pub mod ed_io{
 pub fn alembic_file_handler_add()->(&'static str,&'static str){(".abc","WM_OT_alembic_import")}}
pub fn register_all()->Vec<WmOperatorType>{
 let mut a=WmOperatorType::default();wm_ot_alembic_export(&mut a);
 let mut b=WmOperatorType::default();wm_ot_alembic_import(&mut b);vec![a,b]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn declarations(){let ops=register_all();assert_eq!(ops.len(),2);
  assert_eq!(ed_io::alembic_file_handler_add().0,".abc");}}
