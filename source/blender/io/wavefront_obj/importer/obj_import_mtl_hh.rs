//! Rust equivalent of upstream `source/blender/io/wavefront_obj/importer/obj_import_mtl.hh` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/importer/obj_import_mtl.hh";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written-partial: node-tree/material DNA replaced by BSDF input model";

pub type Vec3=[f32;3];
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MtlTexMap{pub translation:Vec3,pub scale:Vec3,pub projection_type:i32,pub image_path:String,pub mtl_dir_path:String}
impl MtlTexMap{pub fn is_valid(&self)->bool{!self.image_path.is_empty()}}
#[derive(Clone,Debug,PartialEq)]
pub struct MtlMaterial{pub name:String,pub spec_exponent:f32,pub ambient_color:Vec3,pub color:Vec3,pub spec_color:Vec3,
 pub emission_color:Vec3,pub ior:f32,pub alpha:f32,pub transmit_color:Vec3,pub roughness:f32,pub metallic:f32,
 pub sheen:f32,pub cc_thickness:f32,pub cc_roughness:f32,pub aniso:f32,pub aniso_rot:f32,pub illum_mode:i32,
 pub texture_maps:Vec<MtlTexMap>,pub normal_strength:f32}
impl Default for MtlMaterial{fn default()->Self{Self{name:String::new(),spec_exponent:-1.,ambient_color:[-1.;3],color:[-1.;3],
 spec_color:[-1.;3],emission_color:[-1.;3],ior:-1.,alpha:-1.,transmit_color:[-1.;3],roughness:-1.,metallic:-1.,
 sheen:-1.,cc_thickness:-1.,cc_roughness:-1.,aniso:-1.,aniso_rot:-1.,illum_mode:-1,
 texture_maps:vec![MtlTexMap{translation:[0.;3],scale:[1.;3],projection_type:0,image_path:String::new(),mtl_dir_path:String::new()};10],normal_strength:-1.}}}
#[derive(Clone,Debug,PartialEq)]
pub struct BsdfInputs{pub base_color:Option<Vec3>,pub roughness:f32,pub metallic:f32,pub specular:f32,
 pub ior:f32,pub alpha:f32,pub emission_color:Option<Vec3>,pub emission_strength:f32,
 pub sheen:Option<f32>,pub coat:Option<f32>,pub coat_roughness:Option<f32>,pub transmission:Option<f32>}

#[cfg(test)]mod tests{use super::*;#[test]fn defaults(){assert_eq!(MtlMaterial::default().illum_mode,-1);}}
