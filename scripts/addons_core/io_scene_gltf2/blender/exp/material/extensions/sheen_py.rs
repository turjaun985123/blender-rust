//! KHR_materials_sheen export.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/material/extensions/sheen.py";
pub const ORIGINAL_LINES: u32 = 141;
pub const STATUS: &str = "written-partial: bpy Principled-BSDF socket/node-tree search and texture gathering omitted; factor/default logic implemented";

pub const EXTENSION:&str="KHR_materials_sheen";
pub const SOCKETS:&[&str]=&["Sheen Weight","Sheen Tint","Sheen Roughness"];
pub const POINTER_PATHS:&[(&str,&str)]=&[
 ("color","/materials/XXX/extensions/KHR_materials_sheen/sheenColorFactor"),
 ("roughness","/materials/XXX/extensions/KHR_materials_sheen/sheenRoughnessFactor")];
#[derive(Debug,Clone,PartialEq,Default)]
pub struct Sheen{pub color_factor:Option<[f64;3]>,pub roughness_factor:Option<f64>,
    pub color_texture:bool,pub roughness_texture:bool}
/// Zero sheen weight drops it; sheen color is the tint itself.
pub fn export_sheen(weight:Option<f64>,tint:Option<[f64;3]>,roughness:Option<f64>,
        color_texture:bool,roughness_texture:bool)->Option<Sheen>{
    let w=weight.unwrap_or(0.0);
    if w==0.0&&!color_texture{return None;}
    let color=tint.unwrap_or([1.0;3]);
    Some(Sheen{color_factor:if color!=[0.0;3]{Some(color)}else{None},
        roughness_factor:roughness.filter(|r|*r!=0.0),
        color_texture,roughness_texture})}
#[cfg(test)]mod tests{use super::*;
 #[test]fn weight_tint(){
  assert_eq!(export_sheen(Some(0.5),Some([1.0,0.0,0.0]),Some(0.3),false,false)
      .unwrap().color_factor,Some([1.0,0.0,0.0]));
  assert!(export_sheen(Some(0.0),None,None,false,false).is_none());}}

