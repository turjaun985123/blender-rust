//! Rust port of upstream Blender file `intern/cycles/kernel/closure/bsdf_sheen.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/closure/bsdf_sheen.h";
pub const ORIGINAL_LINES: u32 = 140;
pub const STATUS: &str = "written-partial: sheen LTC lookup table is caller-supplied (transformA/B, albedo)";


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

use std::f32::consts::PI;
pub const SHEEN_RES_MU:usize=32;
#[derive(Clone,Copy,Debug)] pub struct SheenBsdf{
 pub n:Vec3,pub t:Vec3,pub b:Vec3,pub roughness:f32,
 pub transform_a:f32,pub transform_b:f32,pub weight:Spectrum,pub sample_weight:f32}
/// LTC sheen setup; table values passed in. Returns layering albedo
/// (weight*albedo) and None closure when the LTC is invalid.
pub fn bsdf_sheen_setup(weight:Spectrum,tint:Spectrum,n:Vec3,wi:Vec3,roughness:f32,
  transform_a:f32,transform_b:f32,albedo:f32)->(Option<SheenBsdf>,Spectrum){
 let roughness=clampf(roughness,1e-3,1.0);
 let (t,b)=orthonormals_tangent(n,wi);
 if transform_a.abs()<1e-5||albedo<1e-5{return (None,splat(0.0));}
 let w=mul(mul(weight,tint),splat(albedo));
 let mut ww=w;let sw={for c in ww.iter_mut(){*c=c.max(0.0);}avg(ww).abs()};
 let sample_weight=if sw>=CLOSURE_WEIGHT_CUTOFF{sw}else{0.0};
 (Some(SheenBsdf{n,t,b,roughness,transform_a,transform_b,weight:w,sample_weight}),
  scale(weight,albedo))}
fn sheen_value(bsdf:&SheenBsdf,local_o:Vec3)->f32{
 let a=bsdf.transform_a;let b=bsdf.transform_b;
 let len_sqr=(a*local_o[0]+b*local_o[2]).powi(2)+(a*local_o[1]).powi(2)+local_o[2].powi(2);
 let q=a/len_sqr;
 (1.0/PI)*local_o[2].max(0.0)*q*q}
pub fn bsdf_sheen_eval(bsdf:&SheenBsdf,wo:Vec3)->(Spectrum,f32){
 let local_o=to_local(wo,bsdf.t,bsdf.b,bsdf.n);
 let v=sheen_value(bsdf,local_o);(splat(v),v)}
pub fn bsdf_sheen_sample(bsdf:&SheenBsdf,ng:Vec3,rand:[f32;2])
 ->(Spectrum,Vec3,f32,i32){
 let disk=sample_uniform_disk(rand);
 let disk_z=(1.0-(disk[0]*disk[0]+disk[1]*disk[1])).max(0.0).sqrt();
 let a=bsdf.transform_a;let b=bsdf.transform_b;
 let local_o=norm([disk[0]-disk_z*b,disk[1],disk_z*a]);
 let wo=to_global(local_o,bsdf.t,bsdf.b,bsdf.n);
 if dot(ng,wo)<=0.0{
  return (splat(0.0),wo,0.0,LABEL_REFLECT|LABEL_DIFFUSE);}
 let v=sheen_value(bsdf,local_o);
 (splat(v),wo,v,LABEL_REFLECT|LABEL_DIFFUSE)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn invalid_ltc(){let (b,a)=bsdf_sheen_setup(splat(1.0),splat(1.0),
   [0.0,0.0,1.0],[0.0,0.0,1.0],0.5,0.0,0.0,0.5);
  assert!(b.is_none()&&a==[0.0;3]);}}
