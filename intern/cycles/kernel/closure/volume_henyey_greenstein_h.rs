//! Rust port of upstream Blender file `intern/cycles/kernel/closure/volume_henyey_greenstein.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/closure/volume_henyey_greenstein.h";
pub const ORIGINAL_LINES: u32 = 64;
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

use std::f32::consts::PI;
pub fn phase_sample_direction(d:Vec3,cos_theta:f32,rand:f32)->Vec3{
 let phi=2.0*PI*rand;
 let sin_theta=(1.0-cos_theta*cos_theta).max(0.0).sqrt();
 let (t,b)=orthonormals(d);
 to_global([sin_theta*phi.cos(),sin_theta*phi.sin(),cos_theta],t,b,d)}
fn inv_cbrt(x:f32)->f32{1.0/x.cbrt()}

#[derive(Clone,Copy,Debug)] pub struct HenyeyGreensteinVolume{pub g:f32}
pub fn volume_henyey_greenstein_setup(mut v:HenyeyGreensteinVolume)
 ->(HenyeyGreensteinVolume,i32){
 v.g=v.g.signum()*v.g.abs().min(1.0-1e-3);(v,SR_SCATTER)}
pub fn phase_henyey_greenstein(cos_theta:f32,g:f32)->f32{
 if g.abs()<1e-3{return 0.25/PI;}
 let fac=1.0+g*(g-2.0*cos_theta);
 (1.0-g*g)/(4.0*PI*fac*fac.max(0.0).sqrt())}
pub fn phase_henyey_greenstein_sample(d:Vec3,g:f32,rand:[f32;2])->(Vec3,f32){
 let mut cos_theta=1.0-2.0*rand[0];
 if g.abs()>=1e-3{
  let k=(1.0-g*g)/(1.0-g*cos_theta);
  cos_theta=(1.0+g*g-k*k)/(2.0*g);
 }
 (phase_sample_direction(d,cos_theta,rand[1]),
  phase_henyey_greenstein(cos_theta,g))}
pub fn volume_henyey_greenstein_eval(v:&HenyeyGreensteinVolume,wi:Vec3,wo:Vec3)
 ->(Spectrum,f32){
 let pdf=phase_henyey_greenstein(dot(neg(wi),wo),v.g);(splat(pdf),pdf)}
pub fn volume_henyey_greenstein_sample(v:&HenyeyGreensteinVolume,wi:Vec3,rand:[f32;2])
 ->(Spectrum,Vec3,f32,i32){
 let (wo,pdf)=phase_henyey_greenstein_sample(neg(wi),v.g,rand);
 (splat(pdf),wo,pdf,LABEL_VOLUME_SCATTER)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn isotropic(){assert!((phase_henyey_greenstein(0.5,0.0)-0.25/PI).abs()<1e-7);}}
