//! Rust equivalent of upstream `source/blender/io/wavefront_obj/exporter/obj_export_mtl.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/exporter/obj_export_mtl.cc";
pub const ORIGINAL_LINES: u32 = 520;
pub const STATUS: &str = "written-partial: shader node-tree traversal and image filepath resolution omitted; BSDF-to-MTL property conversion implemented";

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
pub struct BsdfInputs{pub base_color:Vec3,pub roughness:f32,pub metallic:f32,pub specular:f32,pub ior:f32,
 pub alpha:f32,pub emission_color:Vec3,pub emission_strength:f32,pub sheen:f32,pub coat:f32,
 pub coat_roughness:f32,pub aniso:f32,pub aniso_rot:f32,pub transmission:f32}
impl Default for BsdfInputs{fn default()->Self{Self{base_color:[0.8;3],roughness:0.5,metallic:0.,specular:0.5,ior:1.5,
 alpha:1.,emission_color:[0.;3],emission_strength:0.,sheen:-1.,coat:-1.,coat_roughness:-1.,aniso:-1.,aniso_rot:-1.,transmission:-1.}}}
pub fn illum_mode(specular:f32,metallic:f32,alpha:f32)->i32{
 let transparent=alpha!=1.0;
 if specular==0.{1}else if metallic>0.{if transparent{6}else{3}}else if transparent{9}else{2}}
pub fn spec_exponent_from_roughness(roughness:f32)->f32{let s=1.0-roughness;s*s*1000.0}
pub fn mtlmaterial_from_bsdf(name:&str,b:&BsdfInputs)->MtlMaterial{
 let mut m=MtlMaterial{name:name.replace(' ',"_"),..Default::default()};
 m.spec_exponent=spec_exponent_from_roughness(b.roughness);
 m.ambient_color=if b.metallic!=0.{[b.metallic;3]}else{[1.;3]};
 m.color=b.base_color;m.spec_color=[b.specular;3];
 m.emission_color=[b.emission_color[0]*b.emission_strength,b.emission_color[1]*b.emission_strength,b.emission_color[2]*b.emission_strength];
 m.ior=b.ior;m.alpha=b.alpha;m.illum_mode=illum_mode(b.specular,b.metallic,b.alpha);
 m.roughness=b.roughness;m.metallic=b.metallic;m.sheen=b.sheen;
 m.cc_thickness=if b.coat>=0.{b.coat*4.0}else{b.coat};m.cc_roughness=b.coat_roughness;
 m.aniso=b.aniso;m.aniso_rot=b.aniso_rot;m.transmit_color=[b.transmission;3];m}
/// Non-Principled shader fallback defaults.
pub fn mtlmaterial_from_generic_shader(name:&str,color:Vec3,roughness:f32)->MtlMaterial{
 let mut m=MtlMaterial{name:name.replace(' ',"_"),..Default::default()};
 m.ambient_color=[1.;3];m.color=color;m.spec_color=[0.;3];m.emission_color=[0.;3];
 m.metallic=0.;m.alpha=1.;m.ior=1.;m.roughness=roughness;m.illum_mode=1;m}
/// Socket name a texture map type connects to on a Principled BSDF.
pub fn tex_map_socket_id(key:usize)->Option<&'static str>{
 ["Base Color","Metallic","Specular IOR Level","Roughness","Roughness","Sheen Weight","Metallic","Emission Color","Alpha","Normal"].get(key).copied()}
#[cfg(test)]mod tests{use super::*;
#[test]fn illum(){assert_eq!(illum_mode(0.,0.,1.),1);assert_eq!(illum_mode(0.5,1.,1.),3);assert_eq!(illum_mode(0.5,1.,0.5),6);assert_eq!(illum_mode(0.5,0.,0.5),9);assert_eq!(illum_mode(0.5,0.,1.),2);}
#[test]fn exponent(){assert_eq!(spec_exponent_from_roughness(0.),1000.);assert_eq!(spec_exponent_from_roughness(1.),0.);}
#[test]fn name_spaces(){assert_eq!(mtlmaterial_from_bsdf("My Mat",&BsdfInputs::default()).name,"My_Mat");}
}
