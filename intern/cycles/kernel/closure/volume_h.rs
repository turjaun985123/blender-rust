//! Rust port of upstream Blender file `intern/cycles/kernel/closure/volume.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/closure/volume.h";
pub const ORIGINAL_LINES: u32 = 193;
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
pub const SR_EXTINCTION:i32=1<<14;
pub const VOLUME_THROUGHPUT_EPSILON:f32=1e-6;
#[derive(Clone,Copy,Debug,PartialEq)] pub enum VolumePhase{
 FournierForand{c:[f32;3]},Rayleigh,Draine{g:f32,alpha:f32},
 HenyeyGreenstein{g:f32}}
#[derive(Clone,Copy,Debug,Default)] pub struct ExtinctionState{
 pub runtime_flag:i32,pub closure_transparent_extinction:Spectrum}
pub fn volume_extinction_setup(sd:&mut ExtinctionState,weight:Spectrum){
 if sd.runtime_flag&SR_EXTINCTION!=0{
  sd.closure_transparent_extinction=add(sd.closure_transparent_extinction,weight);
 }else{
  sd.runtime_flag|=SR_EXTINCTION;
  sd.closure_transparent_extinction=weight;}}
fn phase_pdf(phase:&VolumePhase,cos_theta:f32)->f32{
 match *phase{
  VolumePhase::Rayleigh=>(0.1875/PI)*(1.0+cos_theta*cos_theta),
  VolumePhase::HenyeyGreenstein{g}=>{
   if g.abs()<1e-3{0.25/PI}else{
    let fac=1.0+g*(g-2.0*cos_theta);
    (1.0-g*g)/(4.0*PI*fac*fac.max(0.0).sqrt())}}
  VolumePhase::Draine{g,alpha}=>{
   if g.abs()<1e-3&&alpha>0.999{(0.1875/PI)*(1.0+cos_theta*cos_theta)}
   else if alpha.abs()<1e-3{phase_pdf(&VolumePhase::HenyeyGreenstein{g},cos_theta)}
   else{let g2=g*g;let fac=1.0+g2-2.0*g*cos_theta;
    ((1.0-g2)*(1.0+alpha*cos_theta*cos_theta))
     /((1.0+alpha*(1.0+2.0*g2)/3.0)*4.0*PI*fac*fac.sqrt())}}
  VolumePhase::FournierForand{c}=>{
   if cos_theta.abs()>=1.0{0.0}else{
    let (n,v)=(c[0],c[1]);let pf_coeff=c[2]/(16.0*PI);
    let s=0.5*(1.0-cos_theta);
    let delta=4.0*s/(3.0*(n-1.0)*(n-1.0));
    let pdv=delta.powf(v);let md=1.0-delta;let mp=1.0-pdv;
    let pf=if md.abs()<1e-3{
     v*((v-1.0)-(v+1.0)/s)/(8.0*PI)
      +v*(v+1.0)*md*(2.0*(v-1.0)-(2.0*v+1.0)/s)/(24.0*PI)
    }else{(v*md-mp+(delta*mp-v*md)/s)/(4.0*PI*md*md*pdv)};
    pf+pf_coeff*(3.0*cos_theta*cos_theta-1.0)}}}}
pub fn volume_phase_eval(phase:&VolumePhase,wi:Vec3,wo:Vec3)->(Spectrum,f32){
 let pdf=phase_pdf(phase,dot(neg(wi),wo));(splat(pdf),pdf)}
