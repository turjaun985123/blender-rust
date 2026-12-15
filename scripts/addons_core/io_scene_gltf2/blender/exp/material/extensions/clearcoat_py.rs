//! KHR_materials_clearcoat export.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/material/extensions/clearcoat.py";
pub const ORIGINAL_LINES: u32 = 184;
pub const STATUS: &str = "written-partial: bpy Principled-BSDF socket/node-tree search and texture gathering omitted; factor/default logic implemented";

pub const EXTENSION:&str="KHR_materials_clearcoat";
pub const BLENDER_COAT_ROUGHNESS:f64=0.03;
pub const SOCKETS:&[&str]=&["Coat Weight","Coat Roughness","Coat Normal"];
pub const POINTER_PATHS:&[(&str,&str)]=&[
 ("clearcoat","/materials/XXX/extensions/KHR_materials_clearcoat/clearcoatFactor"),
 ("clearcoat_roughness","/materials/XXX/extensions/KHR_materials_clearcoat/clearcoatRoughnessFactor")];
#[derive(Debug,Clone,PartialEq,Default)]
pub struct Clearcoat{pub factor:Option<f64>,pub roughness_factor:Option<f64>,
    pub texture:bool,pub roughness_texture:bool,pub normal_texture:bool,
    pub normal_scale:Option<f64>}
/// Texture without factor implies factor 1; roughness equal to the
/// Blender default (within 1e-5) is omitted unless textured.
pub fn export_clearcoat(factor:Option<f64>,roughness:Option<f64>,texture:bool,
        roughness_texture:bool,normal_texture:bool,normal_scale:Option<f64>)
        ->Option<Clearcoat>{
    let f=factor.unwrap_or(0.0);
    if f==0.0&&!texture&&!roughness_texture&&!normal_texture{return None;}
    let r=roughness.unwrap_or(BLENDER_COAT_ROUGHNESS);
    Some(Clearcoat{
        factor:if f!=0.0{Some(f)}else if texture{Some(1.0)}else{None},
        roughness_factor:if (r-BLENDER_COAT_ROUGHNESS).abs()>1e-5||roughness_texture{
            Some(if roughness_texture&&roughness.is_none(){1.0}else{r})}else{None},
        texture,roughness_texture,normal_texture,normal_scale})}
#[cfg(test)]mod tests{use super::*;
 #[test]fn defaults(){assert!(export_clearcoat(Some(0.0),None,false,false,false,None).is_none());
  let c=export_clearcoat(None,None,true,false,false,None).unwrap();
  assert_eq!(c.factor,Some(1.0));assert_eq!(c.roughness_factor,None);}}

