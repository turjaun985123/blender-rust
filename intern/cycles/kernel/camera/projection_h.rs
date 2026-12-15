//! Rust port of upstream Blender file `intern/cycles/kernel/camera/projection.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/camera/projection.h";
pub const ORIGINAL_LINES: u32 = 382;
pub const STATUS: &str = "written-partial: dual-number (differential) overloads omitted";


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
pub type Vec2=[f32;2]; pub type Vec4=[f32;4];
#[derive(Clone,Copy,PartialEq,Debug)] pub enum PanoramaType{
 Equirectangular,EquiangularCubemapFace,Mirrorball,FisheyeEquidistant,
 FisheyeLensPolynomial,CentralCylindrical,FisheyeEquisolid}
#[derive(Clone,Copy,Debug)] pub struct PanoramaCam{
 pub ty:PanoramaType,pub equirectangular_range:Vec4,pub central_cylindrical_range:Vec4,
 pub fisheye_fov:f32,pub fisheye_lens:f32,pub sensorwidth:f32,pub sensorheight:f32,
 pub fisheye_lens_polynomial_bias:f32,pub fisheye_lens_polynomial_coefficients:Vec4,
 pub interocular_offset:f32,pub pole_merge_angle_from:f32,pub pole_merge_angle_to:f32,
 pub convergence_distance:f32}
fn spherical_to_direction(theta:f32,phi:f32)->Vec3{
 [theta.sin()*phi.cos(),theta.sin()*phi.sin(),theta.cos()]}
pub fn direction_to_equirectangular_range(dir:Vec3,range:Vec4)->Vec2{
 if len2(dir)==0.0{return [0.0,0.0];}
 [(dir[1].atan2(dir[0])-range[1])/range[0],
  ((dir[2]/len(dir)).clamp(-1.0,1.0).acos()-range[3])/range[2]]}
pub fn equirectangular_range_to_direction(u:f32,v:f32,range:Vec4)->Vec3{
 spherical_to_direction(range[2]*v+range[3],range[0]*u+range[1])}
const EQUI_RANGE:Vec4=[-2.0*PI,PI,-PI,PI];
pub fn direction_to_equirectangular(dir:Vec3)->Vec2{
 direction_to_equirectangular_range(dir,EQUI_RANGE)}
pub fn equirectangular_to_direction(u:f32,v:f32)->Vec3{
 equirectangular_range_to_direction(u,v,EQUI_RANGE)}
fn inverse_lerp(a:f32,b:f32,x:f32)->f32{(x-a)/(b-a)}
pub fn direction_to_central_cylindrical(dir:Vec3,range:Vec4)->Vec2{
 let z=dir[2]/(dir[0]*dir[0]+dir[1]*dir[1]).sqrt();
 let theta=dir[1].atan2(dir[0]);
 [inverse_lerp(range[0],range[1],theta),inverse_lerp(range[2],range[3],z)]}
pub fn central_cylindrical_to_direction(u:f32,v:f32,range:Vec4)->Vec3{
 let theta=mix(range[0],range[1],u);let z=mix(range[2],range[3],v);
 [theta.cos(),theta.sin(),z]}
pub fn fisheye_to_direction(theta:f32,u:f32,v:f32,r:f32)->Vec3{
 let mut phi=if r>0.0{(u/r).clamp(-1.0,1.0).acos()}else{0.0};
 if v<0.0{phi=-phi;}
 [theta.cos(),-phi.cos()*theta.sin(),phi.sin()*theta.sin()]}
fn norm2(a:Vec2)->Vec2{let l=(a[0]*a[0]+a[1]*a[1]).sqrt();
 if l>0.0{[a[0]/l,a[1]/l]}else{[0.0,0.0]}}
pub fn direction_to_fisheye_equidistant(dir:Vec3,fov:f32)->Vec2{
 let r=(dir[1]*dir[1]+dir[2]*dir[2]).sqrt().atan2(dir[0])/fov;
 let n=norm2([dir[1],dir[2]]);
 [0.5-r*n[0],r*n[1]+0.5]}