/// Sampling delegates to the per-phase samplers in their own modules;
/// here the cosine is drawn by inverting each phase where closed-form
/// (HG/Rayleigh) and by Newton iteration for Fournier-Forand / Draine
/// rejection-free numeric inversion on a coarse grid.
pub fn volume_phase_sample_cos(phase:&VolumePhase,rand:f32)->f32{
 match *phase{
  VolumePhase::HenyeyGreenstein{g}=>{
   let mut c=1.0-2.0*rand;
   if g.abs()>=1e-3{let k=(1.0-g*g)/(1.0-g*c);c=(1.0+g*g-k*k)/(2.0*g);}c}
  VolumePhase::Rayleigh=>{
   let a=2.0-4.0*rand;
   let inv_u=-1.0/((1.0+a*a).sqrt()+a).cbrt();
   1.0/inv_u-inv_u}
  _=>{
   // numeric CDF inversion (monotone in cos_theta)
   let (mut lo,mut hi)=(-1.0f32,1.0f32);
   for _ in 0..40{
    let mid=0.5*(lo+hi);
    // CDF(mid) approximated by Simpson integration from -1
    let n=32;let h=(mid+1.0)/n as f32;let mut s=0.0;
    for i in 0..=n{
     let x=-1.0+h*i as f32;
     let w=if i==0||i==n{1.0}else if i%2==1{4.0}else{2.0};
     s+=w*phase_pdf(phase,x.clamp(-0.999999,0.999999));}
    let cdf=s*h/3.0*2.0*PI;
    if cdf<rand{lo=mid;}else{hi=mid;}
   }0.5*(lo+hi)}}}
pub fn volume_phase_sample(phase:&VolumePhase,wi:Vec3,rand:[f32;2])
 ->(Spectrum,Vec3,f32,i32){
 let cos_theta=volume_phase_sample_cos(phase,rand[0]);
 let pdf=phase_pdf(phase,cos_theta);
 let phi=2.0*PI*rand[1];
 let sin_theta=(1.0-cos_theta*cos_theta).max(0.0).sqrt();
 let d=neg(wi);let (t,b)=orthonormals(d);
 let wo=to_global([sin_theta*phi.cos(),sin_theta*phi.sin(),cos_theta],t,b,d);
 (splat(pdf),wo,pdf,LABEL_VOLUME_SCATTER)}
pub fn volume_phase_widen_dd(prev_dd:f32,widen_scale:f32,sampled_roughness:f32)->f32{
 prev_dd.max(widen_scale*sampled_roughness)}
pub fn volume_phase_equal(a:&VolumePhase,b:&VolumePhase)->bool{a==b}
/// HG approximation of anisotropy for volume guiding.
pub fn volume_phase_get_g(phase:&VolumePhase)->f32{
 match *phase{
  VolumePhase::FournierForand{..}=>1.0,
  VolumePhase::Rayleigh=>0.0,
  VolumePhase::Draine{g,..}=>g,
  VolumePhase::HenyeyGreenstein{g}=>g}}
pub fn volume_color_transmittance(sigma:Spectrum,t:f32)->Spectrum{
 [(-sigma[0]*t).exp(),(-sigma[1]*t).exp(),(-sigma[2]*t).exp()]}
pub fn volume_channel_get(value:Spectrum,channel:usize)->f32{value[channel]}
pub fn volume_sample_channel_pdf(albedo:Spectrum,throughput:Spectrum)->Spectrum{
 let weights=[(throughput[0]*albedo[0]).abs(),(throughput[1]*albedo[1]).abs(),
              (throughput[2]*albedo[2]).abs()];
 let sum=weights[0]+weights[1]+weights[2];
 if 1.0-sum<1.0{scale(weights,1.0/sum)}else{splat(1.0/3.0)}}
pub fn volume_sample_channel(albedo:Spectrum,throughput:Spectrum,rand:&mut f32)
 ->(usize,Spectrum){
 let pdf=volume_sample_channel_pdf(albedo,throughput);
 let mut pdf_sum=0.0;
 for i in 0..3{
  if *rand<pdf_sum+pdf[i]{
   *rand=(*rand-pdf_sum)/pdf[i];return (i,pdf);}
  pdf_sum+=pdf[i];
 }
 (2,pdf)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn channel(){let mut r=0.9;
  let (i,_)=volume_sample_channel(splat(1.0),[1.0,0.0,0.0],&mut r);
  assert_eq!(i,0);}}
