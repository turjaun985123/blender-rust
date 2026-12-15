//! Rust port of upstream Blender file `intern/cycles/kernel/closure/bsdf_oren_nayar.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/closure/bsdf_oren_nayar.h";
pub const ORIGINAL_LINES: u32 = 243;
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
#[derive(Clone,Copy,Debug)] pub struct OrenNayarParam{
 pub roughness:f32,pub a:f32,pub b:f32,pub multiscatter_term:Spectrum}
#[derive(Clone,Copy,Debug)] pub struct OrenNayarBsdf{pub n:Vec3,pub param:OrenNayarParam}
pub fn diffuse_roughness_is_almost_zero(alpha:f32)->bool{alpha<1e-5}
pub fn bsdf_oren_nayar_g(cos_theta:f32)->f32{
 if cos_theta<1e-6{return (FRAC_PI_2-2.0/3.0)-cos_theta;}
 let sin_theta=(1.0-cos_theta*cos_theta).max(0.0).sqrt();
 let theta=cos_theta.clamp(-1.0,1.0).acos();
 sin_theta*(theta-2.0/3.0-sin_theta*cos_theta)
  +2.0/3.0*(sin_theta/cos_theta)*(1.0-sin_theta.powi(3))}
pub fn bsdf_oren_nayar_get_intensity(bsdf:&OrenNayarBsdf,n:Vec3,v:Vec3,l:Vec3)->Spectrum{
 let param=bsdf.param;
 let nl=dot(n,l).max(0.0);
 if param.b<=0.0{return splat(nl/PI);}
 let nv=dot(n,v).max(0.0);
 let mut t=dot(l,v)-nl*nv;
 if t>0.0{t/=nl.max(nv)+f32::MIN_POSITIVE;}
 let single=param.a+param.b*t;
 let el=param.a*PI+param.b*bsdf_oren_nayar_g(nl);
 let multi=scale(param.multiscatter_term,1.0-el);
 scale(add(splat(single),multi),nl)}
pub fn bsdf_oren_nayar_param(color:Spectrum,nv:f32,roughness:f32)->OrenNayarParam{
 let sigma=saturate(roughness);
 let a=1.0/(PI+sigma*(FRAC_PI_2-2.0/3.0));
 let b=sigma*a;
 let albedo=[saturate(color[0]),saturate(color[1]),saturate(color[2])];
 let eavg=a*PI+((2.0*PI-5.6)/3.0)*b;
 let mut ems=[0.0;3];
 for i in 0..3{
  ems[i]=(1.0/PI)*albedo[i]*(eavg/(1.0-eavg))/(1.0-albedo[i]*(1.0-eavg));}
 let ev=a*PI+b*bsdf_oren_nayar_g(nv.max(0.0));
 OrenNayarParam{roughness,a,b,multiscatter_term:scale(ems,1.0-ev)}}
pub fn bsdf_oren_nayar_setup(n:Vec3,wi:Vec3,roughness:f32,color:Spectrum)
 ->(OrenNayarBsdf,i32){
 (OrenNayarBsdf{n,param:bsdf_oren_nayar_param(color,dot(n,wi),roughness)},
  SR_BSDF|SR_BSDF_HAS_EVAL)}
pub fn bsdf_oren_nayar_eval(bsdf:&OrenNayarBsdf,wi:Vec3,wo:Vec3)->(Spectrum,f32){
 let cos_no=dot(bsdf.n,wo);
 if cos_no>0.0{
  (bsdf_oren_nayar_get_intensity(bsdf,bsdf.n,wi,wo),cos_no/PI)}
 else{(splat(0.0),0.0)}}
pub fn bsdf_oren_nayar_sample(bsdf:&OrenNayarBsdf,ng:Vec3,wi:Vec3,rand:[f32;2])
 ->(Spectrum,Vec3,f32,i32,[f32;2],f32){
 let (wo,pdf)=sample_cos_hemisphere(bsdf.n,rand);
 let (e,p)=if dot(ng,wo)>0.0{
  (bsdf_oren_nayar_get_intensity(bsdf,bsdf.n,wi,wo),pdf)}
 else{(splat(0.0),0.0)};
 (e,wo,p,LABEL_REFLECT|LABEL_DIFFUSE,[1.0,1.0],1.0)}
/// Thin-walled subsurface: reflection/transmission lobe weights from
/// anisotropy; returns (reflection, transmission) closures or diffuse flags.
pub fn bsdf_thin_subsurface_weights(weight:Spectrum,anisotropy:f32)
 ->(Spectrum,Spectrum){
 (scale(weight,saturate(0.5*(1.0-anisotropy))),
  scale(weight,saturate(0.5*(1.0+anisotropy))))}
pub fn bsdf_thin_subsurface_setup(n:Vec3,wi:Vec3,anisotropy:f32,roughness:f32,
  color:Spectrum)->(OrenNayarBsdf,OrenNayarBsdf){
 let param=bsdf_oren_nayar_param(color,dot(n,wi),roughness);
 let _=anisotropy;
 (OrenNayarBsdf{n,param},OrenNayarBsdf{n:neg(n),param})}
pub fn bsdf_rough_translucent_sample(bsdf:&OrenNayarBsdf,ng:Vec3,wi:Vec3,rand:[f32;2])
 ->(Spectrum,Vec3,f32,i32,[f32;2],f32){
 let (e,wo,p,_,r,eta)=bsdf_oren_nayar_sample(bsdf,neg(ng),reflect(wi,bsdf.n),rand);
 (e,wo,p,LABEL_TRANSMIT|LABEL_DIFFUSE,r,eta)}
pub fn bsdf_rough_translucent_eval(bsdf:&OrenNayarBsdf,wi:Vec3,wo:Vec3)->(Spectrum,f32){
 bsdf_oren_nayar_eval(bsdf,reflect(wi,bsdf.n),wo)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn smooth(){let (b,_)=bsdf_oren_nayar_setup([0.0,0.0,1.0],[0.0,0.0,1.0],0.0,splat(1.0));
  let (e,_)=bsdf_oren_nayar_eval(&b,[0.0,0.0,1.0],[0.0,0.0,1.0]);
  assert!((e[0]-1.0/PI).abs()<1e-5);}}
