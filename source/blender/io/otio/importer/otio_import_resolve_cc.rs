//! Rust equivalent of upstream Blender file `source/blender/io/otio/importer/otio_import_resolve.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/otio/importer/otio_import_resolve.cc";
pub const ORIGINAL_LINES: u32 = 374;
pub const STATUS: &str = "written-partial: Resolve metadata records instead of OTIO objects; parameter/keyframe/fade logic real";

#[derive(Clone,Debug,Default)] pub struct Parameter{pub effect:String,pub id:String,pub value:f64,pub keyframes:Vec<(f64,f64)>}
#[derive(Clone,Debug,Default)] pub struct ClipInfo{pub name:String,pub generator_kind:Option<String>,
 pub parameters:Vec<Parameter>,pub metadata:Vec<(String,String)>,pub fade_in:f64,pub fade_out:f64}
pub fn find_parameter<'a>(clip:&'a ClipInfo,effect:&str,id:&str)->Option<&'a Parameter>{
 clip.parameters.iter().find(|p|p.effect==effect&&p.id==id)}
pub fn parameter_value(clip:&ClipInfo,effect:&str,id:&str,default:f64)->f64{
 find_parameter(clip,effect,id).map(|p|p.value).unwrap_or(default)}
pub fn value_at(p:&Parameter,frame:f64)->f64{
 if p.keyframes.is_empty(){return p.value;}
 let mut keys=p.keyframes.clone();keys.sort_by(|a,b|a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
 if frame<=keys[0].0{return keys[0].1;}
 for w in keys.windows(2){if frame<=w[1].0{
   let t=(frame-w[0].0)/(w[1].0-w[0].0).max(1e-9);return w[0].1+(w[1].1-w[0].1)*t;}}
 keys.last().unwrap().1}
pub fn animated_number(p:&Parameter)->bool{!p.keyframes.is_empty()}
pub fn add_fades(clip:&mut ClipInfo)->(f64,f64){
 clip.fade_in=parameter_value(clip,"Fairlight Clip Volume and Fades","faderIn",0.0).max(0.0);
 clip.fade_out=parameter_value(clip,"Fairlight Clip Volume and Fades","faderOut",0.0).max(0.0);
 (clip.fade_in,clip.fade_out)}
pub fn copy_number(from:&ClipInfo,to:&mut Vec<(String,f64)>,effect:&str,id:&str,rna_path:&str){
 if let Some(p)=find_parameter(from,effect,id){to.push((rna_path.into(),p.value));}}
pub fn resolve_generator_type(kind:&str)->Option<&'static str>{match kind{
 "Solid Color"|"kdenlive:SolidColor"=>Some("Color"),"Text"|"Rich Text"=>Some("Text"),
 "Adjustment"=>Some("Adjustment"),_=>None}}
pub fn resolve_is_adjustment_clip(clip:&ClipInfo)->bool{
 clip.generator_kind.as_deref()==Some("Adjustment")
  ||clip.metadata.iter().any(|(k,v)|k=="Type"&&v=="Adjustment")}
pub fn resolve_transition_type(effect_name:&str)->Option<&'static str>{match effect_name{
 "Cross Dissolve"|"Dissolve"=>Some("Cross"),"Edge Wipe"=>Some("Wipe"),_=>None}}
pub fn resolve_fit_method(fit:&str)->Option<&'static str>{match fit{
 "Fill"=>Some("Fill"),"Fit"=>Some("Fit"),"Stretch"=>Some("Stretch"),_=>None}}
pub fn resolve_track_locked(metadata:&[(String,String)])->bool{
 metadata.iter().any(|(k,v)|k=="Locked"&&(v=="true"||v=="1"))}
pub fn resolve_connect_strips(strips:&[(String,Option<i64>)])->Vec<(String,i64)>{
 strips.iter().filter_map(|(name,group)|group.map(|g|(name.clone(),g))).collect()}
pub fn resolve_strip_properties(clip:&ClipInfo)->Vec<(String,String)>{
 let mut out=clip.metadata.clone();
 if let Some(kind)=&clip.generator_kind{out.push(("generator_kind".into(),kind.clone()));}
 out}
#[cfg(test)] mod tests{use super::*;#[test] fn resolve_import(){
 let mut clip=ClipInfo{parameters:vec![
   Parameter{effect:"E".into(),id:"opacity".into(),value:0.0,keyframes:vec![(0.0,0.0),(10.0,100.0)]},
   Parameter{effect:"Fairlight Clip Volume and Fades".into(),id:"faderIn".into(),value:12.0,keyframes:vec![]}],
  ..Default::default()};
 assert_eq!(value_at(&clip.parameters[0],5.0),50.0);
 assert_eq!(add_fades(&mut clip),(12.0,0.0));
 assert_eq!(resolve_generator_type("Solid Color"),Some("Color"));}}
