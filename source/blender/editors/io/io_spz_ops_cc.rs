//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_spz_ops.cc";
pub const ORIGINAL_LINES: u32 = 104;
pub const STATUS: &str = "written-partial: actual SPZ gaussian-splat import execution and outliner sync";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PropKind{Bool,Int,Float,Enum,String_}
#[derive(Clone,Copy,Debug)]
pub struct PropDef{pub name:&'static str,pub kind:PropKind}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,pub flags:&'static str,
 pub poll:&'static str,pub invoke:&'static str,pub exec:&'static str,pub props:&'static [PropDef]}
pub fn prop_names(op:&OperatorDef)->Vec<&'static str>{op.props.iter().map(|p|p.name).collect()}
pub fn has_prop(op:&OperatorDef,n:&str)->bool{op.props.iter().any(|p|p.name==n)}
/// Ensure filepath ends with `ext` (check callback behaviour); returns changed flag.
pub fn ensure_extension(path:&str,ext:&str)->(String,bool){
 if path.to_ascii_lowercase().ends_with(&ext.to_ascii_lowercase()){(path.to_string(),false)}
 else{(format!("{path}{ext}"),true)}}
pub fn extension_matches(path:&str,glob:&str)->bool{
 let lower=path.to_ascii_lowercase();
 glob.split(';').any(|g|{let g=g.trim().trim_start_matches('*');
  !g.is_empty()&&lower.ends_with(&g.to_ascii_lowercase())})}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum InvokeResult{FileSelect,Dialog,Exec,Cancelled}
/// filesel_drop_import_invoke decision: dialog when a path was supplied.
pub fn drop_import_invoke(filepath_set:bool,directory_set:bool)->InvokeResult{
 if filepath_set||directory_set{InvokeResult::Dialog}else{InvokeResult::FileSelect}}
pub fn dialog_title(paths:&[String],filepath:&str)->String{
 if paths.len()==1{paths[0].clone()}
 else if paths.is_empty(){filepath.to_string()}
 else{format!("Import {} files",paths.len())}}

pub const EXPORT_PROPS:&[PropDef]=&[PropDef{name:"filter_glob",kind:PropKind::String_}];
pub const IMPORT_PROPS:&[PropDef]=&[PropDef{name:"filter_glob",kind:PropKind::String_}, PropDef{name:"filepath",kind:PropKind::String_}, PropDef{name:"directory",kind:PropKind::String_}];
pub const FILTER_GLOB:&str="*.spz";
pub const OPERATORS:&[OperatorDef]=&[OperatorDef{idname:"WM_OT_spz_import",name:"Import SPZ",flags:"OPTYPE_UNDO",poll:"WM_operator_winactive",invoke:"filesel_drop_import_invoke",exec:"wm_spz_import_exec",props:IMPORT_PROPS}];
pub fn file_handler_glob()->&'static str{FILTER_GLOB}
pub fn check_filepath(p:&str)->(String,bool){ensure_extension(p,".spz")}
pub fn exec_guard(filepath:Option<&str>)->Result<&str,&'static str>{
 match filepath{Some(p) if !p.is_empty()=>Ok(p),_=>Err("No filepath given")}}

pub fn spz_file_handler_add()->&'static str{FILTER_GLOB}
pub const IMPORT_PANEL_ROWS:&[&str]=&[];
/// Import is the only direction upstream provides for SPZ.
pub fn supports_export()->bool{false}
#[cfg(test)] mod tests{use super::*;
 #[test] fn import_only(){assert_eq!(OPERATORS.len(),1);assert!(!supports_export());}}

