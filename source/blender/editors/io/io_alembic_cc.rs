//! Alembic import/export operators and property tables.
//! Stand-ins replace DNA/WM/RNA types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_alembic.cc";
pub const ORIGINAL_LINES: u32 = 700;
pub const STATUS: &str = "written-partial: Alembic archive IO backend, background job, file-select UI, panel layout";

pub mod opflag{pub const UNDO:u32=1<<0;pub const PRESET:u32=1<<1;}
#[derive(Clone,Debug,PartialEq)] pub struct PropDef{pub id:&'static str,pub label:&'static str,
 pub kind:&'static str,pub default_bool:bool,pub default_int:i32,pub default_float:f32,pub hidden:bool}
const fn pb(id:&'static str,label:&'static str,d:bool)->PropDef{
 PropDef{id,label,kind:"bool",default_bool:d,default_int:0,default_float:0.0,hidden:false}}
const fn pi(id:&'static str,label:&'static str,d:i32)->PropDef{
 PropDef{id,label,kind:"int",default_bool:false,default_int:d,default_float:0.0,hidden:false}}
const fn pf(id:&'static str,label:&'static str,d:f32)->PropDef{
 PropDef{id,label,kind:"float",default_bool:false,default_int:0,default_float:d,hidden:false}}
#[derive(Clone,Debug)] pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub flag:u32,pub poll:&'static str,pub props:Vec<PropDef>}
pub fn export_operator()->OperatorDef{OperatorDef{
 idname:"WM_OT_alembic_export",name:"Export Alembic",
 description:"Export current scene in an Alembic archive",flag:opflag::PRESET,
 poll:"WM_operator_winactive",props:vec![
  PropDef{id:"filter_glob",label:"",kind:"string",default_bool:false,default_int:0,default_float:0.0,hidden:true},
  pi("start","Start Frame",i32::MIN),pi("end","End Frame",i32::MIN),
  pi("xsamples","Transform Samples",1),pi("gsamples","Geometry Samples",1),
  pf("sh_open","Shutter Open",0.0),pf("sh_close","Shutter Close",1.0),
  pb("selected","Selected Objects",false),pb("flatten","Flatten Hierarchy",false),
  PropDef{id:"collection",label:"Collection",kind:"string",default_bool:false,default_int:0,default_float:0.0,hidden:false},
  pb("uvs","UV Coordinates",true),pb("packuv","Merge UVs",true),
  pb("normals","Normals",true),pb("vcolors","Color Attributes",false),
  pb("orcos","Generated Coordinates",true),pb("face_sets","Face Sets",false),
  pb("subdiv_schema","Use Subdivision Schema",false),pb("apply_subdiv","Apply Subdivision",false),
  pb("curves_as_mesh","Curves as Mesh",false),pb("use_instancing","Use Instancing",true),
  pf("global_scale","Scale",1.0),pb("triangulate","Triangulate",false),
  PropDef{id:"quad_method",label:"Quad Method",kind:"enum:MOD_TRIANGULATE_QUAD_SHORTEDGE",default_bool:false,default_int:0,default_float:0.0,hidden:false},
  PropDef{id:"ngon_method",label:"Polygon Method",kind:"enum:MOD_TRIANGULATE_NGON_BEAUTY",default_bool:false,default_int:0,default_float:0.0,hidden:false},
  pb("export_hair","Hair",true),pb("export_particles","Particles",true),
  pb("export_custom_properties","Custom Properties",true),
  pb("as_background_job","Run as Background Job",false),
  PropDef{id:"evaluation_mode",label:"Evaluation Mode",kind:"enum:DAG_EVAL_RENDER",default_bool:false,default_int:0,default_float:0.0,hidden:false},
  pb("init_scene_frame_range","",true),
 ]}}
pub fn import_operator()->OperatorDef{OperatorDef{
 idname:"WM_OT_alembic_import",name:"Import Alembic",description:"Load an Alembic archive",
 flag:opflag::UNDO|opflag::PRESET,poll:"WM_operator_winactive",props:vec![
  PropDef{id:"filter_glob",label:"",kind:"string",default_bool:false,default_int:0,default_float:0.0,hidden:true},
  pf("scale","Scale",1.0),pb("set_frame_range","Set Scene Frame Range",true),
  pb("validate_meshes","Validate Meshes",false),
  pb("always_add_cache_reader","Always Add Cache Reader",false),
  pb("is_sequence","Is Sequence",false),pb("relative_path","Relative Path",false),
  pb("as_background_job","Run as Background Job",false),
 ]}}
#[derive(Clone,Debug)] pub struct ExportParams{pub filepath:String,pub frame_start:i32,pub frame_end:i32,
 pub xsamples:i32,pub gsamples:i32,pub sh_open:f32,pub sh_close:f32,pub selected:bool,
 pub uvs:bool,pub normals:bool,pub global_scale:f32,pub triangulate:bool,
 pub as_background_job:bool,pub collection:String}