pub fn fisheye_equidistant_to_direction(u:f32,v:f32,fov:f32)->Vec3{
 let (u,v)=((u-0.5)*2.0,(v-0.5)*2.0);
 let r=(u*u+v*v).sqrt();
 if r>1.0{return [0.0;3];}
 fisheye_to_direction(r*fov*0.5,u,v,r)}
pub fn direction_to_fisheye_equisolid(dir:Vec3,lens:f32,width:f32,height:f32)->Vec2{
 let theta=dir[0].clamp(-1.0,1.0).acos();
 let r=2.0*lens*(theta*0.5).sin();
 let n=norm2([dir[1],dir[2]]);
 [0.5-r*n[0]/width,r*n[1]/height+0.5]}
pub fn fisheye_equisolid_to_direction(u:f32,v:f32,lens:f32,fov:f32,width:f32,height:f32)->Vec3{
 let (u,v)=((u-0.5)*width,(v-0.5)*height);
 let rmax=2.0*lens*(fov*0.25).sin();
 let r=(u*u+v*v).sqrt();
 if r>rmax{return [0.0;3];}
 let theta=2.0*(r/(2.0*lens)).clamp(-1.0,1.0).asin();
 fisheye_to_direction(theta,u,v,r)}
pub fn fisheye_lens_polynomial_to_direction(u:f32,v:f32,coeff0:f32,coeffs:Vec4,
  fov:f32,width:f32,height:f32)->Vec3{
 let (u,v)=((u-0.5)*width,(v-0.5)*height);
 let r=(u*u+v*v).sqrt();let r2=r*r;
 let theta=-(coeff0+coeffs[0]*r+coeffs[1]*r2+coeffs[2]*r2*r+coeffs[3]*r2*r2);
 if theta.abs()>0.5*fov{return [0.0;3];}
 fisheye_to_direction(theta,u,v,r)}
pub fn direction_to_fisheye_lens_polynomial(dir:Vec3,coeff0:f32,coeffs:Vec4,
  width:f32,height:f32)->Vec2{
 let theta=-dir[0].clamp(-1.0,1.0).acos();
 let mut r=(theta-coeff0)/coeffs[0];
 let diff=[coeffs[0],2.0*coeffs[1],3.0*coeffs[2],4.0*coeffs[3]];
 for _ in 0..20{
  let old=r;let r2=r*r;
  let f=theta-(coeff0+coeffs[0]*r+coeffs[1]*r2+coeffs[2]*r2*r+coeffs[3]*r2*r2);
  let df=diff[0]+diff[1]*r+diff[2]*r2+diff[3]*r2*r;
  r+=f/df;
  if (r-old).abs()<1e-6{break;}
 }
 let n=norm2([dir[1],dir[2]]);
 [0.5-r*n[0]/width,r*n[1]/height+0.5]}
pub fn mirrorball_to_direction(u:f32,v:f32)->Vec3{
 let x=2.0*u-1.0;let z=2.0*v-1.0;
 if x*x+z*z>1.0{return [0.0;3];}
 let dir=[x,-(1.0-x*x-z*z).max(0.0).sqrt(),z];
 let i=[0.0,-1.0,0.0];
 sub(scale(dir,2.0*dot(dir,i)),i)}
pub fn direction_to_mirrorball(mut dir:Vec3)->Vec2{
 dir[1]-=1.0;
 let div=2.0*(-0.5*dir[1]).max(0.0).sqrt();
 if div>0.0{dir=scale(dir,1.0/div);}
 [0.5*(dir[0]+1.0),0.5*(dir[2]+1.0)]}
pub fn equiangular_cubemap_face_to_direction(u:f32,v:f32)->Vec3{
 let u=((0.5-u)*FRAC_PI_2).tan();let v=((v-0.5)*FRAC_PI_2).tan();
 norm([1.0,u,v])}
