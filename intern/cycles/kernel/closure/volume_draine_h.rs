//! Rust port of upstream Blender file `intern/cycles/kernel/closure/volume_draine.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/closure/volume_draine.h";
pub const ORIGINAL_LINES: u32 = 62;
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

#[derive(Clone,Copy,Debug)] pub struct DraineVolume{pub g:f32,pub alpha:f32}
pub fn volume_draine_setup(mut v:DraineVolume)->(DraineVolume,i32){
 v.g=v.g.signum()*v.g.abs().min(1.0-1e-3);(v,SR_SCATTER)}
pub fn phase_rayleigh(cos_theta:f32)->f32{(0.1875/PI)*(1.0+cos_theta*cos_theta)}
pub fn phase_henyey_greenstein(cos_theta:f32,g:f32)->f32{
 if g.abs()<1e-3{return 0.25/PI;}
 let fac=1.0+g*(g-2.0*cos_theta);
 (1.0-g*g)/(4.0*PI*fac*fac.max(0.0).sqrt())}
pub fn phase_draine(cos_theta:f32,g:f32,alpha:f32)->f32{
 if g.abs()<1e-3&&alpha>0.999{return phase_rayleigh(cos_theta);}
 if alpha.abs()<1e-3{return phase_henyey_greenstein(cos_theta,g);}
 let g2=g*g;let fac=1.0+g2-2.0*g*cos_theta;
 ((1.0-g2)*(1.0+alpha*cos_theta*cos_theta))
  /((1.0+alpha*(1.0+2.0*g2)/3.0)*4.0*PI*fac*fac.sqrt())}
pub fn phase_draine_sample_cos(g:f32,alpha:f32,rand:f32)->f32{
 if g.abs()<1e-2{
  let inv_alpha=1.0/alpha;
  let b2=(3.0+alpha)*inv_alpha*(0.5-rand);
  let inv_u=-inv_cbrt(b2+(b2*b2+inv_alpha*inv_alpha*inv_alpha).sqrt());
  return 1.0/inv_u-inv_u/alpha;
 }
 let g2=g*g;let g3=g*g2;let g4=g2*g2;let g6=g2*g4;
 let pgp1_2=(1.0+g2)*(1.0+g2);
 let t1a=alpha*(g4-1.0);let t1a3=t1a*t1a*t1a;
 let t2=-1296.0*(g2-1.0)*(alpha-alpha*g2)*t1a*(4.0*g2+alpha*pgp1_2);
 let t9=2.0+g2+g3*(1.0+2.0*g2)*(2.0*rand-1.0);
 let t3=3.0*g2*(1.0+g*(2.0*rand-1.0))+alpha*t9;
 let t4a=432.0*t1a3+t2+432.0*(alpha*(1.0-g2))*t3*t3;
 let t10=alpha*(2.0*g4-g2-g6);
 let t4b=144.0*t10;let t4b3=t4b*t4b*t4b;
 let t4=t4a+(-4.0*t4b3+t4a*t4a).sqrt();
 let inv_t4p3=inv_cbrt(t4);
 let cbrt2=2.0f32.cbrt();
 let t8=48.0*cbrt2*t10;
 let t6=(2.0*t1a+t8*inv_t4p3+1.0/(3.0*cbrt2*inv_t4p3))/(alpha*(1.0-g2));
 let t5=6.0*(1.0+g2)+t6;
 let t7=6.0*(1.0+g2)-(8.0*t3)/(alpha*(g2-1.0)*t5.sqrt())-t6;
 (1.0+g2-0.25*(t7.sqrt()-t5.sqrt()).powi(2))/(2.0*g)}
pub fn volume_draine_eval(v:&DraineVolume,wi:Vec3,wo:Vec3)->(Spectrum,f32){
 let pdf=phase_draine(dot(neg(wi),wo),v.g,v.alpha);(splat(pdf),pdf)}
pub fn volume_draine_sample(v:&DraineVolume,wi:Vec3,rand:[f32;2])
 ->(Spectrum,Vec3,f32,i32){
 let d=neg(wi);
 if v.g.abs()<1e-3&&v.alpha>0.999{
  // Rayleigh sampling
  let a=2.0-4.0*rand[0];
  let inv_u=-inv_cbrt((1.0+a*a).sqrt()+a);
  let cos_theta=1.0/inv_u-inv_u;
  let pdf=phase_rayleigh(cos_theta);
  return (splat(pdf),phase_sample_direction(d,cos_theta,rand[1]),pdf,LABEL_VOLUME_SCATTER);
 }
 if v.alpha.abs()<1e-3{
  let mut cos_theta=1.0-2.0*rand[0];
  if v.g.abs()>=1e-3{
   let k=(1.0-v.g*v.g)/(1.0-v.g*cos_theta);
   cos_theta=(1.0+v.g*v.g-k*k)/(2.0*v.g);}
  let pdf=phase_henyey_greenstein(cos_theta,v.g);
  return (splat(pdf),phase_sample_direction(d,cos_theta,rand[1]),pdf,LABEL_VOLUME_SCATTER);
 }
 let cos_theta=phase_draine_sample_cos(v.g,v.alpha,rand[0]);
 let pdf=phase_draine(cos_theta,v.g,v.alpha);
 (splat(pdf),phase_sample_direction(d,cos_theta,rand[1]),pdf,LABEL_VOLUME_SCATTER)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn reduces_to_hg(){assert!((phase_draine(0.3,0.5,0.0)
   -phase_henyey_greenstein(0.3,0.5)).abs()<1e-7);}}
