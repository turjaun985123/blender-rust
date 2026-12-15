//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_deferred_thickness_amend.bsl.hh";
pub const ORIGINAL_LINES: u32 = 174;
pub const STATUS: &str = "written";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "fragment: for transmissive pixels, cast shadow-map depth from each light to estimate material thickness and amend the packed geometric normal/thickness in the gbuffer normal image";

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

pub const DEPTH_BIAS:f32=2.4e-7;
pub const BINDINGS:&[Binding]=&[
 binding(0,"usampler2d_array","gbuf_header_tx","uint"),
 binding(0,"image_read_write_array","gbuf_normal_img","UNORM_16_16")];
#[derive(Clone,Copy,Debug,Default)]
pub struct VertOut{pub uv:Vec2}
pub fn amend_vert(vert_id:i32)->(Vec4,VertOut){
 let v=vert_id.rem_euclid(3);let x=((v&1)<<2) as f32-1.0;let y=((v&2)<<1) as f32-1.0;
 ([x,y,0.0,1.0],VertOut{uv:[x*0.5+0.5,y*0.5+0.5]})}
#[derive(Clone,Copy,Debug)]
pub struct ShadowSample{pub is_directional:bool,pub occluder_distance:f32,pub light_distance:f32,pub valid:bool}
/// Thickness from one shadow sample: distance between the shaded point and
/// the occluder depth recorded toward the light. Directional lights use
/// orthographic depth directly; local lights scale by light distance.
pub fn thickness_from_shadow(sample:&ShadowSample)->Option<f32>{
 if !sample.valid{return None;}
 let t=if sample.is_directional{sample.occluder_distance}
       else{sample.occluder_distance*sample.light_distance.max(0.0)};
 if t>0.0{Some(t)}else{None}}
#[derive(Clone,Copy,Debug,Default)]
pub struct FromShadowEvalCtx{pub thickness_sum:f32,pub sample_count:u32,pub max_thickness:f32}
impl FromShadowEvalCtx{
 pub fn eval(&mut self,sample:&ShadowSample){
  if let Some(t)=thickness_from_shadow(sample){
   self.thickness_sum+=t;self.sample_count+=1;self.max_thickness=self.max_thickness.max(t);}}
 pub fn eval_directional(&mut self,occluder_distance:f32,valid:bool){
  self.eval(&ShadowSample{is_directional:true,occluder_distance,light_distance:1.0,valid});}
 pub fn eval_local(&mut self,occluder_depth_ratio:f32,light_distance:f32,valid:bool){
  self.eval(&ShadowSample{is_directional:false,occluder_distance:occluder_depth_ratio,light_distance,valid});}
 /// Amended thickness: average of valid estimates, capped; unchanged when
 /// no light produced a usable occluder.
 pub fn amended_thickness(&self,original:f32,cap:f32)->f32{
  if self.sample_count==0{original}else{(self.thickness_sum/self.sample_count as f32).min(cap)}}
}
/// Pack amended thickness beside the octahedral normal (two UNORM16 lanes
/// modelled as floats): normal xy preserved, thickness in the spare lane
/// of the CPU mirror.
pub fn amend_packed(normal_packed:Vec2,thickness:f32,max_thickness:f32)->[f32;3]{
 [normal_packed[0],normal_packed[1],saturate(thickness/max_thickness.max(1e-6))]}
pub fn amend_frag(original_thickness:f32,samples:&[ShadowSample],cap:f32)->f32{
 let mut ctx=FromShadowEvalCtx::default();
 for s in samples{ctx.eval(s);}
 ctx.amended_thickness(original_thickness,cap)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn averages_valid(){let s=[ShadowSample{is_directional:true,occluder_distance:0.2,light_distance:1.0,valid:true},
  ShadowSample{is_directional:true,occluder_distance:0.4,light_distance:1.0,valid:true}];
  assert!((amend_frag(0.0,&s,10.0)-0.3).abs()<1e-6);}
 #[test] fn no_samples_keeps_original(){assert_eq!(amend_frag(0.7,&[],10.0),0.7);}}
