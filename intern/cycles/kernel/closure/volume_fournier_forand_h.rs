//! Rust port of upstream Blender file `intern/cycles/kernel/closure/volume_fournier_forand.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/closure/volume_fournier_forand.h";
pub const ORIGINAL_LINES: u32 = 73;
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

#[derive(Clone,Copy,Debug)] pub struct FournierForandVolume{pub c1:f32,pub c2:f32,pub c3:f32}
pub fn phase_fournier_forand_delta(n:f32,sin_htheta_sqr:f32)->f32{
 4.0*sin_htheta_sqr/(3.0*(n-1.0)*(n-1.0))}
pub fn phase_fournier_forand_coeffs(b:f32,ior:f32)->Vec3{
 let d90=phase_fournier_forand_delta(ior,0.5);
 let d180=phase_fournier_forand_delta(ior,1.0);
 let v=-(2.0*b*(d90-1.0)+1.0).ln()/d90.ln();
 [ior,v,(d180.powf(-v)-1.0)/(d180-1.0)]}
pub fn volume_fournier_forand_setup(b:f32,ior:f32)->(FournierForandVolume,i32){
 let b=b.abs().min(0.5-1e-3);let ior=ior.max(1.0+1e-3);
 let c=phase_fournier_forand_coeffs(b,ior);
 (FournierForandVolume{c1:c[0],c2:c[1],c3:c[2]},SR_SCATTER)}
fn ff_impl(cos_theta:f32,delta:f32,pow_delta_v:f32,v:f32,
  sin_htheta_sqr:f32,pf_coeff:f32)->f32{
 let m_delta=1.0-delta;let m_pow=1.0-pow_delta_v;
 let mut pf=if m_delta.abs()<1e-3{
  v*((v-1.0)-(v+1.0)/sin_htheta_sqr)/(8.0*PI)
   +v*(v+1.0)*m_delta*(2.0*(v-1.0)-(2.0*v+1.0)/sin_htheta_sqr)/(24.0*PI)
 }else{
  (v*m_delta-m_pow+(delta*m_pow-v*m_delta)/sin_htheta_sqr)
   /(4.0*PI*m_delta*m_delta*pow_delta_v)};
 pf+=pf_coeff*(3.0*cos_theta*cos_theta-1.0);pf}
pub fn phase_fournier_forand(cos_theta:f32,coeffs:Vec3)->f32{
 if cos_theta.abs()>=1.0{return 0.0;}
 let (n,v)=(coeffs[0],coeffs[1]);
 let pf_coeff=coeffs[2]/(16.0*PI);
 let sin_htheta_sqr=0.5*(1.0-cos_theta);
 let delta=phase_fournier_forand_delta(n,sin_htheta_sqr);
 ff_impl(cos_theta,delta,delta.powf(v),v,sin_htheta_sqr,pf_coeff)}
pub fn phase_fournier_forand_newton(rand:f32,coeffs:Vec3)->f32{
 let (n,v)=(coeffs[0],coeffs[1]);
 let cdf_coeff=coeffs[2]/8.0;
 let pf_coeff=coeffs[2]/(16.0*PI);
 let mut cos_theta=0.64278760968f32; // 50 degrees
 for _ in 0..20{
  let sin_htheta_sqr=0.5*(1.0-cos_theta);
  let delta=phase_fournier_forand_delta(n,sin_htheta_sqr);
  let pow_delta_v=delta.powf(v);
  let m_delta=1.0-delta;let m_pow=1.0-pow_delta_v;
  let mut cdf=if m_delta.abs()<1e-3{
   1.0+v*(1.0-sin_htheta_sqr)*(1.0-0.5*(v+1.0)*m_delta)
  }else{
   (1.0-pow_delta_v*delta-m_pow*sin_htheta_sqr)/(m_delta*pow_delta_v)};
  cdf+=cdf_coeff*cos_theta*(1.0-cos_theta*cos_theta);
  let pf=ff_impl(cos_theta,delta,pow_delta_v,v,sin_htheta_sqr,pf_coeff);
  let mut new_cos=cos_theta+(0.5/PI)*(cdf-rand)/pf;
  if new_cos>=1.0{new_cos=mix(cos_theta,1.0,0.5).max(0.99);}
  if (cos_theta-new_cos).abs()<1e-6||new_cos==1.0{return new_cos;}
  cos_theta=new_cos;
 }cos_theta}
pub fn volume_fournier_forand_eval(v:&FournierForandVolume,wi:Vec3,wo:Vec3)
 ->(Spectrum,f32){
 let pdf=phase_fournier_forand(dot(neg(wi),wo),[v.c1,v.c2,v.c3]);
 (splat(pdf),pdf)}
pub fn volume_fournier_forand_sample(v:&FournierForandVolume,wi:Vec3,rand:[f32;2])
 ->(Spectrum,Vec3,f32,i32){
 let coeffs=[v.c1,v.c2,v.c3];
 let cos_theta=phase_fournier_forand_newton(rand[0],coeffs);
 let pdf=phase_fournier_forand(cos_theta,coeffs);
 (splat(pdf),phase_sample_direction(neg(wi),cos_theta,rand[1]),pdf,LABEL_VOLUME_SCATTER)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn coeffs(){let (v,_)=volume_fournier_forand_setup(0.01,1.1);
  assert!(v.c1>1.0&&phase_fournier_forand(0.0,[v.c1,v.c2,v.c3]).is_finite());}}
