//! KHR_materials_specular export.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/material/extensions/specular.py";
pub const ORIGINAL_LINES: u32 = 153;
pub const STATUS: &str = "written-partial: bpy Principled-BSDF socket/node-tree search and texture gathering omitted; factor/default logic implemented";

pub const EXTENSION:&str="KHR_materials_specular";
pub const SOCKETS:&[&str]=&["Specular IOR Level","Specular Tint"];
pub const POINTER_PATHS:&[(&str,&str)]=&[
 ("factor","/materials/XXX/extensions/KHR_materials_specular/specularFactor"),
 ("color","/materials/XXX/extensions/KHR_materials_specular/specularColorFactor")];
#[derive(Debug,Clone,PartialEq,Default)]
pub struct Specular{pub factor:Option<f64>,pub color_factor:Option<[f64;3]>,
    pub texture:bool,pub color_texture:bool}
/// Blender Specular IOR Level 0.5 maps to glTF factor 1 (level * 2);
/// defaults (factor 1, white color) are omitted.
pub fn export_specular(ior_level:Option<f64>,tint:Option<[f64;3]>,
        texture:bool,color_texture:bool)->Option<Specular>{
    let factor=ior_level.map(|l|l*2.0);
    let color=tint;
    let non_default=factor.map(|f|(f-1.0).abs()>1e-9).unwrap_or(false)
        ||color.map(|c|c!=[1.0;3]).unwrap_or(false);
    if !non_default&&!texture&&!color_texture{return None;}
    Some(Specular{factor:factor.filter(|f|(f-1.0).abs()>1e-9),
        color_factor:color.filter(|c|*c!=[1.0;3]),texture,color_texture})}
#[cfg(test)]mod tests{use super::*;
 #[test]fn level_mapping(){
  assert!(export_specular(Some(0.5),Some([1.0;3]),false,false).is_none());
  assert_eq!(export_specular(Some(0.25),None,false,false).unwrap().factor,Some(0.5));}}

