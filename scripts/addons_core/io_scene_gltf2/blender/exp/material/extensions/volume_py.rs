//! KHR_materials_volume export.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/material/extensions/volume.py";
pub const ORIGINAL_LINES: u32 = 123;
pub const STATUS: &str = "written-partial: bpy Principled-BSDF socket/node-tree search and texture gathering omitted; factor/default logic implemented";

pub const EXTENSION:&str="KHR_materials_volume";
pub const SOCKETS:&[&str]=&["Thickness","Density","Color"];
pub const POINTER_PATHS:&[(&str,&str)]=&[
 ("thickness","/materials/XXX/extensions/KHR_materials_volume/thicknessFactor"),
 ("attenuation_distance","/materials/XXX/extensions/KHR_materials_volume/attenuationDistance"),
 ("attenuation_color","/materials/XXX/extensions/KHR_materials_volume/attenuationColor")];
#[derive(Debug,Clone,PartialEq,Default)]
pub struct Volume{pub thickness_factor:Option<f64>,pub attenuation_distance:Option<f64>,
    pub attenuation_color:Option<[f64;3]>,pub thickness_texture:bool}
/// Attenuation distance derives from density (1/density); zero
/// thickness with no texture and no attenuation drops the extension.
pub fn export_volume(thickness:Option<f64>,density:Option<f64>,
        color:Option<[f64;3]>,thickness_texture:bool)->Option<Volume>{
    let t=thickness.unwrap_or(0.0);
    let distance=density.filter(|d|*d>0.0).map(|d|1.0/d);
    if t==0.0&&!thickness_texture&&distance.is_none(){return None;}
    Some(Volume{thickness_factor:if t!=0.0{Some(t)}else{None},
        attenuation_distance:distance,
        attenuation_color:color.filter(|c|*c!=[1.0;3]),
        thickness_texture})}
#[cfg(test)]mod tests{use super::*;
 #[test]fn density_distance(){
  assert_eq!(export_volume(Some(1.0),Some(2.0),None,false).unwrap()
      .attenuation_distance,Some(0.5));
  assert!(export_volume(Some(0.0),None,None,false).is_none());}}

