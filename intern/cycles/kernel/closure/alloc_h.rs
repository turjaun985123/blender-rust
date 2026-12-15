//! Rust port of upstream Blender file `intern/cycles/kernel/closure/alloc.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/closure/alloc.h";
pub const ORIGINAL_LINES: u32 = 116;
pub const STATUS: &str = "written";


pub type Vec3=[f32;3]; pub type Spectrum=[f32;3];
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn neg(a:Vec3)->Vec3{scale(a,-1.0)}
pub fn mul(a:Vec3,b:Vec3)->Vec3{[a[0]*b[0],a[1]*b[1],a[2]*b[2]]}
pub fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn len2(a:Vec3)->f32{dot(a,a)} pub fn len(a:Vec3)->f32{len2(a).sqrt()}
pub fn norm(a:Vec3)->Vec3{let l=len(a); if l>0.0{scale(a,1.0/l)}else{[0.0;3]}}
pub fn reflect(i:Vec3,n:Vec3)->Vec3{sub(scale(n,2.0*dot(n,i)),i)}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{x.max(lo).min(hi)}
pub fn saturate(x:f32)->f32{clampf(x,0.0,1.0)}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix3(a:Vec3,b:Vec3,t:f32)->Vec3{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t)]}
pub fn avg(a:Spectrum)->f32{(a[0]+a[1]+a[2])/3.0}
pub fn splat(x:f32)->Spectrum{[x;x;x]}
pub fn orthonormals(n:Vec3)->(Vec3,Vec3){
 let a=if n[2].abs()<0.9{[0.0,0.0,1.0]}else{[1.0,0.0,0.0]};
 let t=norm(cross(a,n)); (t,cross(n,t))}
pub fn orthonormals_tangent(n:Vec3,tan:Vec3)->(Vec3,Vec3){
 let t=norm(sub(tan,scale(n,dot(n,tan))));
 if len2(t)==0.0{return orthonormals(n);} (t,cross(n,t))}
pub fn to_local(w:Vec3,x:Vec3,y:Vec3,z:Vec3)->Vec3{[dot(x,w),dot(y,w),dot(z,w)]}
pub fn to_global(w:Vec3,x:Vec3,y:Vec3,z:Vec3)->Vec3{add(add(scale(x,w[0]),scale(y,w[1])),scale(z,w[2]))}
pub fn sample_cos_hemisphere(n:Vec3,r:[f32;2])->(Vec3,f32){
 let phi=2.0*std::f32::consts::PI*r[0]; let ct=r[1].sqrt(); let st=(1.0-r[1]).max(0.0).sqrt();
 let (t,b)=orthonormals(n);
 (to_global([st*phi.cos(),st*phi.sin(),ct],t,b,n),ct/std::f32::consts::PI)}
pub fn sample_uniform_hemisphere(n:Vec3,r:[f32;2])->(Vec3,f32){
 let phi=2.0*std::f32::consts::PI*r[0]; let ct=r[1]; let st=(1.0-ct*ct).max(0.0).sqrt();
 let (t,b)=orthonormals(n);
 (to_global([st*phi.cos(),st*phi.sin(),ct],t,b,n),0.5/std::f32::consts::PI)}
pub fn sample_uniform_disk(r:[f32;2])->[f32;2]{
 let rad=r[0].sqrt(); let phi=2.0*std::f32::consts::PI*r[1]; [rad*phi.cos(),rad*phi.sin()]}
pub const LABEL_NONE:i32=0; pub const LABEL_REFLECT:i32=1; pub const LABEL_TRANSMIT:i32=2;
pub const LABEL_DIFFUSE:i32=4; pub const LABEL_GLOSSY:i32=8; pub const LABEL_SINGULAR:i32=16;
pub const LABEL_TRANSPARENT:i32=32; pub const LABEL_VOLUME_SCATTER:i32=64;
pub const SR_BSDF:i32=1; pub const SR_BSDF_HAS_EVAL:i32=2; pub const SR_BSDF_HAS_TRANSMISSION:i32=4;
pub const SR_SCATTER:i32=8; pub const CLOSURE_WEIGHT_CUTOFF:f32=1e-5;

