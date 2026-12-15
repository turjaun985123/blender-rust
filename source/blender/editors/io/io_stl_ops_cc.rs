//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_stl_ops.cc";
pub const ORIGINAL_LINES: u32 = 363;
pub const STATUS: &str = "written-partial: actual STL import-export execution, batch export and file-select UI drawing";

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

pub const EXPORT_PROPS:&[PropDef]=&[PropDef{name:"ascii_format",kind:PropKind::Bool}, PropDef{name:"use_batch",kind:PropKind::Bool}, PropDef{name:"export_selected_objects",kind:PropKind::Bool}, PropDef{name:"collection",kind:PropKind::String_}, PropDef{name:"global_scale",kind:PropKind::Float}, PropDef{name:"use_scene_unit",kind:PropKind::Bool}, PropDef{name:"forward_axis",kind:PropKind::Enum}, PropDef{name:"up_axis",kind:PropKind::Enum}, PropDef{name:"apply_modifiers",kind:PropKind::Bool}, PropDef{name:"evaluation_mode",kind:PropKind::Enum}, PropDef{name:"filter_glob",kind:PropKind::String_}, PropDef{name:"filepath",kind:PropKind::String_}];
pub const IMPORT_PROPS:&[PropDef]=&[PropDef{name:"global_scale",kind:PropKind::Float}, PropDef{name:"use_scene_unit",kind:PropKind::Bool}, PropDef{name:"use_facet_normal",kind:PropKind::Bool}, PropDef{name:"forward_axis",kind:PropKind::Enum}, PropDef{name:"up_axis",kind:PropKind::Enum}, PropDef{name:"use_mesh_validate",kind:PropKind::Bool}, PropDef{name:"filter_glob",kind:PropKind::String_}, PropDef{name:"filepath",kind:PropKind::String_}];
pub const FILTER_GLOB:&str="*.stl";
pub const OPERATORS:&[OperatorDef]=&[OperatorDef{idname:"WM_OT_stl_export",name:"Export STL",flags:"OPTYPE_PRESET",poll:"WM_operator_winactive",invoke:"wm_stl_export_invoke",exec:"wm_stl_export_exec",props:EXPORT_PROPS},OperatorDef{idname:"WM_OT_stl_import",name:"Import STL",flags:"OPTYPE_UNDO|OPTYPE_PRESET",poll:"WM_operator_winactive",invoke:"filesel_drop_import_invoke",exec:"wm_stl_import_exec",props:IMPORT_PROPS}];
pub fn file_handler_glob()->&'static str{FILTER_GLOB}
pub fn check_filepath(p:&str)->(String,bool){ensure_extension(p,".stl")}
pub fn exec_guard(filepath:Option<&str>)->Result<&str,&'static str>{
 match filepath{Some(p) if !p.is_empty()=>Ok(p),_=>Err("No filepath given")}}

pub fn stl_file_handler_add()->&'static str{FILTER_GLOB}
pub const EVAL_MODES:&[&str]=&["DAG_EVAL_RENDER","DAG_EVAL_VIEWPORT"];
#[derive(Clone,Copy,Debug)]
pub struct ExportSettings{pub ascii_format:bool,pub use_batch:bool,pub global_scale:f32,
 pub use_scene_unit:bool}
impl Default for ExportSettings{fn default()->Self{Self{ascii_format:false,use_batch:false,
 global_scale:1.0,use_scene_unit:true}}}
impl ExportSettings{
 pub fn validate(&self)->Result<(),&'static str>{
  if self.global_scale<=0.0{Err("global_scale must be positive")}else{Ok(())}}
 /// Batch mode writes one file per object: derive per-object names.
 pub fn batch_filename(&self,base:&str,object:&str)->String{
  if self.use_batch{format!("{base}_{object}.stl")}else{format!("{base}.stl")}}}
pub fn wm_stl_export_check(p:&str)->(String,bool){check_filepath(p)}
pub fn wm_stl_import_check(p:&str)->(String,bool){check_filepath(p)}
pub const EXPORT_PANEL_ROWS:&[&str]=&["ascii_format","use_batch","export_selected_objects",
 "global_scale","use_scene_unit","forward_axis","up_axis","apply_modifiers","evaluation_mode"];
pub const IMPORT_PANEL_ROWS:&[&str]=&["global_scale","use_scene_unit","use_facet_normal",
 "forward_axis","up_axis","use_mesh_validate"];
#[cfg(test)] mod tests{use super::*;
 #[test] fn batch(){let mut s=ExportSettings::default();s.use_batch=true;
  assert_eq!(s.batch_filename("out","Cube"),"out_Cube.stl");}}

