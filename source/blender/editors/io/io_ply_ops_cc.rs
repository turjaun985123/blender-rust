//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_ply_ops.cc";
pub const ORIGINAL_LINES: u32 = 392;
pub const STATUS: &str = "written-partial: actual PLY import-export execution, file-select UI drawing and outliner sync";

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

pub const EXPORT_PROPS:&[PropDef]=&[PropDef{name:"forward_axis",kind:PropKind::Enum}, PropDef{name:"up_axis",kind:PropKind::Enum}, PropDef{name:"global_scale",kind:PropKind::Float}, PropDef{name:"apply_modifiers",kind:PropKind::Bool}, PropDef{name:"evaluation_mode",kind:PropKind::Enum}, PropDef{name:"export_selected_objects",kind:PropKind::Bool}, PropDef{name:"collection",kind:PropKind::String_}, PropDef{name:"export_uv",kind:PropKind::Bool}, PropDef{name:"export_normals",kind:PropKind::Bool}, PropDef{name:"export_colors",kind:PropKind::Enum}, PropDef{name:"export_attributes",kind:PropKind::Bool}, PropDef{name:"export_triangulated_mesh",kind:PropKind::Bool}, PropDef{name:"ascii_format",kind:PropKind::Bool}, PropDef{name:"filter_glob",kind:PropKind::String_}, PropDef{name:"filepath",kind:PropKind::String_}];
pub const IMPORT_PROPS:&[PropDef]=&[PropDef{name:"global_scale",kind:PropKind::Float}, PropDef{name:"use_scene_unit",kind:PropKind::Bool}, PropDef{name:"forward_axis",kind:PropKind::Enum}, PropDef{name:"up_axis",kind:PropKind::Enum}, PropDef{name:"merge_verts",kind:PropKind::Bool}, PropDef{name:"import_colors",kind:PropKind::Enum}, PropDef{name:"import_attributes",kind:PropKind::Bool}, PropDef{name:"filter_glob",kind:PropKind::String_}, PropDef{name:"filepath",kind:PropKind::String_}];
pub const FILTER_GLOB:&str="*.ply";
pub const OPERATORS:&[OperatorDef]=&[OperatorDef{idname:"WM_OT_ply_export",name:"Export PLY",flags:"OPTYPE_PRESET",poll:"WM_operator_winactive",invoke:"wm_ply_export_invoke",exec:"wm_ply_export_exec",props:EXPORT_PROPS},OperatorDef{idname:"WM_OT_ply_import",name:"Import PLY",flags:"OPTYPE_UNDO|OPTYPE_PRESET",poll:"WM_operator_winactive",invoke:"filesel_drop_import_invoke",exec:"wm_ply_import_exec",props:IMPORT_PROPS}];
pub fn file_handler_glob()->&'static str{FILTER_GLOB}
pub fn check_filepath(p:&str)->(String,bool){ensure_extension(p,".ply")}
pub fn exec_guard(filepath:Option<&str>)->Result<&str,&'static str>{
 match filepath{Some(p) if !p.is_empty()=>Ok(p),_=>Err("No filepath given")}}

pub fn ply_file_handler_add()->&'static str{FILTER_GLOB}
pub const EVAL_MODES:&[&str]=&["DAG_EVAL_RENDER","DAG_EVAL_VIEWPORT"];
pub const COLOR_MODES:&[&str]=&["NONE","SRGB","LINEAR"];
#[derive(Clone,Copy,Debug)]
pub struct ExportSettings{pub global_scale:f32,pub ascii_format:bool,pub export_uv:bool,
 pub export_normals:bool}
impl Default for ExportSettings{fn default()->Self{Self{global_scale:1.0,ascii_format:false,
 export_uv:true,export_normals:true}}}
impl ExportSettings{pub fn validate(&self)->Result<(),&'static str>{
 if self.global_scale<=0.0{Err("global_scale must be positive")}else{Ok(())}}}
pub fn wm_ply_export_check(p:&str)->(String,bool){check_filepath(p)}
pub const EXPORT_PANEL_ROWS:&[&str]=&["export_selected_objects","global_scale","forward_axis",
 "up_axis","apply_modifiers","evaluation_mode","export_uv","export_normals","export_colors",
 "export_attributes","export_triangulated_mesh","ascii_format"];
pub const IMPORT_PANEL_ROWS:&[&str]=&["global_scale","use_scene_unit","forward_axis","up_axis",
 "merge_verts","import_colors","import_attributes"];
#[cfg(test)] mod tests{use super::*;
 #[test] fn ok(){assert!(ExportSettings::default().validate().is_ok());
  assert!(has_prop(&OPERATORS[1],"merge_verts"));}}

