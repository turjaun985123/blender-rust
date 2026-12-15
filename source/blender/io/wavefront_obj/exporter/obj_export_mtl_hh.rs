//! Rust equivalent of upstream `source/blender/io/wavefront_obj/exporter/obj_export_mtl.hh` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/exporter/obj_export_mtl.hh";
pub const ORIGINAL_LINES: u32 = 91;
pub const STATUS: &str = "written";

pub type Vec3=[f32;3];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]
pub enum MtlTexMapType{Color=0,Metallic,Specular,SpecularExponent,Roughness,Sheen,Reflection,Emission,Alpha,Normal,Count}
pub const SHD_PROJ_FLAT:i32=0; pub const SHD_PROJ_SPHERE:i32=2;
#[derive(Clone,Debug,PartialEq)]
pub struct MtlTexMap{pub translation:Vec3,pub scale:Vec3,pub projection_type:i32,pub image_path:String,pub mtl_dir_path:String}
impl Default for MtlTexMap{fn default()->Self{Self{translation:[0.;3],scale:[1.;3],projection_type:SHD_PROJ_FLAT,image_path:String::new(),mtl_dir_path:String::new()}}}
impl MtlTexMap{pub fn is_valid(&self)->bool{!self.image_path.is_empty()}}
/// Material data for/from an `.mtl` file; negative fields mean unset.
#[derive(Clone,Debug,PartialEq)]
pub struct MtlMaterial{
 pub name:String,pub spec_exponent:f32,pub ambient_color:Vec3,pub color:Vec3,pub spec_color:Vec3,
 pub emission_color:Vec3,pub ior:f32,pub alpha:f32,pub transmit_color:Vec3,pub roughness:f32,
 pub metallic:f32,pub sheen:f32,pub cc_thickness:f32,pub cc_roughness:f32,pub aniso:f32,
 pub aniso_rot:f32,pub illum_mode:i32,pub texture_maps:Vec<MtlTexMap>,pub normal_strength:f32}
impl Default for MtlMaterial{fn default()->Self{Self{
 name:String::new(),spec_exponent:-1.,ambient_color:[-1.;3],color:[-1.;3],spec_color:[-1.;3],
 emission_color:[-1.;3],ior:-1.,alpha:-1.,transmit_color:[-1.;3],roughness:-1.,metallic:-1.,
 sheen:-1.,cc_thickness:-1.,cc_roughness:-1.,aniso:-1.,aniso_rot:-1.,illum_mode:-1,
 texture_maps:vec![MtlTexMap::default();MtlTexMapType::Count as usize],normal_strength:-1.}}}
impl MtlMaterial{
 pub fn tex_map_of_type(&self,key:MtlTexMapType)->&MtlTexMap{&self.texture_maps[key as usize]}
 pub fn tex_map_of_type_mut(&mut self,key:MtlTexMapType)->&mut MtlTexMap{&mut self.texture_maps[key as usize]}
}

#[cfg(test)]mod tests{use super::*;
#[test]fn defaults_unset(){let m=MtlMaterial::default();assert_eq!(m.spec_exponent,-1.);assert_eq!(m.texture_maps.len(),10);assert!(!m.tex_map_of_type(MtlTexMapType::Color).is_valid());}
#[test]fn enum_count(){assert_eq!(MtlTexMapType::Count as i32,10);}
}
