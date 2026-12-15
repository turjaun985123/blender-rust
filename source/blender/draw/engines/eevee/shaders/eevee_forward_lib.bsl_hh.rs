//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_forward_lib.bsl.hh";
pub const ORIGINAL_LINES: u32 = 197;
pub const STATUS: &str = "written-partial: light/probe iteration and closure evaluation delegated to stand-ins; planar probe blend and reflection roughness fade mirrored";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "forward lighting evaluation library: per-closure direct light, planar/sphere probe indirect with roughness blend, transmission and volume terms accumulated into radiance/transmittance";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ForwardClosureKind{Diffuse,Reflection,Refraction,Translucent,Sheen,Subsurface,Emission}
#[derive(Clone,Copy,Debug)]
pub struct ShadingData{pub point:Vec3,pub normal:Vec3,pub view_dir:Vec3,pub thickness:f32}
#[derive(Clone,Copy,Debug)]
pub struct ForwardClosure{pub kind:ForwardClosureKind,pub color:Vec3,pub roughness:f32,
 pub metallic:f32,pub weight:f32}
#[derive(Clone,Copy,Debug)]
pub struct ForwardLight{pub direction:Vec3,pub color:Vec3,pub shadow:f32}
#[derive(Clone,Copy,Debug,Default)]
pub struct ForwardResult{pub radiance:Vec3,pub transmittance:Vec3}
/// Planar probe blend factor: sharp reflections use the planar probe,
/// rough ones fall back to sphere probes (saturate(1 - 10*roughness)).
pub fn planar_blend(roughness:f32,planar_available:bool)->f32{
 if planar_available{saturate(1.0-roughness*10.0)}else{0.0}}
pub fn eval_direct(closure:&ForwardClosure,sd:&ShadingData,light:&ForwardLight)->Vec3{
 if closure.kind==ForwardClosureKind::Emission{return closure.color;}
 let n=norm3(sd.normal);let l=norm3(light.direction);
 let ndl=saturate(dot3(n,l));
 let wrap=if closure.kind==ForwardClosureKind::Translucent||closure.kind==ForwardClosureKind::Subsurface{
   saturate((dot3(n,l)+0.5)/1.5)}else{ndl};
 let diffuse=scale3(closure.color,wrap*(1.0-closure.metallic)/std::f32::consts::PI);
 let h=norm3(add3(l,norm3(sd.view_dir)));
 let spec_pow=(2.0/(closure.roughness*closure.roughness).max(1e-4)-2.0).clamp(1.0,4096.0);
 let spec=scale3(mix3([0.04;3],closure.color,closure.metallic),
   saturate(dot3(n,h)).powf(spec_pow)*ndl);
 let li=scale3(light.color,light.shadow.clamp(0.0,1.0));
 [(diffuse[0]+spec[0])*li[0],(diffuse[1]+spec[1])*li[1],(diffuse[2]+spec[2])*li[2]]}
/// Indirect: diffuse/subsurface from irradiance, reflection from probe
/// radiance blended planar-vs-sphere, refraction tinted by thickness.
pub fn eval_indirect(closure:&ForwardClosure,sd:&ShadingData,irradiance:Vec3,
                     sphere_radiance:Vec3,planar_radiance:Vec3,planar_available:bool)->Vec3{
 match closure.kind{
  ForwardClosureKind::Diffuse|ForwardClosureKind::Subsurface|ForwardClosureKind::Sheen=>
   [closure.color[0]*irradiance[0],closure.color[1]*irradiance[1],closure.color[2]*irradiance[2]],
  ForwardClosureKind::Reflection=>{
   let t=planar_blend(closure.roughness,planar_available);
   let probe=mix3(sphere_radiance,planar_radiance,t);
   [closure.color[0]*probe[0],closure.color[1]*probe[1],closure.color[2]*probe[2]]}
  ForwardClosureKind::Refraction|ForwardClosureKind::Translucent=>{
   let absorb=(-sd.thickness.max(0.0)).exp();
   scale3([closure.color[0]*sphere_radiance[0],closure.color[1]*sphere_radiance[1],
     closure.color[2]*sphere_radiance[2]],absorb)}
  ForwardClosureKind::Emission=>closure.color}}
pub fn forward_lighting_eval(closures:&[ForwardClosure],sd:&ShadingData,
  lights:&[ForwardLight],irradiance:Vec3,sphere_radiance:Vec3,
  planar_radiance:Vec3,planar_available:bool)->ForwardResult{
 let mut result=ForwardResult{radiance:[0.0;3],transmittance:[1.0;3]};
 for closure in closures{
  let mut sum=eval_indirect(closure,sd,irradiance,sphere_radiance,planar_radiance,planar_available);
  for light in lights{sum=add3(sum,eval_direct(closure,sd,light));}
  result.radiance=add3(result.radiance,scale3(sum,closure.weight));
  if matches!(closure.kind,ForwardClosureKind::Refraction|ForwardClosureKind::Translucent){
   for i in 0..3{result.transmittance[i]*=1.0-closure.weight*(1.0-closure.color[i]);}}}
 result}
#[cfg(test)] mod tests{use super::*;
 #[test] fn planar_only_sharp(){assert_eq!(planar_blend(0.0,true),1.0);
  assert_eq!(planar_blend(0.5,true),0.0);assert_eq!(planar_blend(0.0,false),0.0);}
 #[test] fn emission_unlit(){let sd=ShadingData{point:[0.0;3],normal:[0.0,0.0,1.0],
   view_dir:[0.0,0.0,1.0],thickness:0.0};
  let c=[ForwardClosure{kind:ForwardClosureKind::Emission,color:[2.0,1.0,0.0],
   roughness:0.0,metallic:0.0,weight:1.0}];
  let r=forward_lighting_eval(&c,&sd,&[],[0.0;3],[0.0;3],[0.0;3],false);
  assert!(r.radiance[0]>=2.0);}}
