//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_depth_of_field_gather.bsl.hh";
pub const ORIGINAL_LINES: u32 = 246;
pub const STATUS: &str = "written";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "compute gather and hole-fill passes: dispatch accumulator over colour/CoC textures writing gathered colour, weight and occlusion; hole-fill re-gathers where weight is low";

pub type Vec2=[f32;2]; pub type Vec3=[f32;3]; pub type Vec4=[f32;4];
pub type IVec2=[i32;2]; pub type UVec2=[u32;2]; pub type UVec3=[u32;3];
pub fn saturate(x:f32)->f32{x.clamp(0.0,1.0)}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix3(a:Vec3,b:Vec3,t:f32)->Vec3{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t)]}
pub fn dot3(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale3(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn len3(a:Vec3)->f32{dot3(a,a).sqrt()}
pub fn norm3(a:Vec3)->Vec3{let l=len3(a);if l>1e-8{scale3(a,1.0/l)}else{[0.0,0.0,1.0]}}
pub fn clamp3(a:Vec3,lo:f32,hi:f32)->Vec3{[a[0].clamp(lo,hi),a[1].clamp(lo,hi),a[2].clamp(lo,hi)]}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Binding{pub slot:u32,pub kind:&'static str,pub name:&'static str,pub format:&'static str}
pub const fn binding(slot:u32,kind:&'static str,name:&'static str,format:&'static str)->Binding{Binding{slot,kind,name,format}}

pub const BINDINGS:&[Binding]=&[
 binding(0,"sampler2d","color_tx","float"),binding(1,"sampler2d","color_bilinear_tx","float"),
 binding(2,"sampler2d","coc_tx","float"),
 binding(2,"image_write","out_color_img","SFLOAT_16_16_16_16"),
 binding(3,"image_write","out_weight_img","SFLOAT_16"),
 binding(4,"image_write","out_occlusion_img","SFLOAT_16_16")];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum GatherLayer{Foreground,Background,Resolve,HoleFill}
#[derive(Clone,Copy,Debug)]
pub struct GatherConfig{pub layer:GatherLayer,pub fast_gather:bool,pub density_change:bool,
 pub max_radius:f32}
#[derive(Clone,Copy,Debug,Default)]
pub struct GatherOutput{pub color:Vec4,pub weight:f32,pub occlusion:Vec2}
#[derive(Clone,Copy,Debug)]
pub struct GatherSample{pub color:Vec4,pub coc:f32,pub distance:f32}
fn layer_accepts(layer:GatherLayer,coc:f32)->bool{match layer{
 GatherLayer::Foreground=>coc<0.0,GatherLayer::Background=>coc>0.0,
 GatherLayer::Resolve|GatherLayer::HoleFill=>true}}
/// CPU gather over an explicit sample list (ring placement lives in the
/// accumulator module; here the layer/weight/resolve policy is mirrored).
pub fn gather(config:&GatherConfig,samples:&[GatherSample])->GatherOutput{
 let (mut color,mut wsum,mut occ)=([0.0;4],0.0f32,0.0f32);
 for s in samples{
  if !layer_accepts(config.layer,s.coc){continue;}
  if s.distance>config.max_radius+s.coc.abs(){continue;}
  let overlap=saturate((s.coc.abs()+0.5-s.distance)/2.0+0.5);
  let w=overlap/(s.coc.abs().max(1.0).powi(2));
  for i in 0..4{color[i]+=s.color[i]*w;}
  wsum+=w;occ+=overlap*w;}
 if wsum>1e-8{for i in 0..4{color[i]/=wsum;}}
 GatherOutput{color,weight:wsum,occlusion:[if wsum>1e-8{occ/wsum}else{0.0},wsum]}}
/// Hole fill only runs where the main gather left (near) no weight.
pub fn hole_fill_needed(weight:f32)->bool{weight<1e-4}
pub fn hole_fill(config:&GatherConfig,samples:&[GatherSample],existing:GatherOutput)->GatherOutput{
 if hole_fill_needed(existing.weight){
  let mut cfg=*config;cfg.layer=GatherLayer::HoleFill;gather(&cfg,samples)}
 else{existing}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn foreground_only(){let cfg=GatherConfig{layer:GatherLayer::Foreground,
   fast_gather:false,density_change:false,max_radius:16.0};
  let s=[GatherSample{color:[1.0,0.0,0.0,1.0],coc:-8.0,distance:0.0},
         GatherSample{color:[0.0,1.0,0.0,1.0],coc:8.0,distance:0.0}];
  let o=gather(&cfg,&s);assert!(o.color[0]>0.9);assert!(o.color[1]<0.1);}
 #[test] fn hole_fill_gate(){assert!(hole_fill_needed(0.0));assert!(!hole_fill_needed(0.5));}}
