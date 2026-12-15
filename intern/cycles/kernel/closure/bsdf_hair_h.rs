//! Rust port of upstream Blender file `intern/cycles/kernel/closure/bsdf_hair.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/closure/bsdf_hair.h";
pub const ORIGINAL_LINES: u32 = 261;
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

use std::f32::consts::{PI,FRAC_PI_2};
#[derive(Clone,Copy,Debug)] pub struct HairBsdf{
 pub n:Vec3,pub t:Vec3,pub roughness1:f32,pub roughness2:f32,pub offset:f32}
pub fn bsdf_hair_reflection_setup(mut b:HairBsdf)->(HairBsdf,i32){
 b.roughness1=clampf(b.roughness1,0.001,1.0);
 b.roughness2=clampf(b.roughness2,0.001,1.0);
 (b,SR_BSDF|SR_BSDF_HAS_EVAL)}
pub fn bsdf_hair_transmission_setup(mut b:HairBsdf)->(HairBsdf,i32){
 b.roughness1=clampf(b.roughness1,0.001,1.0);
 b.roughness2=clampf(b.roughness2,0.001,1.0);
 (b,SR_BSDF|SR_BSDF_HAS_EVAL|SR_BSDF_HAS_TRANSMISSION)}
fn frame(bsdf:&HairBsdf,wi:Vec3)->(f32,Vec3,f32){
 let iz=dot(bsdf.t,wi);
 let locy=norm(sub(wi,scale(bsdf.t,iz)));
 (iz,locy,FRAC_PI_2-iz.clamp(-1.0,1.0).acos())}
pub fn bsdf_hair_reflection_eval(bsdf:&HairBsdf,wi:Vec3,wo:Vec3)->(Spectrum,f32){
 if dot(bsdf.n,wo)<0.0{return (splat(0.0),0.0);}
 let (_,locy,theta_r)=frame(bsdf,wi);
 let wo_z=dot(bsdf.t,wo);
 let wo_y=norm(sub(wo,scale(bsdf.t,wo_z)));
 let theta_i=FRAC_PI_2-wo_z.clamp(-1.0,1.0).acos();
 let cosphi_i=dot(wo_y,locy);
 if FRAC_PI_2-theta_i.abs()<0.001||cosphi_i<0.0{return (splat(0.0),0.0);}
 let r1=bsdf.roughness1;let r2=bsdf.roughness2;
 let mut phi_i=cosphi_i.clamp(-1.0,1.0).acos()/r2;
 if phi_i.abs()>=PI{phi_i=PI;}
 let costheta_i=theta_i.cos();
 let a_r=(((FRAC_PI_2+theta_r)*0.5-bsdf.offset)/r1).atan2(1.0);
 let b_r=(((-FRAC_PI_2+theta_r)*0.5-bsdf.offset)/r1).atan2(1.0);
 let t=(theta_i+theta_r)*0.5-bsdf.offset;
 let phi_pdf=(phi_i*0.5).cos()*0.25/r2;
 let theta_pdf=r1/(2.0*(t*t+r1*r1)*(a_r-b_r)*costheta_i);
 let pdf=phi_pdf*theta_pdf;(splat(pdf),pdf)}