impl Default for ExportParams{fn default()->Self{Self{filepath:String::new(),
 frame_start:i32::MIN,frame_end:i32::MIN,xsamples:1,gsamples:1,sh_open:0.0,sh_close:1.0,
 selected:false,uvs:true,normals:true,global_scale:1.0,triangulate:false,
 as_background_job:true,collection:String::new()}}}
impl ExportParams{
 pub fn check(&mut self,scene_start:i32,scene_end:i32,init_range:bool)->bool{
  // wm_alembic_export_check: seed frame range from scene once, ensure .abc.
  let mut changed=false;
  if init_range{self.frame_start=scene_start;self.frame_end=scene_end;changed=true;}
  if !self.filepath.is_empty()&&!self.filepath.to_lowercase().ends_with(".abc"){
   self.filepath.push_str(".abc");changed=true;}
  changed}
 pub fn validate(&self)->Result<(),String>{
  if self.filepath.is_empty(){return Err("No filepath given".into());}
  if self.frame_end<self.frame_start{return Err("End frame before start frame".into());}
  if self.xsamples<1||self.gsamples<1{return Err("Samples must be at least 1".into());}
  if self.global_scale<=0.0{return Err("Scale must be positive".into());}
  Ok(())}
 pub fn frame_count(&self)->i32{(self.frame_end-self.frame_start+1).max(0)}}
#[derive(Clone,Debug)] pub struct ImportParams{pub paths:Vec<String>,pub scale:f32,
 pub is_sequence:bool,pub set_frame_range:bool,pub validate_meshes:bool,
 pub always_add_cache_reader:bool,pub as_background_job:bool}
impl Default for ImportParams{fn default()->Self{Self{paths:Vec::new(),scale:1.0,
 is_sequence:false,set_frame_range:true,validate_meshes:false,
 always_add_cache_reader:false,as_background_job:true}}}
impl ImportParams{
 pub fn validate(&self)->Result<(),String>{
  if self.paths.is_empty(){return Err("No filepath given".into());}
  if self.paths.iter().any(|p|!p.to_lowercase().ends_with(".abc")){
   return Err("Only .abc files are supported".into());}
  Ok(())}}
pub fn get_sequence_len(paths:&[String])->usize{
 // Numbered sequence members sharing prefix/suffix around the frame number.
 if paths.is_empty(){return 0;}
 let stem=|p:&str|p.trim_end_matches(|c:char|c.is_ascii_digit()||c=='.').to_string();
 let first=stem(&paths[0]);
 paths.iter().filter(|p|stem(p)==first).count()}
#[derive(Clone,Debug)] pub struct FileHandler{pub idname:&'static str,pub extensions:&'static str,
 pub import_operator:&'static str,pub export_operator:Option<&'static str>}
pub fn alembic_file_handler_add()->FileHandler{FileHandler{
 idname:"Alembic",extensions:".abc",import_operator:"WM_OT_alembic_import",
 export_operator:Some("WM_OT_alembic_export")}}
/// Panel layout order for export settings (ui_alembic_export_settings).
pub const EXPORT_PANEL:&[&str]=&["global_scale","selected","start","end","xsamples","gsamples",
 "sh_open","sh_close","use_instancing","export_custom_properties","flatten","evaluation_mode",
 "uvs","packuv","normals","vcolors","orcos","face_sets","curves_as_mesh","apply_subdiv",
 "subdiv_schema","triangulate","quad_method","ngon_method","export_hair","export_particles"];
pub const IMPORT_PANEL:&[&str]=&["scale","relative_path","set_frame_range","is_sequence",
 "validate_meshes","always_add_cache_reader"];
#[cfg(test)] mod tests{use super::*;
 #[test] fn check_adds_ext_and_range(){let mut p=ExportParams::default();
  p.filepath="/tmp/out".into();assert!(p.check(1,250,true));
  assert_eq!(p.filepath,"/tmp/out.abc");assert_eq!(p.frame_count(),250);
  assert!(p.validate().is_ok());}
 #[test] fn import_rejects_other_ext(){let mut p=ImportParams::default();
  p.paths=vec!["x.fbx".into()];assert!(p.validate().is_err());}
 #[test] fn operator_tables(){assert_eq!(export_operator().idname,"WM_OT_alembic_export");
  assert!(import_operator().props.iter().any(|p|p.id=="always_add_cache_reader"));}
 #[test] fn sequence_len(){let paths=vec!["a001.abc".to_string(),"a002.abc".into(),"b001.abc".into()];
  assert_eq!(get_sequence_len(&paths),2);}}
