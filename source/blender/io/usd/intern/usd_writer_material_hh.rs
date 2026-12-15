//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_material.hh` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_material.hh";
pub const ORIGINAL_LINES: u32 = 86;
pub const STATUS: &str = "written";


#[derive(Clone,Debug,Default)] pub struct Material{pub name:String,pub diffuse:[f32;3],pub roughness:f32,pub metallic:f32,pub use_nodes:bool}
#[derive(Clone,Debug,Default)] pub struct Image{pub name:String,pub filepath:String,pub source:String,pub packed:bool,pub dirty:bool,pub generated_tiles:bool}
#[derive(Clone,Copy,Debug,Default)] pub struct ExportParams{pub export_textures:bool,pub relative_paths:bool,pub use_original_paths:bool,pub generate_preview_surface:bool,pub generate_materialx_network:bool,pub rename_uvmaps:bool}
pub fn token_for_input(input_name:&str)->Option<&'static str>{
 Some(match input_name{
  "Base Color"|"Color"=>"diffuseColor","Emission Color"=>"emissiveColor",
  "Roughness"=>"roughness","Metallic"=>"metallic","Specular IOR Level"=>"specular",
  "Alpha"|"Transmission Weight"=>"opacity","IOR"=>"ior","Normal"=>"normal",
  "Coat Weight"=>"clearcoat","Coat Roughness"=>"clearcoatRoughness",
  "Height"=>"displacement",_=>return None})}
pub fn file_part(path:&str)->&str{path.rsplit(['/', '\\']).next().unwrap_or(path)}
pub fn dir_part(path:&str)->&str{match path.rfind(['/', '\\']){Some(i)=>&path[..i],None=>""}}
/// Asset path for a texture: textures/ subdir when exporting textures,
/// relative to the stage when requested, otherwise unchanged.
pub fn get_tex_image_asset_filepath(path:&str,stage_path:&str,params:ExportParams)->String{
 if path.is_empty(){return String::new();}
 if params.export_textures{
  let file=file_part(path);
  if params.relative_paths{return format!("./textures/{file}");}
  if stage_path.is_empty(){return path.to_string();}
  return format!("{}/textures/{}",dir_part(stage_path),file).replace('\\',"/");
 }
 if params.relative_paths{
  if stage_path.is_empty(){return path.to_string();}
  return relative_path(path,stage_path).unwrap_or_else(||path.to_string());
 }
 path.to_string()}
pub fn relative_path(path:&str,stage_path:&str)->Option<String>{
 let stage_dir=dir_part(stage_path);
 if stage_dir.is_empty(){return None;}
 let p:Vec<&str>=path.split('/').collect();
 let s:Vec<&str>=stage_dir.split('/').collect();
 let mut common=0;
 while common<p.len()&&common<s.len()&&p[common]==s[common]{common+=1;}
 let mut out=Vec::new();
 for _ in common..s.len(){out.push("..");}
 out.extend_from_slice(&p[common..]);
 Some(out.join("/"))}
#[cfg(test)] mod tests{use super::*;
 #[test] fn tokens(){assert_eq!(token_for_input("Base Color"),Some("diffuseColor"));
  assert_eq!(token_for_input("Nope"),None);}
 #[test] fn asset_paths(){let p=ExportParams{export_textures:true,relative_paths:true,..Default::default()};
  assert_eq!(get_tex_image_asset_filepath("/tex/wood.png","/scene/out.usd",p),"./textures/wood.png");
  let p2=ExportParams{relative_paths:true,..Default::default()};
  assert_eq!(get_tex_image_asset_filepath("/scene/tex/wood.png","/scene/out.usd",p2),"tex/wood.png");}}
