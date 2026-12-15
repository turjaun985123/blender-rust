//! KHR_materials_anisotropy export.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/material/extensions/anisotropy.py";
pub const ORIGINAL_LINES: u32 = 268;
pub const STATUS: &str = "written-partial: bpy Principled-BSDF socket/node-tree search and texture gathering omitted; factor/default logic implemented";

pub const EXTENSION:&str="KHR_materials_anisotropy";
pub const SOCKETS:&[&str]=&["Anisotropic","Anisotropic Rotation","Tangent"];
pub const POINTER_PATHS:&[(&str,&str)]=&[
 ("anisotropy","/materials/XXX/extensions/KHR_materials_anisotropy/anisotropyStrength"),
 ("anisotropic_rotation","/materials/XXX/extensions/KHR_materials_anisotropy/anisotropyRotation")];
#[derive(Debug,Clone,PartialEq,Default)]
pub struct Anisotropy{pub strength:Option<f64>,pub rotation:Option<f64>,pub texture:bool}
/// Blender rotation (turns) to glTF radians, wrapped to [0, 2pi).
pub fn rotation_blender_to_gltf(turns:f64)->f64{
    let r=turns*2.0*std::f64::consts::PI;
    r.rem_euclid(2.0*std::f64::consts::PI)}
pub fn export_anisotropy(strength:Option<f64>,rotation_turns:Option<f64>,has_texture:bool)
        ->Option<Anisotropy>{
    let s=strength.unwrap_or(0.0);
    if s==0.0&&!has_texture{return None;}
    Some(Anisotropy{strength:if s!=0.0{Some(s)}else{None},
        rotation:rotation_turns.map(rotation_blender_to_gltf).filter(|r|*r!=0.0),
        texture:has_texture})}
pub fn rgb2gray(rgb:[f64;3])->f64{0.2989*rgb[0]+0.587*rgb[1]+0.114*rgb[2]}
/// Grayscale-texture anisotropy: direction (cos,sin) of rotation*2pi,
/// normalized and remapped to [0,1] for the R/G channels; B = strength.
pub fn grayscale_anisotropy_calculation(strength:&[f64],rotation:&[f64])
        ->Vec<[f64;3]>{
    strength.iter().zip(rotation).map(|(s,r)|{
        let a=r*2.0*std::f64::consts::PI;
        let (mut x,mut y)=(a.cos(),a.sin());
        let n=(x*x+y*y).sqrt(); if n>0.0{x/=n;y/=n;}
        [(x+1.0)/2.0,(y+1.0)/2.0,*s]}).collect()}
pub fn export_anisotropy_from_grayscale_textures(has_strength_tex:bool,
        has_rotation_tex:bool)->bool{has_strength_tex||has_rotation_tex}
#[cfg(test)]mod tests{use super::*;
 #[test]fn gray_and_rotation(){assert!((rgb2gray([1.0,1.0,1.0])-0.9999).abs()<1e-9);
  assert!(export_anisotropy(Some(0.0),None,false).is_none());
  let px=grayscale_anisotropy_calculation(&[0.5],&[0.0]);
  assert_eq!(px,vec![[1.0,0.5,0.5]]);}}

