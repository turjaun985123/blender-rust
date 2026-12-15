//! FBX import operator and property table.
//! Stand-ins replace DNA/WM/RNA types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_fbx_ops.cc";
pub const ORIGINAL_LINES: u32 = 303;
pub const STATUS: &str = "written-partial: FBX import backend, file-select UI, panel layout";

pub mod opflag{pub const UNDO:u32=1<<0;pub const PRESET:u32=1<<1;}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum IoAxis{NegX,NegY,NegZ,X,Y,Z}
impl IoAxis{pub fn identifier(&self)->&'static str{match self{
 Self::NegX=>"-X",Self::NegY=>"-Y",Self::NegZ=>"-Z",Self::X=>"X",Self::Y=>"Y",Self::Z=>"Z"}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum VertexColorMode{Srgb,Linear}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum MtlNameCollisionMode{MakeUnique,ReferenceExisting}
#[derive(Clone,Debug,PartialEq)] pub struct PropDef{pub id:&'static str,pub label:&'static str,
 pub kind:&'static str,pub default_bool:bool,pub default_float:f32,pub hidden:bool}
const fn pb(id:&'static str,label:&'static str,d:bool)->PropDef{
 PropDef{id,label,kind:"bool",default_bool:d,default_float:0.0,hidden:false}}
#[derive(Clone,Debug)] pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub flag:u32,pub poll:&'static str,pub invoke:&'static str,
 pub props:Vec<PropDef>}
pub fn fbx_import_operator()->OperatorDef{OperatorDef{
 idname:"WM_OT_fbx_import",name:"Import FBX",
 description:"Import FBX file into current scene",
 flag:opflag::UNDO|opflag::PRESET,poll:"WM_operator_winactive",
 invoke:"filesel_drop_import_invoke",props:vec![
  PropDef{id:"global_scale",label:"Scale",kind:"float",default_bool:false,default_float:1.0,hidden:false},
  pb("bake_space_transform","Bake Space Transform",false),
  pb("use_manual_orientation","Manual Orientation",false),
  PropDef{id:"forward_axis",label:"Forward Axis",kind:"enum:IO_AXIS_NEGATIVE_Z",default_bool:false,default_float:0.0,hidden:false},
  PropDef{id:"up_axis",label:"Up Axis",kind:"enum:IO_AXIS_Y",default_bool:false,default_float:0.0,hidden:false},
  PropDef{id:"mtl_name_collision_mode",label:"Material Name Collision",kind:"enum:MakeUnique",default_bool:false,default_float:0.0,hidden:false},
  PropDef{id:"import_colors",label:"Vertex Colors",kind:"enum:sRGB",default_bool:false,default_float:0.0,hidden:false},
  pb("use_custom_normals","Custom Normals",true),
  pb("use_custom_props","Custom Properties",true),
  pb("use_custom_props_enum_as_string","Enum as String",true),
  pb("import_subdivision","Import Subdivision",false),
  pb("ignore_leaf_bones","Ignore Leaf Bones",false),
  pb("auto_bone_orientation","Automatic Bone Orientation",true),
  pb("validate_meshes","Validate Meshes",true),
  pb("use_anim","Animation",true),
  PropDef{id:"anim_offset",label:"Animation Offset",kind:"float",default_bool:false,default_float:1.0,hidden:false},
  PropDef{id:"filter_glob",label:"Extension Filter",kind:"string:*.fbx",default_bool:false,default_float:0.0,hidden:true},
 ]}}
#[derive(Clone,Debug)] pub struct FbxImportParams{pub paths:Vec<String>,pub global_scale:f32,
 pub bake_space_transform:bool,pub use_manual_orientation:bool,
 pub forward_axis:IoAxis,pub up_axis:IoAxis,pub use_custom_normals:bool,
 pub use_custom_props:bool,pub props_enum_as_string:bool,pub ignore_leaf_bones:bool,
 pub auto_bone_orientation:bool,pub import_subdivision:bool,pub validate_meshes:bool,
 pub use_anim:bool,pub anim_offset:f32,pub vertex_colors:VertexColorMode,
 pub mtl_name_collision_mode:MtlNameCollisionMode}
impl Default for FbxImportParams{fn default()->Self{Self{paths:Vec::new(),global_scale:1.0,
 bake_space_transform:false,use_manual_orientation:false,forward_axis:IoAxis::NegZ,
 up_axis:IoAxis::Y,use_custom_normals:true,use_custom_props:true,props_enum_as_string:true,
 ignore_leaf_bones:false,auto_bone_orientation:true,import_subdivision:false,
 validate_meshes:true,use_anim:true,anim_offset:1.0,vertex_colors:VertexColorMode::Srgb,
 mtl_name_collision_mode:MtlNameCollisionMode::MakeUnique}}}
impl FbxImportParams{
 pub fn validate(&self)->Result<(),String>{
  if self.paths.is_empty(){return Err("No filepath given".into());}
  if self.paths.iter().any(|p|!p.to_lowercase().ends_with(".fbx")){
   return Err("Only .fbx files are supported".into());}
  if self.global_scale<=0.0{return Err("Scale must be positive".into());}
  if self.use_manual_orientation&&self.forward_axis==self.up_axis{
   return Err("Forward and up axes must differ".into());}
  Ok(())}
 /// wm_fbx_import_check: dependent props only meaningful with parents on.
 pub fn check(&self)->Vec<&'static str>{
  let mut inactive=Vec::new();
  if !self.use_custom_props{inactive.push("use_custom_props_enum_as_string");}
  if !self.use_manual_orientation{inactive.push("forward_axis");inactive.push("up_axis");}
  if !self.use_anim{inactive.push("anim_offset");}
  inactive}}
/// Panel layout order (ui_fbx_import_settings).
pub const FBX_PANEL:&[&str]=&["global_scale","bake_space_transform","use_custom_props",
 "use_custom_props_enum_as_string","use_manual_orientation","forward_axis","up_axis",
 "use_custom_normals","import_subdivision","import_colors","validate_meshes",
 "mtl_name_collision_mode","use_anim","anim_offset","auto_bone_orientation","ignore_leaf_bones"];
#[derive(Clone,Debug)] pub struct FileHandler{pub extensions:&'static str,pub import_operator:&'static str}
pub fn fbx_file_handler_add()->FileHandler{FileHandler{
 extensions:".fbx",import_operator:"WM_OT_fbx_import"}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let p=FbxImportParams::default();
  assert_eq!(p.forward_axis,IoAxis::NegZ);assert_eq!(p.up_axis,IoAxis::Y);
  assert!(p.use_anim&&p.validate_meshes);}
 #[test] fn validate_and_check(){let mut p=FbxImportParams::default();
  assert!(p.validate().is_err());p.paths=vec!["a.fbx".into()];assert!(p.validate().is_ok());
  p.use_anim=false;assert!(p.check().contains(&"anim_offset"));}
 #[test] fn operator_table(){let op=fbx_import_operator();
  assert_eq!(op.idname,"WM_OT_fbx_import");assert_eq!(op.props.len(),17);
  assert_eq!(fbx_file_handler_add().extensions,".fbx");}}
