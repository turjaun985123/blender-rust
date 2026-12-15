//! Rust port of upstream Blender file `intern/cycles/kernel/closure/bssrdf.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/closure/bssrdf.h";
pub const ORIGINAL_LINES: u32 = 336;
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
pub const BURLEY_TRUNCATE:f32=16.0;
pub const BURLEY_TRUNCATE_CDF:f32=0.9963790093708328;
pub const BSSRDF_MIN_RADIUS:f32=1e-8;
pub const SR_BSSRDF:i32=1<<13;
#[derive(Clone,Copy,PartialEq,Debug)] pub enum BssrdfType{
 Burley,RandomWalk,RandomWalkSkin,RandomWalkLegacy}
#[derive(Clone,Copy,Debug)] pub struct Bssrdf{
 pub n:Vec3,pub weight:Spectrum,pub sample_weight:f32,
 pub radius:Spectrum,pub albedo:Spectrum,pub anisotropy:f32,
 pub ior:f32,pub alpha:f32,pub ty:Option<BssrdfType>}
pub fn bssrdf_dipole_compute_rd(alpha_prime:f32,fourthird_a:f32)->f32{
 let s=(3.0*(1.0-alpha_prime)).sqrt();
 0.5*alpha_prime*(1.0+(-fourthird_a*s).exp())*(-s).exp()}
pub fn bssrdf_dipole_compute_alpha_prime(rd:f32,fourthird_a:f32)->f32{
 if rd<1e-4{return 0.0;}
 if rd>=0.995{return 0.999999;}
 let (mut x0,mut x1)=(0.0f32,1.0f32);let mut xmid=0.5;
 for _ in 0..12{
  xmid=0.5*(x0+x1);
  if bssrdf_dipole_compute_rd(xmid,fourthird_a)<rd{x0=xmid;}else{x1=xmid;}
 }xmid}
pub fn bssrdf_setup_radius(b:&mut Bssrdf,ty:BssrdfType){
 match ty{
  BssrdfType::Burley|BssrdfType::RandomWalkLegacy=>{
   b.radius=scale(b.radius,0.25/PI);}
  BssrdfType::RandomWalkSkin=>{
   let inv_eta=1.0/b.ior;
   let f_dr=inv_eta*(-1.440*inv_eta+0.710)+0.668+0.0636*b.ior;
   let fourthird_a=(4.0/3.0)*(1.0+f_dr)/(1.0-f_dr);
   for i in 0..3{
    let ap=bssrdf_dipole_compute_alpha_prime(b.albedo[i],fourthird_a);
    b.radius[i]*=(3.0*(1.0-ap)).sqrt();}
  }
  BssrdfType::RandomWalk=>{}}}
pub fn bssrdf_burley_fitting(a:f32)->f32{1.9-a+3.5*(a-0.8)*(a-0.8)}
pub fn bssrdf_burley_compatible_mfp(r:Spectrum)->Spectrum{scale(r,0.25/PI)}
pub fn bssrdf_burley_setup(b:&mut Bssrdf){
 let l=bssrdf_burley_compatible_mfp(b.radius);
 for i in 0..3{b.radius[i]=l[i]/bssrdf_burley_fitting(b.albedo[i]);}}
pub fn bssrdf_burley_eval(d:f32,r:f32)->f32{
 if r>=BURLEY_TRUNCATE*d{return 0.0;}
 let e3=(-r/(3.0*d)).exp();let e=e3*e3*e3;
 (e+e3)/(4.0*d)}
pub fn bssrdf_burley_pdf(d:f32,r:f32)->f32{
 if r==0.0{0.0}else{bssrdf_burley_eval(d,r)/BURLEY_TRUNCATE_CDF}}
pub fn bssrdf_burley_inverse_cdf(xi:f32)->f32{
 if xi==0.0{return 0.0;}
 let y=2.0-2.0*xi;
 let x=2.0*((y+(y*y+1.0).sqrt()).ln()/3.0).sinh();
 clampf(-3.0*x.ln(),0.0,BURLEY_TRUNCATE)}
pub fn bssrdf_burley_sample(d:f32,xi:f32)->(f32,f32){
 let rm=BURLEY_TRUNCATE*d;
 let r=bssrdf_burley_inverse_cdf(xi*BURLEY_TRUNCATE_CDF)*d;
 (r,(rm*rm-r*r).max(0.0).sqrt())}
pub fn bssrdf_num_channels(radius:Spectrum)->f32{
 radius.iter().filter(|&&c|c>0.0).count() as f32}
pub fn bssrdf_sample(radius:Spectrum,mut xi:f32)->(f32,f32){
 let num=bssrdf_num_channels(radius);
 xi*=num;let mut sampled=0.0;let mut sum=0.0;
 for i in 0..3{
  if radius[i]>0.0{
   if xi<sum+1.0{xi-=sum;sampled=radius[i];break;}
   sum+=1.0;
  }}
 bssrdf_burley_sample(sampled,xi)}
pub fn bssrdf_eval(radius:Spectrum,r:f32)->Spectrum{
 [bssrdf_burley_pdf(radius[0],r),bssrdf_burley_pdf(radius[1],r),
  bssrdf_burley_pdf(radius[2],r)]}
pub fn bssrdf_pdf(radius:Spectrum,r:f32)->f32{
 let p=bssrdf_eval(radius,r);
 (p[0]+p[1]+p[2])/bssrdf_num_channels(radius)}
pub const PATH_RAY_DIFFUSE_ANCESTOR:u32=1;
/// Setup: clamp anisotropy/IOR, split too-small radii into a diffuse weight
/// (returned), scale radius. Returns (runtime flag, diffuse weight).
pub fn bssrdf_setup(b:&mut Bssrdf,path_flag:u32,ty:BssrdfType)->(i32,Spectrum){
 b.anisotropy=if ty==BssrdfType::RandomWalk{
   clampf(b.anisotropy,-0.99,0.99)}else{clampf(b.anisotropy,-0.99,0.9)};
 b.ior=clampf(b.ior,1.01,3.8);
 if ty==BssrdfType::RandomWalkSkin{b.alpha=1.0;}
 let mut channels=3i32;let mut diffuse=splat(0.0);
 if ty==BssrdfType::Burley&&path_flag&PATH_RAY_DIFFUSE_ANCESTOR!=0{
  channels=0;diffuse=b.weight;
 }else{
  for i in 0..3{
   if b.radius[i]<BSSRDF_MIN_RADIUS{
    diffuse[i]=b.weight[i];b.weight[i]=0.0;b.radius[i]=0.0;channels-=1;
   }}}
 if channels>0{
  b.ty=Some(ty);
  b.sample_weight=avg(b.weight).abs()*channels as f32;
  bssrdf_setup_radius(b,ty);
  (SR_BSSRDF,diffuse)
 }else{
  b.ty=None;b.sample_weight=0.0;(0,diffuse)}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn burley_cdf(){assert_eq!(bssrdf_burley_inverse_cdf(0.0),0.0);
  assert!(bssrdf_burley_eval(1.0,20.0)==0.0);
  assert!(bssrdf_burley_pdf(1.0,1.0)>0.0);}}
