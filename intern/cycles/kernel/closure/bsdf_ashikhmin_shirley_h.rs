//! Rust port of upstream Blender file `intern/cycles/kernel/closure/bsdf_ashikhmin_shirley.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/closure/bsdf_ashikhmin_shirley.h";
pub const ORIGINAL_LINES: u32 = 228;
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
#[derive(Clone,Copy,Debug)] pub struct AshikhminShirleyBsdf{
 pub n:Vec3,pub t:Vec3,pub alpha_x:f32,pub alpha_y:f32}
pub fn bsdf_ashikhmin_shirley_setup(mut b:AshikhminShirleyBsdf)->(AshikhminShirleyBsdf,i32){
 b.alpha_x=clampf(b.alpha_x,1e-4,1.0);b.alpha_y=clampf(b.alpha_y,1e-4,1.0);
 (b,SR_BSDF|SR_BSDF_HAS_EVAL)}
pub fn bsdf_ashikhmin_shirley_blur(b:&mut AshikhminShirleyBsdf,roughness:f32){
 b.alpha_x=b.alpha_x.max(roughness);b.alpha_y=b.alpha_y.max(roughness);}
pub fn roughness_to_exponent(roughness:f32)->f32{2.0/(roughness*roughness)-2.0}
pub fn bsdf_ashikhmin_shirley_eval(bsdf:&AshikhminShirleyBsdf,wi:Vec3,wo:Vec3)
 ->(Spectrum,f32){
 let mut ndoti=dot(bsdf.n,wi);let mut ndoto=dot(bsdf.n,wo);
 if bsdf.alpha_x.max(bsdf.alpha_y)<=1e-4||ndoti<0.0||ndoto<0.0{
  return (splat(0.0),0.0);}
 ndoti=ndoti.max(1e-6);ndoto=ndoto.max(1e-6);
 let h=norm(add(wi,wo));
 let hdoti=dot(h,wi).abs().max(1e-6);
 let hdotn=dot(h,bsdf.n).max(1e-6);
 let pump=1.0/(hdoti*ndoti.max(ndoto)).max(1e-6);
 let nx=roughness_to_exponent(bsdf.alpha_x);
 let ny=roughness_to_exponent(bsdf.alpha_y);
 let (lobe,normv)=if nx==ny{
  (hdotn.powf(nx),(nx+1.0)/(8.0*PI))
 }else{
  let (x,y)=orthonormals_tangent(bsdf.n,bsdf.t);
  let hdx=dot(h,x);let hdy=dot(h,y);
  let lobe=if hdotn<1.0{
   let e=(nx*hdx*hdx+ny*hdy*hdy)/(1.0-hdotn*hdotn);
   hdotn.powf(e)}else{1.0};
  (lobe,((nx+1.0)*(ny+1.0)).sqrt()/(8.0*PI))};
 (splat(ndoto*normv*lobe*pump),normv*lobe/hdoti)}
fn sample_first_quadrant(nx:f32,ny:f32,rand:[f32;2])->(f32,f32){
 let phi=(((nx+1.0)/(ny+1.0)).sqrt()*(PI/2.0*rand[0]).tan()).atan();
 let (cp,sp)=(phi.cos(),phi.sin());
 (phi,rand[1].powf(1.0/(nx*cp*cp+ny*sp*sp+1.0)))}
pub fn bsdf_ashikhmin_shirley_sample(bsdf:&AshikhminShirleyBsdf,ng:Vec3,wi:Vec3,
  mut rand:[f32;2])->(Spectrum,Vec3,f32,i32,[f32;2]){
 let sampled=[bsdf.alpha_x,bsdf.alpha_y];
 if dot(bsdf.n,wi)<=0.0{return (splat(0.0),[0.0;3],0.0,LABEL_NONE,sampled);}
 let nx=roughness_to_exponent(bsdf.alpha_x);
 let ny=roughness_to_exponent(bsdf.alpha_y);
 let (x,y)=if nx==ny{orthonormals(bsdf.n)}
   else{orthonormals_tangent(bsdf.n,bsdf.t)};
 let (phi,cos_theta)=if nx==ny{
  (2.0*PI*rand[0],rand[1].powf(1.0/(nx+1.0)))
 }else if rand[0]<0.25{rand[0]*=4.0;sample_first_quadrant(nx,ny,rand)}
 else if rand[0]<0.5{rand[0]=4.0*(0.5-rand[0]);
  let (p,c)=sample_first_quadrant(nx,ny,rand);(PI-p,c)}
 else if rand[0]<0.75{rand[0]=4.0*(rand[0]-0.5);
  let (p,c)=sample_first_quadrant(nx,ny,rand);(PI+p,c)}
 else{rand[0]=4.0*(1.0-rand[0]);
  let (p,c)=sample_first_quadrant(nx,ny,rand);(2.0*PI-p,c)};
 let sin_theta=(1.0-cos_theta*cos_theta).max(0.0).sqrt();
 let h_local=[sin_theta*phi.cos(),sin_theta*phi.sin(),cos_theta];
 let mut h=to_global(h_local,x,y,bsdf.n);
 let hdoti=dot(h,wi);
 if hdoti<0.0{h=neg(h);}
 let wo=add(neg(wi),scale(h,2.0*hdoti));
 if dot(ng,wo)<0.0{return (splat(0.0),wo,0.0,LABEL_NONE,sampled);}
 if bsdf.alpha_x.max(bsdf.alpha_y)<=1e-4{
  (splat(1e6),wo,1e6,LABEL_REFLECT|LABEL_SINGULAR,sampled)
 }else{
  let (e,p)=bsdf_ashikhmin_shirley_eval(bsdf,wi,wo);
  (e,wo,p,LABEL_REFLECT|LABEL_GLOSSY,sampled)}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn exponent(){assert!((roughness_to_exponent(0.5)-6.0).abs()<1e-6);}}
