//! Emissive factor/texture and KHR_materials_emissive_strength.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/material/extensions/emission.py";
pub const ORIGINAL_LINES: u32 = 117;
pub const STATUS: &str = "written-partial: bpy Principled-BSDF socket/node-tree search and texture gathering omitted; factor/default logic implemented";

pub const EXTENSION:&str="KHR_materials_emissive_strength";
pub const SOCKETS:&[&str]=&["Emission Color","Emission Strength","Emissive","Strength"];
pub const POINTER_PATHS:&[(&str,&str)]=&[
 ("emissive","/materials/XXX/emissiveFactor"),
 ("strength","/materials/XXX/extensions/KHR_materials_emissive_strength/emissiveStrength")];
/// Factor times strength; linked texture with no factor defaults to
/// white; an all-zero result is omitted.
pub fn export_emission_factor(factor:Option<[f64;3]>,strength:Option<f64>,
        texture_linked:bool)->Option<[f64;3]>{
    let mut f=factor.unwrap_or(if texture_linked{[1.0;3]}else{[0.0;3]});
    if let Some(s)=strength{for v in f.iter_mut(){*v*=s;}}
    if f==[0.0;3]{None}else{Some(f)}}
pub fn export_emission_texture(has_image:bool)->bool{has_image}
/// Strength extension carries max(component) when any exceeds 1; it is
/// still emitted (empty) so animated strength has a home.
pub fn export_emission_strength_extension(factor:Option<[f64;3]>)->Option<f64>{
    let f=factor?;
    let m=f.iter().copied().fold(f64::NEG_INFINITY,f64::max);
    if m>1.0{Some(m)}else{None}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn factor_math(){
  assert_eq!(export_emission_factor(None,Some(2.0),true),Some([2.0;3]));
  assert_eq!(export_emission_factor(Some([0.0;3]),None,false),None);
  assert_eq!(export_emission_strength_extension(Some([0.5,2.0,1.0])),Some(2.0));}}

