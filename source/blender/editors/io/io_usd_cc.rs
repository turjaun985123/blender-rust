//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_usd.cc";
pub const ORIGINAL_LINES: u32 = 1253;
pub const STATUS: &str = "written-partial: actual USD stage import-export execution, material/texture conversion and file-select UI drawing";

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

pub const EXPORT_PROPS:&[PropDef]=&[PropDef{name:"filter_glob",kind:PropKind::String_}, PropDef{name:"selected_objects_only",kind:PropKind::Bool}, PropDef{name:"collection",kind:PropKind::String_}, PropDef{name:"export_animation",kind:PropKind::Bool}, PropDef{name:"incremental_frames",kind:PropKind::Int}, PropDef{name:"export_hair",kind:PropKind::Bool}, PropDef{name:"export_uvmaps",kind:PropKind::Bool}, PropDef{name:"rename_uvmaps",kind:PropKind::Bool}, PropDef{name:"export_mesh_colors",kind:PropKind::Bool}, PropDef{name:"export_normals",kind:PropKind::Bool}, PropDef{name:"export_materials",kind:PropKind::Bool}, PropDef{name:"export_subdivision",kind:PropKind::Enum}, PropDef{name:"export_armatures",kind:PropKind::Bool}, PropDef{name:"only_deform_bones",kind:PropKind::Bool}, PropDef{name:"export_shapekeys",kind:PropKind::Bool}, PropDef{name:"use_instancing",kind:PropKind::Bool}, PropDef{name:"evaluation_mode",kind:PropKind::Enum}, PropDef{name:"generate_preview_surface",kind:PropKind::Bool}, PropDef{name:"generate_materialx_network",kind:PropKind::Bool}, PropDef{name:"convert_orientation",kind:PropKind::Bool}, PropDef{name:"export_global_forward_selection",kind:PropKind::Enum}, PropDef{name:"export_global_up_selection",kind:PropKind::Enum}, PropDef{name:"export_textures_mode",kind:PropKind::Enum}, PropDef{name:"overwrite_textures",kind:PropKind::Bool}, PropDef{name:"relative_paths",kind:PropKind::Bool}, PropDef{name:"xform_op_mode",kind:PropKind::Enum}, PropDef{name:"root_prim_path",kind:PropKind::String_}, PropDef{name:"export_custom_properties",kind:PropKind::Bool}, PropDef{name:"custom_properties_namespace",kind:PropKind::String_}, PropDef{name:"accessibility_label",kind:PropKind::String_}, PropDef{name:"accessibility_description",kind:PropKind::String_}, PropDef{name:"author_blender_name",kind:PropKind::Bool}, PropDef{name:"convert_world_material",kind:PropKind::Bool}, PropDef{name:"allow_unicode",kind:PropKind::Bool}, PropDef{name:"export_meshes",kind:PropKind::Bool}, PropDef{name:"export_lights",kind:PropKind::Bool}, PropDef{name:"export_cameras",kind:PropKind::Bool}, PropDef{name:"export_curves",kind:PropKind::Bool}, PropDef{name:"export_points",kind:PropKind::Bool}, PropDef{name:"export_volumes",kind:PropKind::Bool}, PropDef{name:"triangulate_meshes",kind:PropKind::Bool}, PropDef{name:"quad_method",kind:PropKind::Enum}, PropDef{name:"ngon_method",kind:PropKind::Enum}, PropDef{name:"usdz_downscale_size",kind:PropKind::Enum}, PropDef{name:"usdz_downscale_custom_size",kind:PropKind::Int}, PropDef{name:"merge_parent_xform",kind:PropKind::Bool}, PropDef{name:"convert_scene_units",kind:PropKind::Enum}, PropDef{name:"meters_per_unit",kind:PropKind::Float}, PropDef{name:"filepath",kind:PropKind::String_}];
pub const IMPORT_PROPS:&[PropDef]=&[PropDef{name:"filter_glob",kind:PropKind::String_}, PropDef{name:"scale",kind:PropKind::Float}, PropDef{name:"set_frame_range",kind:PropKind::Bool}, PropDef{name:"import_cameras",kind:PropKind::Bool}, PropDef{name:"import_curves",kind:PropKind::Bool}, PropDef{name:"import_lights",kind:PropKind::Bool}, PropDef{name:"import_materials",kind:PropKind::Bool}, PropDef{name:"import_meshes",kind:PropKind::Bool}, PropDef{name:"import_volumes",kind:PropKind::Bool}, PropDef{name:"import_shapes",kind:PropKind::Bool}, PropDef{name:"import_skeletons",kind:PropKind::Bool}, PropDef{name:"import_blendshapes",kind:PropKind::Bool}, PropDef{name:"import_points",kind:PropKind::Bool}, PropDef{name:"import_subdivision",kind:PropKind::Bool}, PropDef{name:"support_scene_instancing",kind:PropKind::Bool}, PropDef{name:"import_visible_only",kind:PropKind::Bool}, PropDef{name:"create_collection",kind:PropKind::Bool}, PropDef{name:"read_mesh_uvs",kind:PropKind::Bool}, PropDef{name:"read_mesh_colors",kind:PropKind::Bool}, PropDef{name:"read_mesh_attributes",kind:PropKind::Bool}, PropDef{name:"prim_path_mask",kind:PropKind::String_}, PropDef{name:"import_guide",kind:PropKind::Bool}, PropDef{name:"import_proxy",kind:PropKind::Bool}, PropDef{name:"import_render",kind:PropKind::Bool}, PropDef{name:"import_all_materials",kind:PropKind::Bool}, PropDef{name:"import_usd_preview",kind:PropKind::Bool}, PropDef{name:"set_material_blend",kind:PropKind::Bool}, PropDef{name:"light_intensity_scale",kind:PropKind::Float}, PropDef{name:"mtl_purpose",kind:PropKind::Enum}, PropDef{name:"mtl_name_collision_mode",kind:PropKind::Enum}, PropDef{name:"import_textures_mode",kind:PropKind::Enum}, PropDef{name:"import_textures_dir",kind:PropKind::String_}, PropDef{name:"tex_name_collision_mode",kind:PropKind::Enum}, PropDef{name:"property_import_mode",kind:PropKind::Enum}, PropDef{name:"validate_meshes",kind:PropKind::Bool}, PropDef{name:"create_world_material",kind:PropKind::Bool}, PropDef{name:"import_defined_only",kind:PropKind::Bool}, PropDef{name:"merge_parent_xform",kind:PropKind::Bool}, PropDef{name:"apply_unit_conversion_scale",kind:PropKind::Bool}, PropDef{name:"filepath",kind:PropKind::String_}];
pub const FILTER_GLOB:&str="*.usd;*.usda;*.usdc;*.usdz";
pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"WM_OT_usd_export",name:"Export USD",flags:"OPTYPE_REGISTER|OPTYPE_PRESET",
  poll:"WM_operator_winactive",invoke:"wm_usd_export_invoke",exec:"wm_usd_export_exec",props:EXPORT_PROPS},
 OperatorDef{idname:"WM_OT_usd_import",name:"Import USD",flags:"OPTYPE_UNDO|OPTYPE_PRESET",
  poll:"WM_operator_winactive",invoke:"wm_usd_import_invoke",exec:"wm_usd_import_exec",props:IMPORT_PROPS}];
