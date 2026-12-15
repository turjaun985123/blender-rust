//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_obj.cc";
pub const ORIGINAL_LINES: u32 = 581;
pub const STATUS: &str = "written-partial: actual OBJ/MTL import-export execution, file-select UI drawing and outliner sync";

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

pub const EXPORT_PROPS:&[PropDef]=&[PropDef{name:"export_animation",kind:PropKind::Bool}, PropDef{name:"start_frame",kind:PropKind::Int}, PropDef{name:"end_frame",kind:PropKind::Int}, PropDef{name:"forward_axis",kind:PropKind::Enum}, PropDef{name:"up_axis",kind:PropKind::Enum}, PropDef{name:"global_scale",kind:PropKind::Float}, PropDef{name:"apply_modifiers",kind:PropKind::Bool}, PropDef{name:"apply_transform",kind:PropKind::Bool}, PropDef{name:"export_eval_mode",kind:PropKind::Enum}, PropDef{name:"export_selected_objects",kind:PropKind::Bool}, PropDef{name:"export_uv",kind:PropKind::Bool}, PropDef{name:"export_normals",kind:PropKind::Bool}, PropDef{name:"export_colors",kind:PropKind::Bool}, PropDef{name:"export_materials",kind:PropKind::Bool}, PropDef{name:"export_pbr_extensions",kind:PropKind::Bool}, PropDef{name:"path_mode",kind:PropKind::Enum}, PropDef{name:"export_triangulated_mesh",kind:PropKind::Bool}, PropDef{name:"export_curves_as_nurbs",kind:PropKind::Bool}, PropDef{name:"export_object_groups",kind:PropKind::Bool}, PropDef{name:"export_material_groups",kind:PropKind::Bool}, PropDef{name:"export_vertex_groups",kind:PropKind::Bool}, PropDef{name:"export_smooth_groups",kind:PropKind::Bool}, PropDef{name:"smooth_group_bitflags",kind:PropKind::Bool}, PropDef{name:"filter_glob",kind:PropKind::String_}, PropDef{name:"collection",kind:PropKind::String_}, PropDef{name:"filepath",kind:PropKind::String_}];
pub const IMPORT_PROPS:&[PropDef]=&[PropDef{name:"global_scale",kind:PropKind::Float}, PropDef{name:"clamp_size",kind:PropKind::Float}, PropDef{name:"forward_axis",kind:PropKind::Enum}, PropDef{name:"up_axis",kind:PropKind::Enum}, PropDef{name:"use_split_objects",kind:PropKind::Bool}, PropDef{name:"use_split_groups",kind:PropKind::Bool}, PropDef{name:"import_vertex_groups",kind:PropKind::Bool}, PropDef{name:"validate_meshes",kind:PropKind::Bool}, PropDef{name:"close_spline_loops",kind:PropKind::Bool}, PropDef{name:"collection_separator",kind:PropKind::String_}, PropDef{name:"mtl_name_collision_mode",kind:PropKind::Enum}, PropDef{name:"filter_glob",kind:PropKind::String_}, PropDef{name:"filepath",kind:PropKind::String_}];
pub const FILTER_GLOB:&str="*.obj;*.mtl";
pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"WM_OT_obj_export",name:"Export Wavefront OBJ",flags:"OPTYPE_PRESET",
  poll:"WM_operator_winactive",invoke:"wm_obj_export_invoke",exec:"wm_obj_export_exec",props:EXPORT_PROPS},
 OperatorDef{idname:"WM_OT_obj_import",name:"Import Wavefront OBJ",flags:"OPTYPE_UNDO|OPTYPE_PRESET",
  poll:"WM_operator_winactive",invoke:"filesel_drop_import_invoke",exec:"wm_obj_import_exec",props:IMPORT_PROPS}];
pub fn obj_file_handler_add()->&'static str{FILTER_GLOB}
pub const EVAL_MODES:&[&str]=&["DAG_EVAL_RENDER","DAG_EVAL_VIEWPORT"];
pub const PATH_MODES:&[&str]=&["PATH_REFERENCE_AUTO","PATH_REFERENCE_ABSOLUTE",
 "PATH_REFERENCE_RELATIVE","PATH_REFERENCE_MATCH","PATH_REFERENCE_STRIP","PATH_REFERENCE_COPY"];
pub const MTL_COLLISION_MODES:&[&str]=&["OBJ_MTL_NAME_COLLISION_MAKE_UNIQUE",
 "OBJ_MTL_NAME_COLLISION_REFERENCE_EXISTING"];
pub const AXES:&[&str]=&["X","Y","Z","-X","-Y","-Z"];
#[derive(Clone,Debug)]
pub struct ExportSettings{pub global_scale:f32,pub forward_axis:usize,pub up_axis:usize,
 pub export_animation:bool,pub start_frame:i32,pub end_frame:i32,pub export_materials:bool,
 pub export_pbr_extensions:bool}
impl Default for ExportSettings{fn default()->Self{Self{global_scale:1.0,forward_axis:5,
 up_axis:1,export_animation:false,start_frame:1,end_frame:250,export_materials:true,
 export_pbr_extensions:false}}}
impl ExportSettings{
 pub fn validate(&self)->Result<(),&'static str>{
  if self.global_scale<=0.0{return Err("global_scale must be positive");}
  if self.forward_axis%3==self.up_axis%3{return Err("forward and up axes must differ");}
  if self.export_animation&&self.end_frame<self.start_frame{return Err("end before start");}
  Ok(())}
 /// PBR extension rows only show when materials are exported (panel logic).
 pub fn material_rows_visible(&self)->bool{self.export_materials}
 pub fn frame_range(&self,scene:(i32,i32))->(i32,i32){
  if self.export_animation{(self.start_frame,self.end_frame)}else{scene}}
}
pub fn wm_obj_export_check(p:&str)->(String,bool){ensure_extension(p,".obj")}
/// Exec guard shared by import/export: filepath must be set.
pub fn exec_guard(filepath:Option<&str>)->Result<&str,&'static str>{
 match filepath{Some(p) if !p.is_empty()=>Ok(p),_=>Err("No filepath given")}}
pub const EXPORT_PANEL_ROWS:&[&str]=&["export_selected_objects","global_scale","forward_axis",
 "up_axis","export_uv","export_normals","export_colors","export_curves_as_nurbs",
 "apply_modifiers","apply_transform","export_eval_mode","export_object_groups",
 "export_material_groups","export_vertex_groups","export_smooth_groups","export_materials",
 "export_pbr_extensions","path_mode","export_animation","start_frame","end_frame"];
pub const IMPORT_PANEL_ROWS:&[&str]=&["global_scale","clamp_size","forward_axis","up_axis",
 "use_split_objects","use_split_groups","import_vertex_groups","validate_meshes",
 "close_spline_loops","collection_separator","mtl_name_collision_mode"];
/// Notifiers posted after a successful import.
pub const IMPORT_NOTIFIERS:&[&str]=&["NC_SCENE|ND_OB_SELECT","NC_SCENE|ND_OB_ACTIVE",
 "NC_SCENE|ND_LAYER_CONTENT"];
#[cfg(test)] mod tests{use super::*;
 #[test] fn checks(){assert!(extension_matches("a.MTL",FILTER_GLOB));
  assert!(ExportSettings::default().validate().is_ok());
  assert_eq!(exec_guard(None),Err("No filepath given"));}}
