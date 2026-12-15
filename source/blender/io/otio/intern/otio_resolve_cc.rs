//! Rust equivalent of upstream Blender file `source/blender/io/otio/intern/otio_resolve.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/otio/intern/otio_resolve.cc";
pub const ORIGINAL_LINES: u32 = 109;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ResolveUnit{None,Percent,Degrees,SceneWidth,SceneHeight,MediaWidth,MediaHeight,FitWidth,FitHeight}
#[derive(Clone,Copy,Debug)] pub struct ResolveNumber{pub effect:&'static str,pub parameter:&'static str,pub rna_path:&'static str,pub unit:ResolveUnit}
pub fn resolve_numbers()->&'static [ResolveNumber]{&[
 ResolveNumber{effect:"Transform",parameter:"transformationZoomX",rna_path:"transform.scale_x",unit:ResolveUnit::FitWidth},
 ResolveNumber{effect:"Transform",parameter:"transformationZoomY",rna_path:"transform.scale_y",unit:ResolveUnit::FitHeight},
 ResolveNumber{effect:"Transform",parameter:"transformationPan",rna_path:"transform.offset_x",unit:ResolveUnit::SceneWidth},
 ResolveNumber{effect:"Transform",parameter:"transformationTilt",rna_path:"transform.offset_y",unit:ResolveUnit::SceneHeight},
 ResolveNumber{effect:"Transform",parameter:"transformationRotationAngle",rna_path:"transform.rotation",unit:ResolveUnit::Degrees},
 ResolveNumber{effect:"Cropping",parameter:"cropLeft",rna_path:"crop.min_x",unit:ResolveUnit::MediaWidth},
 ResolveNumber{effect:"Cropping",parameter:"cropRight",rna_path:"crop.max_x",unit:ResolveUnit::MediaWidth},
 ResolveNumber{effect:"Cropping",parameter:"cropBottom",rna_path:"crop.min_y",unit:ResolveUnit::MediaHeight},
 ResolveNumber{effect:"Cropping",parameter:"cropTop",rna_path:"crop.max_y",unit:ResolveUnit::MediaHeight},
 ResolveNumber{effect:"Composite",parameter:"opacity",rna_path:"blend_alpha",unit:ResolveUnit::Percent},
 ResolveNumber{effect:"Fairlight Clip Pan",parameter:"pan",rna_path:"pan",unit:ResolveUnit::Percent},
 ResolveNumber{effect:"Edge Wipe",parameter:"angle",rna_path:"angle",unit:ResolveUnit::Degrees}]}
#[derive(Clone,Copy,Debug)] pub struct ResolveUnits{pub scene_size:[f32;2],pub media_size:[f32;2],pub fit_scale:[f32;2]}
impl ResolveUnits{
 pub fn new(scene_size:[f32;2],media_size:Option<[f32;2]>)->Self{
  Self{scene_size,media_size:media_size.filter(|m|m[0]>0.0).unwrap_or(scene_size),fit_scale:[1.0,1.0]}}
 pub fn to_blender(&self,unit:ResolveUnit)->f64{match unit{
  ResolveUnit::None=>1.0,ResolveUnit::Percent=>0.01,
  ResolveUnit::Degrees=>std::f64::consts::PI/180.0,
  ResolveUnit::SceneWidth=>self.scene_size[0] as f64,ResolveUnit::SceneHeight=>self.scene_size[1] as f64,
  ResolveUnit::MediaWidth=>self.media_size[0] as f64,ResolveUnit::MediaHeight=>self.media_size[1] as f64,
  ResolveUnit::FitWidth=>self.fit_scale[0] as f64,ResolveUnit::FitHeight=>self.fit_scale[1] as f64}}
 pub fn anchor_to_origin(&self)->[f32;2]{
  [self.scene_size[1]/(self.media_size[0]*self.fit_scale[0]),
   self.scene_size[1]/(self.media_size[1]*self.fit_scale[1])]}}
pub const COMPOSITE_MODE_BLEND_TYPES:&[Option<&str>]=&[
 Some("ALPHA_OVER"),Some("ADD"),Some("SUBTRACT"),Some("DIFFERENCE"),Some("MULTIPLY"),Some("SCREEN"),
 Some("OVERLAY"),Some("HARD_LIGHT"),Some("SOFT_LIGHT"),Some("DARKEN"),Some("LIGHTEN"),Some("DODGE"),
 Some("BURN"),Some("EXCLUSION"),Some("HUE"),Some("SATURATION"),Some("COLOR"),Some("VALUE"),
 None,Some("ADD"),Some("LINEAR_BURN"),Some("LINEAR_LIGHT"),Some("VIVID_LIGHT"),Some("PIN_LIGHT")];
pub fn resolve_blend_type(composite_mode:i64)->Option<&'static str>{
 if composite_mode<0{return None;}
 COMPOSITE_MODE_BLEND_TYPES.get(composite_mode as usize).copied().flatten()}
pub fn resolve_composite_mode(blend_type:&str)->Option<i64>{
 COMPOSITE_MODE_BLEND_TYPES.iter().position(|t|*t==Some(blend_type)).map(|i|i as i64)}
pub type AnyDictionary=std::collections::BTreeMap<String,String>;
pub fn ensure_dictionary<'a>(parent:&'a mut std::collections::BTreeMap<String,AnyDictionary>,key:&str)->&'a mut AnyDictionary{
 parent.entry(key.to_string()).or_default()}

#[cfg(test)] mod tests{use super::*;#[test] fn units_and_blend(){
 let u=ResolveUnits::new([1920.0,1080.0],None);
 assert_eq!(u.to_blender(ResolveUnit::Percent),0.01);
 assert_eq!(u.to_blender(ResolveUnit::SceneWidth),1920.0);
 assert_eq!(resolve_blend_type(0),Some("ALPHA_OVER"));
 assert_eq!(resolve_blend_type(18),None);
 assert_eq!(resolve_composite_mode("MULTIPLY"),Some(4));
 assert_eq!(resolve_composite_mode("NOPE"),None);}}
