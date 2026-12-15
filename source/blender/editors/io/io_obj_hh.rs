//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_obj.hh";
pub const ORIGINAL_LINES: u32 = 22;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug)]
pub struct OperatorDecl{pub idname:&'static str,pub feature:Option<&'static str>}
pub const OPERATORS:&[OperatorDecl]=&[OperatorDecl{idname:"WM_OT_obj_export",feature:None},OperatorDecl{idname:"WM_OT_obj_import",feature:None}];
pub const FILE_HANDLER:Option<&'static str>=Some("obj_file_handler_add");
pub fn operator_ids(features:&[&str])->Vec<&'static str>{
 OPERATORS.iter().filter(|o|o.feature.map_or(true,|f|features.contains(&f)))
  .map(|o|o.idname).collect()}

#[cfg(test)] mod tests{use super::*;
 #[test] fn decls(){assert!(!OPERATORS.is_empty());
  assert_eq!(operator_ids(&[]).len(),OPERATORS.iter().filter(|o|o.feature.is_none()).count());}}