pub fn bsdf_hair_transmission_eval(bsdf:&HairBsdf,wi:Vec3,wo:Vec3)->(Spectrum,f32){
 if dot(bsdf.n,wo)>=0.0{return (splat(0.0),0.0);}
 let (_,locy,theta_r)=frame(bsdf,wi);
 let wo_z=dot(bsdf.t,wo);
 let wo_y=norm(sub(wo,scale(bsdf.t,wo_z)));
 let theta_i=FRAC_PI_2-wo_z.clamp(-1.0,1.0).acos();
 let phi_i=dot(wo_y,locy).clamp(-1.0,1.0).acos();
 if FRAC_PI_2-theta_i.abs()<0.001{return (splat(0.0),0.0);}
 let r1=bsdf.roughness1;let r2=bsdf.roughness2;
 let a_tt=(((FRAC_PI_2+theta_r)/2.0-bsdf.offset)/r1).atan2(1.0);
 let b_tt=(((-FRAC_PI_2+theta_r)/2.0-bsdf.offset)/r1).atan2(1.0);
 let c_tt=2.0*(FRAC_PI_2/r2).atan2(1.0);
 let t=(theta_i+theta_r)/2.0-bsdf.offset;
 let p=PI-phi_i.abs();
 let theta_pdf=r1/(2.0*(t*t+r1*r1)*(a_tt-b_tt)*theta_i.cos());
 let phi_pdf=r2/(c_tt*(p*p+r2*r2));
 let pdf=phi_pdf*theta_pdf;(splat(pdf),pdf)}
fn sample_common(bsdf:&HairBsdf,wi:Vec3,rand:[f32;2],transmission:bool)
 ->(Vec3,f32){
 let (_,locy,theta_r)=frame(bsdf,wi);
 let locx=cross(locy,bsdf.t);
 let r1=bsdf.roughness1;let r2=bsdf.roughness2;
 let a=(((FRAC_PI_2+theta_r)*0.5-bsdf.offset)/r1).atan2(1.0);
 let b=(((-FRAC_PI_2+theta_r)*0.5-bsdf.offset)/r1).atan2(1.0);
 let t=r1*(rand[0]*(a-b)+b).tan();
 let theta_i=2.0*(t+bsdf.offset)-theta_r;
 let (sintheta_i,costheta_i)=(theta_i.sin(),theta_i.cos());
 let (phi,phi_pdf)=if transmission{
  let c_tt=2.0*(FRAC_PI_2/r2).atan2(1.0);
  let p=r2*(c_tt*(rand[1]-0.5)).tan();
  (p+PI,r2/(c_tt*(p*p+r2*r2)))
 }else{
  let phi=2.0*(1.0-2.0*rand[1]).clamp(-1.0,1.0).asin()*r2;
  (phi,(phi*0.5).cos()*0.25/r2)};
 let theta_pdf=r1/(2.0*(t*t+r1*r1)*(a-b)*costheta_i);
 let wo=add(add(scale(locy,phi.cos()*costheta_i),
                scale(locx,-phi.sin()*costheta_i)),
            scale(bsdf.t,sintheta_i));
 let mut pdf=(phi_pdf*theta_pdf).abs();
 if FRAC_PI_2-theta_i.abs()<0.001{pdf=0.0;}
 (wo,pdf)}
pub fn bsdf_hair_reflection_sample(bsdf:&HairBsdf,wi:Vec3,rand:[f32;2])
 ->(Spectrum,Vec3,f32,i32,[f32;2]){
 let (wo,pdf)=sample_common(bsdf,wi,rand,false);
 (splat(pdf),wo,pdf,LABEL_REFLECT|LABEL_GLOSSY,[bsdf.roughness1,bsdf.roughness2])}
pub fn bsdf_hair_transmission_sample(bsdf:&HairBsdf,wi:Vec3,rand:[f32;2])
 ->(Spectrum,Vec3,f32,i32,[f32;2]){
 let (wo,pdf)=sample_common(bsdf,wi,rand,true);
 (splat(pdf),wo,pdf,LABEL_TRANSMIT|LABEL_GLOSSY,[bsdf.roughness1,bsdf.roughness2])}
#[cfg(test)]mod tests{use super::*;
 #[test]fn clamps(){let b=HairBsdf{n:[0.0,0.0,1.0],t:[1.0,0.0,0.0],
   roughness1:0.0,roughness2:2.0,offset:0.0};
  let (b,_)=bsdf_hair_reflection_setup(b);
  assert_eq!(b.roughness1,0.001);assert_eq!(b.roughness2,1.0);}}