pub fn usd_file_handler_add()->&'static str{FILTER_GLOB}
pub const EVAL_MODES:&[&str]=&["DAG_EVAL_RENDER","DAG_EVAL_VIEWPORT"];
/// process_prim_path: normalise a prim path (leading slash, no trailing/double slashes).
pub fn process_prim_path(path:&str)->String{
 let mut parts:Vec<&str>=path.split('/').filter(|s|!s.is_empty()).collect();
 if parts.is_empty(){return "/".to_string();}
 // USD identifiers: replace invalid chars with underscore.
 let cleaned:Vec<String>=parts.drain(..).map(|p|p.chars()
  .map(|c|if c.is_ascii_alphanumeric()||c=='_'{c}else{'_'}).collect()).collect();
 format!("/{}",cleaned.join("/"))}
pub fn prim_path_is_valid(path:&str)->bool{
 path.starts_with('/')&&!path.ends_with('/')&&!path.contains("//")
  &&path.chars().all(|c|c.is_ascii_alphanumeric()||c=='_'||c=='/')}
/// Axis update callbacks keep forward/up from colliding.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Axis{X,Y,Z,NegX,NegY,NegZ}
impl Axis{pub fn base(self)->u8{match self{Axis::X|Axis::NegX=>0,Axis::Y|Axis::NegY=>1,_=>2}}}
#[derive(Clone,Copy,Debug)]
pub struct Orientation{pub forward:Axis,pub up:Axis}
impl Orientation{
 pub fn forward_axis_update(&mut self,a:Axis){self.forward=a;
  if self.up.base()==a.base(){self.up=if a.base()==2{Axis::Y}else{Axis::Z};}}
 pub fn up_axis_update(&mut self,a:Axis){self.up=a;
  if self.forward.base()==a.base(){self.forward=if a.base()==1{Axis::NegZ}else{Axis::Y};}}
 pub fn is_valid(&self)->bool{self.forward.base()!=self.up.base()}}
#[derive(Clone,Debug)]
pub struct ExportSettings{pub export_animation:bool,pub incremental_frames:i32,
 pub meters_per_unit:f32,pub root_prim_path:String,pub triangulate_meshes:bool,
 pub usdz_downscale_custom_size:i32}
impl Default for ExportSettings{fn default()->Self{Self{export_animation:false,
 incremental_frames:1,meters_per_unit:1.0,root_prim_path:"/".into(),
 triangulate_meshes:false,usdz_downscale_custom_size:128}}}
impl ExportSettings{pub fn validate(&self)->Result<(),&'static str>{
 if self.meters_per_unit<=0.0{return Err("meters_per_unit must be positive");}
 if self.incremental_frames<1{return Err("incremental_frames must be >= 1");}
 if !prim_path_is_valid(&process_prim_path(&self.root_prim_path)){
  return Err("invalid root prim path");} Ok(())}
 /// Frame samples for animated export with incremental stepping.
 pub fn sample_frames(&self,start:i32,end:i32)->Vec<i32>{
  if !self.export_animation{return vec![start];}
  (start..=end).step_by(self.incremental_frames.max(1) as usize).collect()}}
pub fn wm_usd_export_check(p:&str)->(String,bool){
 if extension_matches(p,FILTER_GLOB){(p.to_string(),false)}else{ensure_extension(p,".usd")}}
pub const EXPORT_PANEL_SECTIONS:&[&str]=&["Objects","Geometry","Animation","Materials",
 "Particles","Lighting","World","Textures","Custom Properties"];
pub const IMPORT_PANEL_SECTIONS:&[&str]=&["Objects","Geometry","Materials","Textures","World"];
#[cfg(test)] mod tests{use super::*;
 #[test] fn prim(){assert_eq!(process_prim_path("a//b c/"),"/a/b_c");
  assert!(prim_path_is_valid("/a/b"));assert!(!prim_path_is_valid("a/b"));
  let mut o=Orientation{forward:Axis::NegZ,up:Axis::Y};
  o.forward_axis_update(Axis::Y);assert!(o.is_valid());
  assert_eq!(ExportSettings::default().sample_frames(1,5),vec![1]);}}
