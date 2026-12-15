//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_otio_ops.cc";
pub const ORIGINAL_LINES: u32 = 240;
pub const STATUS: &str = "written-partial: actual OTIO timeline import-export execution and sequencer integration";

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

pub const EXPORT_PROPS:&[PropDef]=&[PropDef{name:"filter_glob",kind:PropKind::String_}, PropDef{name:"filepath",kind:PropKind::String_}];
pub const IMPORT_PROPS:&[PropDef]=&[PropDef{name:"use_resolve_metadata",kind:PropKind::Bool}, PropDef{name:"filter_glob",kind:PropKind::String_}, PropDef{name:"filepath",kind:PropKind::String_}];
pub const FILTER_GLOB:&str="*.otio";
pub const OPERATORS:&[OperatorDef]=&[OperatorDef{idname:"WM_OT_otio_export",name:"Export OTIO",flags:"OPTYPE_UNDO",poll:"wm_otio_export_poll",invoke:"wm_otio_export_invoke",exec:"wm_otio_export_exec",props:EXPORT_PROPS},OperatorDef{idname:"WM_OT_otio_import",name:"Import OTIO",flags:"OPTYPE_UNDO",poll:"WM_operator_winactive",invoke:"wm_otio_import_invoke",exec:"wm_otio_import_exec",props:IMPORT_PROPS}];
pub fn file_handler_glob()->&'static str{FILTER_GLOB}
pub fn check_filepath(p:&str)->(String,bool){ensure_extension(p,".otio")}
pub fn exec_guard(filepath:Option<&str>)->Result<&str,&'static str>{
 match filepath{Some(p) if !p.is_empty()=>Ok(p),_=>Err("No filepath given")}}

pub fn otio_file_handler_add()->&'static str{FILTER_GLOB}
#[derive(Clone,Copy,Debug,Default)]
pub struct Context{pub win_active:bool,pub has_sequencer_scene:bool,pub has_strips:bool}
pub fn wm_otio_export_poll(c:&Context)->bool{c.win_active&&c.has_sequencer_scene}
/// Drop poll: only over a sequencer area.
pub fn otio_poll_drop(c:&Context)->bool{c.has_sequencer_scene}
pub fn wm_otio_export_check(p:&str)->(String,bool){check_filepath(p)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn poll(){assert!(!wm_otio_export_poll(&Context::default()));
  assert_eq!(check_filepath("t").0,"t.otio");}}

