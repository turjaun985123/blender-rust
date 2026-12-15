//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_grease_pencil.cc";
pub const ORIGINAL_LINES: u32 = 615;
pub const STATUS: &str = "written-partial: actual SVG/PDF import-export execution, file-select UI drawing and depsgraph/object creation";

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

pub const IMPORT_SVG_PROPS:&[PropDef]=&[PropDef{name:"use_fill",kind:PropKind::Bool}, PropDef{name:"selected_object_type",kind:PropKind::Enum}, PropDef{name:"filter_glob",kind:PropKind::String_}, PropDef{name:"filepath",kind:PropKind::String_}, PropDef{name:"directory",kind:PropKind::String_}];
pub const EXPORT_SVG_PROPS:&[PropDef]=&[PropDef{name:"frame_mode",kind:PropKind::Enum}, PropDef{name:"stroke_sample",kind:PropKind::Float}, PropDef{name:"use_uniform_width",kind:PropKind::Bool}, PropDef{name:"resolution",kind:PropKind::Int}, PropDef{name:"scale",kind:PropKind::Float}, PropDef{name:"use_scene_unit",kind:PropKind::Bool}, PropDef{name:"recenter_bounds",kind:PropKind::Bool}, PropDef{name:"filepath",kind:PropKind::String_}];
pub const EXPORT_PDF_PROPS:&[PropDef]=&[PropDef{name:"frame_mode",kind:PropKind::Enum}, PropDef{name:"use_clip_camera",kind:PropKind::Bool}, PropDef{name:"filepath",kind:PropKind::String_}];
pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"WM_OT_grease_pencil_import_svg",name:"Import SVG as Grease Pencil",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO|OPTYPE_PRESET",poll:"grease_pencil_import_svg_poll",
  invoke:"filesel_drop_import_invoke",exec:"grease_pencil_import_svg_exec",props:IMPORT_SVG_PROPS},
 OperatorDef{idname:"WM_OT_grease_pencil_export_svg",name:"Export to SVG",
  flags:"OPTYPE_PRESET",poll:"grease_pencil_export_svg_poll",
  invoke:"grease_pencil_export_svg_invoke",exec:"grease_pencil_export_svg_exec",props:EXPORT_SVG_PROPS},
 OperatorDef{idname:"WM_OT_grease_pencil_export_pdf",name:"Export to PDF",
  flags:"OPTYPE_PRESET",poll:"grease_pencil_export_pdf_poll",
  invoke:"grease_pencil_export_pdf_invoke",exec:"grease_pencil_export_pdf_exec",props:EXPORT_PDF_PROPS},
];
pub const FILE_HANDLER_EXTENSIONS:&[&str]=&[".svg"];
pub fn grease_pencil_file_handler_add()->&'static [&'static str]{FILE_HANDLER_EXTENSIONS}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FrameMode{Active,Selected,All}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SelectedObjectType{GreasePencil,All}
#[derive(Clone,Debug)]
pub struct ExportSettings{pub frame_mode:FrameMode,pub stroke_sample:f32,pub use_uniform_width:bool,
 pub resolution:i32,pub scale:f32,pub use_scene_unit:bool,pub recenter_bounds:bool}
impl Default for ExportSettings{fn default()->Self{Self{frame_mode:FrameMode::Active,
 stroke_sample:0.1,use_uniform_width:false,resolution:72,scale:1.0,use_scene_unit:false,
 recenter_bounds:false}}}
impl ExportSettings{
 pub fn validate(&self)->Result<(),&'static str>{
  if self.resolution<=0{return Err("resolution must be positive");}
  if self.scale<=0.0{return Err("scale must be positive");}
  if self.stroke_sample<0.0{return Err("stroke_sample must not be negative");} Ok(())}
 /// Effective export scale: scene-unit mode folds unit scale into `scale`.
 pub fn effective_scale(&self,unit_scale:f32)->f32{
  if self.use_scene_unit{self.scale*unit_scale}else{self.scale}}
}
/// Poll stand-ins: export needs an active grease-pencil object; import needs a window.
#[derive(Clone,Copy,Debug,Default)]
pub struct Context{pub win_active:bool,pub active_is_grease_pencil:bool,pub has_scene_camera:bool}
pub fn grease_pencil_import_svg_poll(c:&Context)->bool{c.win_active}
pub fn grease_pencil_export_svg_poll(c:&Context)->bool{c.win_active&&c.active_is_grease_pencil}
pub fn grease_pencil_export_pdf_poll(c:&Context)->bool{grease_pencil_export_svg_poll(c)}
/// Check callbacks: force the right extension on the chosen filepath.
pub fn grease_pencil_import_svg_check(p:&str)->(String,bool){ensure_extension(p,".svg")}
pub fn grease_pencil_export_svg_check(p:&str)->(String,bool){ensure_extension(p,".svg")}
pub fn grease_pencil_export_pdf_check(p:&str)->(String,bool){ensure_extension(p,".pdf")}
/// Frames exported for a frame mode, given current/selected frame numbers.
pub fn frames_to_export(mode:FrameMode,current:i32,selected:&[i32],range:(i32,i32))->Vec<i32>{
 match mode{FrameMode::Active=>vec![current],
  FrameMode::Selected=>{let mut v=selected.to_vec();v.sort_unstable();v.dedup();v}
  FrameMode::All=>(range.0..=range.1).collect()}}
/// Panel layout rows (ui_gpencil_export_settings / draw callbacks).
pub const EXPORT_PANEL_ROWS:&[&str]=&["frame_mode","stroke_sample","use_uniform_width",
 "resolution","scale","use_scene_unit","recenter_bounds"];
pub const IMPORT_PANEL_ROWS:&[&str]=&["use_fill","selected_object_type"];
#[cfg(test)] mod tests{use super::*;
 #[test] fn ext_and_frames(){assert_eq!(grease_pencil_export_pdf_check("a").0,"a.pdf");
  assert_eq!(frames_to_export(FrameMode::Selected,1,&[3,1,3],(1,9)),vec![1,3]);
  assert!(has_prop(&OPERATORS[0],"use_fill"));}}
