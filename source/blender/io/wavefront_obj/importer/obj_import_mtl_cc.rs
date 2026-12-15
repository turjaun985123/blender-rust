//! Rust equivalent of upstream `source/blender/io/wavefront_obj/importer/obj_import_mtl.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/importer/obj_import_mtl.cc";
pub const ORIGINAL_LINES: u32 = 440;
pub const STATUS: &str = "written-partial: shader node creation and image loading omitted; MTL-to-BSDF conversion implemented";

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

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct IllumFlags{pub highlight:bool,pub reflection:bool,pub glass:bool,pub transparency:bool}
pub fn illum_flags(illum:i32)->IllumFlags{match illum{
 0|1=>IllumFlags::default(),
 2=>IllumFlags{highlight:true,..Default::default()},
 3|5=>IllumFlags{reflection:true,..Default::default()},
 4=>IllumFlags{glass:true,reflection:true,transparency:true,..Default::default()},
 6|7=>IllumFlags{reflection:true,transparency:true,..Default::default()},
 8=>IllumFlags{reflection:true,..Default::default()},
 9=>IllumFlags{glass:true,transparency:true,..Default::default()},
 _=>IllumFlags::default()}}
fn avg(v:Vec3)->f32{(v[0]+v[1]+v[2])/3.}
pub fn roughness_from_spec_exponent(ns:f32,highlight:bool)->f32{
 if ns<0.{if highlight{0.}else{1.}}else{1.0-(ns.clamp(0.,1000.)/1000.).sqrt()}}
pub fn bsdf_from_mtl(m:&MtlMaterial)->BsdfInputs{
 let flags=illum_flags(m.illum_mode);
 let mut specular=avg(m.spec_color);
 if specular<0.{specular=if flags.highlight{1.}else{0.};}
 let mut roughness=roughness_from_spec_exponent(m.spec_exponent,flags.highlight);
 let mut metallic=avg(m.ambient_color);
 if flags.reflection{if metallic<0.{metallic=1.;}}else{metallic=0.;}
 let mut ior=m.ior;
 if ior<0.{if flags.transparency{ior=1.;}if flags.glass{ior=1.5;}}
 let mut alpha=m.alpha;
 if flags.transparency&&alpha<0.{alpha=1.;}
 if m.roughness>=0.{roughness=m.roughness;}
 if m.metallic>=0.{metallic=m.metallic;}
 let emission_strength=if m.texture_maps.get(7).map(|t|t.is_valid()).unwrap_or(false){1.}else{
  if m.emission_color[0]>=0.{m.emission_color.iter().copied().fold(0f32,f32::max)}else{0.}};
 BsdfInputs{
  base_color:if m.color.iter().all(|&v|v>=0.){Some(m.color)}else{None},
  roughness,metallic,specular,ior,alpha,
  emission_color:if m.emission_color.iter().all(|&v|v>=0.){Some(m.emission_color)}else{None},
  emission_strength,
  sheen:if m.sheen>=0.{Some(m.sheen)}else{None},
  coat:if m.cc_thickness>=0.{Some(m.cc_thickness/4.0)}else{None},
  coat_roughness:if m.cc_roughness>=0.{Some(m.cc_roughness)}else{None},
  transmission:{let t=avg(m.transmit_color);if t>=0.{Some(t)}else{None}}}}
/// Candidate texture paths: as written, underscores-to-spaces variant,
/// and basename inside the MTL directory.
pub fn texture_path_candidates(map:&MtlTexMap)->Vec<String>{
 let mut out=vec![map.image_path.clone()];
 let spaced=map.image_path.replace('_'," ");
 if spaced!=map.image_path{out.push(spaced);}
 if !map.mtl_dir_path.is_empty(){let base=map.image_path.rsplit(['/', '\\']).next().unwrap_or(&map.image_path);
  out.push(format!("{}/{}",map.mtl_dir_path.trim_end_matches('/'),base));}
 out}
#[cfg(test)]mod tests{use super::*;
#[test]fn roughness_inverse(){assert_eq!(roughness_from_spec_exponent(1000.,true),0.);assert_eq!(roughness_from_spec_exponent(0.,true),1.);assert_eq!(roughness_from_spec_exponent(-1.,false),1.);}
#[test]fn metallic_from_illum(){let mut m=MtlMaterial{illum_mode:3,..Default::default()};assert_eq!(bsdf_from_mtl(&m).metallic,1.);
 m.illum_mode=2;m.ambient_color=[0.5;3];assert_eq!(bsdf_from_mtl(&m).metallic,0.);}
#[test]fn pbr_overrides(){let m=MtlMaterial{illum_mode:2,spec_exponent:1000.,roughness:0.25,metallic:0.75,..Default::default()};
 let b=bsdf_from_mtl(&m);assert_eq!(b.roughness,0.25);assert_eq!(b.metallic,0.75);}
}
