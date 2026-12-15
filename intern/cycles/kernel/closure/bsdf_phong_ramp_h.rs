//! Rust port of upstream Blender file `intern/cycles/kernel/closure/bsdf_phong_ramp.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/closure/bsdf_phong_ramp.h";
pub const ORIGINAL_LINES: u32 = 127;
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
#[derive(Clone,Copy,Debug)] pub struct PhongRampBsdf{pub n:Vec3,pub exponent:f32,pub colors:[Vec3;8]}
pub fn ramp_get_color(colors:&[Vec3;8],pos:f32)->Vec3{
 let npos=pos*7.0;let ipos=npos as i32;
 if ipos<0{return colors[0];}
 if ipos>=7{return colors[7];}
 let off=npos-ipos as f32;
 add(scale(colors[ipos as usize],1.0-off),scale(colors[ipos as usize+1],off))}
pub fn bsdf_phong_ramp_setup(n:Vec3,exponent:f32,colors:[Vec3;8])->(PhongRampBsdf,i32){
 (PhongRampBsdf{n,exponent:exponent.max(0.0),colors},SR_BSDF|SR_BSDF_HAS_EVAL)}
pub fn phong_ramp_exponent_to_roughness(exponent:f32)->f32{
 (1.0/((exponent+2.0)/2.0)).sqrt()}
pub fn bsdf_phong_ramp_eval(bsdf:&PhongRampBsdf,wi:Vec3,wo:Vec3)->(Spectrum,f32){
 let cos_ni=dot(bsdf.n,wi);let cos_no=dot(bsdf.n,wo);
 if cos_ni>0.0&&cos_no>0.0{
  let r=sub(scale(bsdf.n,2.0*cos_ni),wi);
  let cos_ro=dot(r,wo);
  if cos_ro>0.0{
   let cosp=cos_ro.powf(bsdf.exponent);
   let common=0.5/PI*cosp;
   let out=cos_no*(bsdf.exponent+2.0)*common;
   return (scale(ramp_get_color(&bsdf.colors,cosp),out),
           (bsdf.exponent+1.0)*common);
  }}
 (splat(0.0),0.0)}
pub fn bsdf_phong_ramp_sample(bsdf:&PhongRampBsdf,ng:Vec3,wi:Vec3,rand:[f32;2])
 ->(Spectrum,Vec3,f32,i32,[f32;2]){
 let rough=phong_ramp_exponent_to_roughness(bsdf.exponent);
 let sampled=[rough,rough];
 let cos_ni=dot(bsdf.n,wi);
 if cos_ni<=0.0{return (splat(0.0),[0.0;3],0.0,LABEL_REFLECT|LABEL_GLOSSY,sampled);}
 let r=sub(scale(bsdf.n,2.0*cos_ni),wi);
 let (t,b)=orthonormals(r);
 let phi=2.0*PI*rand[0];
 let cos_theta=rand[1].powf(1.0/(bsdf.exponent+1.0));
 let sin_theta=(1.0-cos_theta*cos_theta).max(0.0).sqrt();
 let wo=to_global([sin_theta*phi.cos(),sin_theta*phi.sin(),cos_theta],t,b,r);
 if dot(ng,wo)>0.0{
  let cos_no=dot(bsdf.n,wo);
  if cos_no>0.0{
   let cosp=cos_theta.powf(bsdf.exponent);
   let common=0.5/PI*cosp;
   let out=cos_no*(bsdf.exponent+2.0)*common;
   return (scale(ramp_get_color(&bsdf.colors,cosp),out),wo,
           (bsdf.exponent+1.0)*common,LABEL_REFLECT|LABEL_GLOSSY,sampled);
  }}
 (splat(0.0),wo,0.0,LABEL_REFLECT|LABEL_GLOSSY,sampled)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn rough(){assert!((phong_ramp_exponent_to_roughness(2.0)-0.7071).abs()<1e-3);}}