pub fn direction_to_equiangular_cubemap_face(dir:Vec3)->Vec2{
 [0.5-dir[1].atan2(dir[0])*2.0/PI,dir[2].atan2(dir[0])*2.0/PI+0.5]}
pub fn panorama_to_direction(cam:&PanoramaCam,u:f32,v:f32)->Vec3{
 match cam.ty{
  PanoramaType::Equirectangular=>equirectangular_range_to_direction(u,v,cam.equirectangular_range),
  PanoramaType::EquiangularCubemapFace=>equiangular_cubemap_face_to_direction(u,v),
  PanoramaType::Mirrorball=>mirrorball_to_direction(u,v),
  PanoramaType::FisheyeEquidistant=>fisheye_equidistant_to_direction(u,v,cam.fisheye_fov),
  PanoramaType::FisheyeLensPolynomial=>fisheye_lens_polynomial_to_direction(u,v,
    cam.fisheye_lens_polynomial_bias,cam.fisheye_lens_polynomial_coefficients,
    cam.fisheye_fov,cam.sensorwidth,cam.sensorheight),
  PanoramaType::CentralCylindrical=>central_cylindrical_to_direction(u,v,cam.central_cylindrical_range),
  PanoramaType::FisheyeEquisolid=>fisheye_equisolid_to_direction(u,v,cam.fisheye_lens,
    cam.fisheye_fov,cam.sensorwidth,cam.sensorheight)}}
pub fn direction_to_panorama(cam:&PanoramaCam,dir:Vec3)->Vec2{
 match cam.ty{
  PanoramaType::Equirectangular=>direction_to_equirectangular_range(dir,cam.equirectangular_range),
  PanoramaType::EquiangularCubemapFace=>direction_to_equiangular_cubemap_face(dir),
  PanoramaType::Mirrorball=>direction_to_mirrorball(dir),
  PanoramaType::FisheyeEquidistant=>direction_to_fisheye_equidistant(dir,cam.fisheye_fov),
  PanoramaType::FisheyeLensPolynomial=>direction_to_fisheye_lens_polynomial(dir,
    cam.fisheye_lens_polynomial_bias,cam.fisheye_lens_polynomial_coefficients,
    cam.sensorwidth,cam.sensorheight),
  PanoramaType::CentralCylindrical=>direction_to_central_cylindrical(dir,cam.central_cylindrical_range),
  PanoramaType::FisheyeEquisolid=>direction_to_fisheye_equisolid(dir,cam.fisheye_lens,
    cam.sensorwidth,cam.sensorheight)}}
/// Spherical stereo: lateral offset faded near poles, convergence re-aim.
pub fn spherical_stereo_transform(cam:&PanoramaCam,p:&mut Vec3,d:&mut Vec3){
 let mut offset=cam.interocular_offset;
 debug_assert!(offset!=0.0);
 if cam.pole_merge_angle_to>0.0{
  let altitude=d[2].clamp(-1.0,1.0).asin().abs();
  if altitude>cam.pole_merge_angle_to{offset=0.0;}
  else if altitude>cam.pole_merge_angle_from{
   let fac=(altitude-cam.pole_merge_angle_from)
     /(cam.pole_merge_angle_to-cam.pole_merge_angle_from);
   offset*=(fac*FRAC_PI_2).cos();
  }
 }
 let side=norm(cross(*d,[0.0,0.0,1.0]));
 let stereo=scale(side,offset);
 *p=add(*p,stereo);
 if cam.convergence_distance!=f32::MAX{
  *d=norm(sub(scale(*d,cam.convergence_distance),stereo));
 }}
#[cfg(test)]mod tests{use super::*;
 #[test]fn roundtrip(){let d=equirectangular_to_direction(0.25,0.5);
  let uv=direction_to_equirectangular(d);
  assert!((uv[0]-0.25).abs()<1e-5&&(uv[1]-0.5).abs()<1e-5);
  assert_eq!(fisheye_equidistant_to_direction(0.0,0.0,PI),[0.0;3]);}}
