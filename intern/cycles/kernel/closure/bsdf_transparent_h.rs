//! Rust port of upstream Blender file `intern/cycles/kernel/closure/bsdf_transparent.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/closure/bsdf_transparent.h";
pub const ORIGINAL_LINES: u32 = 88;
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

pub const SR_TRANSPARENT:i32=1<<10;
pub const PATH_RAY_TERMINATE:u32=1;
#[derive(Clone,Debug,Default)] pub struct TransparentState{
 pub runtime_flag:i32,pub num_closure:usize,pub num_closure_left:usize,
 pub closure_transparent_extinction:Spectrum,
 pub weight:Spectrum,pub sample_weight:f32,pub n:Vec3,pub allocated:bool}
/// Merge into an existing transparent closure, else allocate one;
/// PATH_RAY_TERMINATE forces one slot so transparency survives.
pub fn bsdf_transparent_setup(sd:&mut TransparentState,weight:Spectrum,path_flag:u32){
 let sample_weight=avg(weight).abs();
 if !(sample_weight>=CLOSURE_WEIGHT_CUTOFF){return;}
 sd.closure_transparent_extinction=add(sd.closure_transparent_extinction,weight);
 if sd.runtime_flag&SR_TRANSPARENT!=0{
  if sd.allocated{
   sd.weight=add(sd.weight,weight);sd.sample_weight+=sample_weight;}
 }else{
  sd.runtime_flag|=SR_BSDF|SR_TRANSPARENT;
  if path_flag&PATH_RAY_TERMINATE!=0{sd.num_closure_left=1;}
  if sd.num_closure_left>0{
   sd.num_closure+=1;sd.num_closure_left-=1;
   sd.weight=weight;sd.sample_weight=sample_weight;sd.allocated=true;
  }else if path_flag&PATH_RAY_TERMINATE!=0{sd.num_closure_left=0;}
 }}
pub fn bsdf_transparent_eval()->(Spectrum,f32){(splat(0.0),0.0)}
pub fn bsdf_transparent_sample(wi:Vec3)->(Spectrum,Vec3,f32,i32){
 (splat(1e6),neg(wi),1e6,LABEL_TRANSMIT|LABEL_TRANSPARENT)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn merge(){let mut sd=TransparentState{num_closure_left:2,..Default::default()};
  bsdf_transparent_setup(&mut sd,splat(0.5),0);
  bsdf_transparent_setup(&mut sd,splat(0.25),0);
  assert_eq!(sd.num_closure,1);assert!((sd.weight[0]-0.75).abs()<1e-7);}}