pub const SR_IS_VOLUME_SHADER_EVAL:i32=1<<20;
pub const SR_HAS_EMISSION:i32=1<<21;
#[derive(Clone,Copy,Debug,Default)] pub struct ShaderClosure{
 pub ty:i32,pub weight:Spectrum,pub sample_weight:f32,pub n:Vec3}
/// Fixed-capacity closure array; extra data grows from the end, as in the
/// original, keeping front iteration contiguous.
#[derive(Clone,Debug)] pub struct ShaderData{
 pub closure:Vec<ShaderClosure>,pub num_closure:usize,pub num_closure_left:usize,
 pub runtime_flag:i32,pub shader_flag:i32}
impl ShaderData{
 pub fn new(capacity:usize)->Self{Self{closure:vec![ShaderClosure::default();capacity],
  num_closure:0,num_closure_left:capacity,runtime_flag:0,shader_flag:0}}
 pub fn closure_alloc(&mut self,ty:i32,weight:Spectrum)->Option<usize>{
  if self.num_closure_left==0{return None;}
  let idx=self.num_closure;
  self.closure[idx].ty=ty;self.closure[idx].weight=weight;
  self.num_closure+=1;self.num_closure_left-=1;Some(idx)}
 /// Allocate `size` bytes of extra closure space from the array end;
 /// on failure the previously allocated closure is removed.
 pub fn closure_alloc_extra(&mut self,size:usize,closure_size:usize)->Option<usize>{
  let num_extra=(size+closure_size-1)/closure_size;
  if num_extra>self.num_closure_left{
   self.num_closure-=1;self.num_closure_left+=1;return None;}
  self.num_closure_left-=num_extra;
  Some(self.num_closure+self.num_closure_left)}
 pub fn bsdf_alloc(&mut self,weight:Spectrum)->Option<usize>{
  let mut w=weight;
  let sample_weight=closure_sample_weight(self.runtime_flag,&mut w);
  if !(sample_weight>0.0){return None;}
  let idx=self.closure_alloc(0,w)?;
  self.closure[idx].sample_weight=sample_weight;Some(idx)}
}
/// Clamp negative weights; cutoff unless volume shader evaluation.
pub fn closure_sample_weight(runtime_flag:i32,weight:&mut Spectrum)->f32{
 for c in weight.iter_mut(){*c=c.max(0.0);}
 let sample_weight=avg(*weight).abs();
 if sample_weight>=CLOSURE_WEIGHT_CUTOFF
   ||runtime_flag&SR_IS_VOLUME_SHADER_EVAL!=0{sample_weight}else{0.0}}
/// Emission-evaluation fallback: when no closure space remains but emission
/// is being evaluated, the caller-provided scratch closure carries weight.
pub fn bsdf_alloc_maybe_emission(sd:&mut ShaderData,scratch:&mut ShaderClosure,
  weight:Spectrum)->Option<usize>{
 let mut w=weight;
 if !(closure_sample_weight(sd.runtime_flag,&mut w)>0.0){return None;}
 if sd.num_closure_left==0&&sd.shader_flag&SR_HAS_EMISSION!=0{
  scratch.weight=w;return Some(usize::MAX);}
 sd.bsdf_alloc(w)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn cutoff_and_extra(){let mut sd=ShaderData::new(2);
  assert!(sd.bsdf_alloc(splat(0.0)).is_none());
  assert!(sd.bsdf_alloc(splat(0.5)).is_some());
  assert_eq!(sd.closure_alloc_extra(64,64),Some(1));
  assert!(sd.closure_alloc_extra(64,64).is_none());
  assert_eq!(sd.num_closure,0);}}
