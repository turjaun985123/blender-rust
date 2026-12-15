//! Rust port of upstream Blender file `intern/cycles/kernel/camera/camera.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/camera/camera.h";
pub const ORIGINAL_LINES: u32 = 745;
pub const STATUS: &str = "written-partial: OSL custom camera, filter/shutter lookup tables, motion-step interpolation and ray differentials are caller-supplied";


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
pub type Vec2=[f32;2]; pub type Vec4=[f32;4];
pub const FILTER_TABLE_SIZE:usize=1024; pub const SHUTTER_TABLE_SIZE:usize=256;
#[derive(Clone,Copy,PartialEq,Debug)] pub enum CameraType{Perspective,Orthographic,Panorama,Custom}
/// Row-major 4x4 projective transform stand-in.
pub type Mat4=[[f32;4];4];
pub fn transform_perspective(m:&Mat4,p:Vec3)->Vec3{
 let mut o=[0.0;4];
 for i in 0..4{o[i]=m[i][0]*p[0]+m[i][1]*p[1]+m[i][2]*p[2]+m[i][3];}
 if o[3]!=0.0&&o[3]!=1.0{[o[0]/o[3],o[1]/o[3],o[2]/o[3]]}else{[o[0],o[1],o[2]]}}
pub fn transform_point(m:&Mat4,p:Vec3)->Vec3{
 [m[0][0]*p[0]+m[0][1]*p[1]+m[0][2]*p[2]+m[0][3],
  m[1][0]*p[0]+m[1][1]*p[1]+m[1][2]*p[2]+m[1][3],
  m[2][0]*p[0]+m[2][1]*p[1]+m[2][2]*p[2]+m[2][3]]}
pub fn transform_direction(m:&Mat4,d:Vec3)->Vec3{
 [m[0][0]*d[0]+m[0][1]*d[1]+m[0][2]*d[2],
  m[1][0]*d[0]+m[1][1]*d[1]+m[1][2]*d[2],
  m[2][0]*d[0]+m[2][1]*d[1]+m[2][2]*d[2]]}
#[derive(Clone,Copy,Debug)] pub struct KernelCamera{
 pub ty:CameraType,pub rastertocamera:Mat4,pub cameratoworld:Mat4,
 pub worldtocamera:Mat4,pub worldtondc:Mat4,pub worldtoraster:Mat4,
 pub perspective_pre:Mat4,pub perspective_post:Mat4,
 pub motion_pass_pre:Mat4,pub motion_pass_post:Mat4,
 pub have_perspective_motion:bool,pub aperturesize:f32,pub focaldistance:f32,
 pub blades:f32,pub bladesrotation:f32,pub inv_aperture_ratio:f32,
 pub nearclip:f32,pub cliplength:f32,pub interocular_offset:f32,
 pub width:f32,pub height:f32,pub shuttertime:f32,
 pub rolling_shutter_type:i32,pub rolling_shutter_duration:f32,
 pub dx:Vec3,pub dy:Vec3,pub differential_scale:f32}
#[derive(Clone,Copy,Debug)] pub struct Ray{pub p:Vec3,pub d:Vec3,pub tmin:f32,
 pub tmax:f32,pub time:f32,pub dp:f32,pub dd:f32}
/// Regular polygon aperture sample (bokeh blades).
pub fn regular_polygon_sample(blades:f32,rotation:f32,rand:Vec2)->Vec2{
 let n=blades.max(3.0);
 let sector=(rand[0]*n).floor();
 let frac=rand[0]*n-sector;
 let a0=rotation+sector*2.0*PI/n;let a1=rotation+(sector+1.0)*2.0*PI/n;
 let r=rand[1].sqrt();
 let p0=[a0.cos(),a0.sin()];let p1=[a1.cos(),a1.sin()];
 [r*mix(p0[0],p1[0],frac),r*mix(p0[1],p1[1],frac)]}
pub fn camera_sample_aperture(cam:&KernelCamera,rand:Vec2)->Vec2{
 let mut bokeh=if cam.blades==0.0{sample_uniform_disk(rand)}
  else{regular_polygon_sample(cam.blades,cam.bladesrotation,rand)};
 bokeh[0]*=cam.inv_aperture_ratio; bokeh}
fn interp3(a:Vec3,b:Vec3,t:f32)->Vec3{mix3(a,b,t)}
pub fn camera_sample_perspective(cam:&KernelCamera,raster_xy:Vec2,rand_lens:Vec2,
  ray:&mut Ray)->Spectrum{
 let raster=[raster_xy[0],raster_xy[1],0.0];
 let mut pcamera=transform_perspective(&cam.rastertocamera,raster);
 if cam.have_perspective_motion{
  if ray.time<0.5{
   let pre=transform_perspective(&cam.perspective_pre,raster);
   pcamera=interp3(pre,pcamera,ray.time*2.0);
  }else{
   let post=transform_perspective(&cam.perspective_post,raster);
   pcamera=interp3(pcamera,post,(ray.time-0.5)*2.0);
  }}
 let mut p=[0.0;3];let mut d=pcamera;
 if cam.aperturesize>0.0{
  let lens=scale2(camera_sample_aperture(cam,rand_lens),cam.aperturesize);
  let ft=cam.focaldistance/d[2];
  let pfocus=scale(d,ft);
  p=[lens[0],lens[1],0.0];
  d=norm(sub(pfocus,p));
 }
 p=transform_point(&cam.cameratoworld,p);
 d=norm(transform_direction(&cam.cameratoworld,d));
 ray.p=p;ray.d=d;ray.dp=0.0;
 let dcenter=transform_direction(&cam.cameratoworld,pcamera);
 let dn=norm(dcenter);
 ray.dd=len(sub(norm(add(dcenter,cam.dx)),dn))*cam.differential_scale;
 let z_inv=1.0/norm(pcamera)[2];
 let nearclip=cam.nearclip*z_inv;
 ray.p=add(ray.p,scale(ray.d,nearclip));
 ray.dp+=nearclip*ray.dd;
 ray.tmin=0.0;ray.tmax=cam.cliplength*z_inv;
 splat(1.0)}
fn scale2(a:Vec2,s:f32)->Vec2{[a[0]*s,a[1]*s]}
pub fn camera_sample_orthographic(cam:&KernelCamera,raster_xy:Vec2,rand_lens:Vec2,
  ray:&mut Ray)->Spectrum{
 let pcamera=transform_perspective(&cam.rastertocamera,[raster_xy[0],raster_xy[1],0.0]);
 let mut d=[0.0,0.0,1.0];let p;
 if cam.aperturesize>0.0{
  let lens=scale2(camera_sample_aperture(cam,rand_lens),cam.aperturesize);
  let pfocus=scale(d,cam.focaldistance);
  let lens_uvw=[lens[0],lens[1],0.0];
  d=norm(sub(pfocus,lens_uvw));
  p=add(add(pcamera,lens_uvw),scale(d,cam.nearclip/d[2]));
 }else{
  p=add(pcamera,[0.0,0.0,cam.nearclip]);
 }
 ray.p=transform_point(&cam.cameratoworld,p);
 ray.d=norm(transform_direction(&cam.cameratoworld,d));
 ray.dp=len(cam.dx)*cam.differential_scale;ray.dd=0.0;
 ray.tmin=0.0;ray.tmax=cam.cliplength;
 splat(1.0)}
/// Shared tail of panorama/custom sampling: stereo handled by caller hook,
/// world transform, near-clip advance.
pub fn camera_sample_to_ray(cam:&KernelCamera,mut p:Vec3,mut d:Vec3,ray:&mut Ray){
 p=transform_point(&cam.cameratoworld,p);
 d=norm(transform_direction(&cam.cameratoworld,d));
 ray.p=p;ray.d=d;
 ray.p=add(ray.p,scale(ray.d,cam.nearclip));
 ray.tmin=0.0;ray.tmax=cam.cliplength;}
/// Panorama ray given the direction mapping (projection module) as a closure.
pub fn camera_sample_panorama<F>(cam:&KernelCamera,raster:Vec2,rand_lens:Vec2,
  ray:&mut Ray,panorama_dir:F)->Spectrum
 where F:Fn(f32,f32)->Vec3{
 let pc=transform_perspective(&cam.rastertocamera,[raster[0],raster[1],0.0]);
 let mut d=panorama_dir(pc[0],pc[1]);
 if len2(d)==0.0{return splat(0.0);}
 let mut p=[0.0;3];
 if cam.aperturesize>0.0{
  let lens=scale2(camera_sample_aperture(cam,rand_lens),cam.aperturesize);
  let dfocus=norm(d);
  let pfocus=scale(dfocus,cam.focaldistance);
  let u=norm(sub([1.0,0.0,0.0],scale(dfocus,dfocus[0])));
  let v=norm(cross(dfocus,u));
  p=add(scale(u,lens[0]),scale(v,lens[1]));
  d=norm(sub(pfocus,p));
 }
 camera_sample_to_ray(cam,p,d,ray);
 splat(1.0)}
/// Pixel-filter offset + shutter/rolling-shutter time, then dispatch.
/// `filter_lookup`/`shutter_lookup` stand in for the kernel tables;
/// pixel_jitter == f32::MAX selects the filter table, as in the original.
pub fn camera_sample<F,G,H>(cam:&KernelCamera,x:i32,y:i32,filter_uv:Vec2,time:f32,
  lens_uv:Vec2,pixel_jitter:[f32;2],ray:&mut Ray,
  filter_lookup:F,shutter_lookup:G,panorama_dir:H)->Spectrum
 where F:Fn(f32)->f32,G:Fn(f32)->f32,H:Fn(f32,f32)->Vec3{
 let mut raster=[x as f32,y as f32];
 if pixel_jitter[0]==f32::MAX{
  raster[0]+=filter_lookup(filter_uv[0]);
  raster[1]+=filter_lookup(filter_uv[1]);
 }else{
  raster[0]-=pixel_jitter[0];raster[1]-=pixel_jitter[1];
 }
 if cam.shuttertime==-1.0{ray.time=0.5;}
 else{
  ray.time=shutter_lookup(time);
  if cam.rolling_shutter_type!=0{
   let t=1.0-(y as f32)/cam.height;
   let duration=cam.rolling_shutter_duration;
   if duration!=0.0{
    ray.time=(ray.time-0.5)*duration;
    ray.time+=(t-0.5)*(1.0-duration)+0.5;
   }else{ray.time=t;}
  }}
 match cam.ty{
  CameraType::Perspective=>camera_sample_perspective(cam,raster,lens_uv,ray),
  CameraType::Orthographic=>camera_sample_orthographic(cam,raster,lens_uv,ray),
  CameraType::Panorama=>camera_sample_panorama(cam,raster,lens_uv,ray,panorama_dir),
  CameraType::Custom=>splat(0.0)}}
pub fn camera_position(cam:&KernelCamera)->Vec3{
 [cam.cameratoworld[0][3],cam.cameratoworld[1][3],cam.cameratoworld[2][3]]}
fn camera_forward(cam:&KernelCamera)->Vec3{
 [cam.cameratoworld[0][2],cam.cameratoworld[1][2],cam.cameratoworld[2][2]]}
pub fn camera_distance(cam:&KernelCamera,p:Vec3)->f32{
 let camp=camera_position(cam);
 if cam.ty==CameraType::Orthographic{
  dot(sub(p,camp),camera_forward(cam)).abs()
 }else{len(sub(p,camp))}}
pub fn camera_z_depth(cam:&KernelCamera,p:Vec3)->f32{
 if matches!(cam.ty,CameraType::Perspective|CameraType::Orthographic){
  transform_point(&cam.worldtocamera,p)[2]
 }else{len(sub(p,camera_position(cam)))}}
pub fn camera_direction_from_point(cam:&KernelCamera,p:Vec3)->Vec3{
 if cam.ty==CameraType::Orthographic{neg(camera_forward(cam))}
 else{norm(sub(camera_position(cam),p))}}
pub fn camera_world_to_ndc<F>(cam:&KernelCamera,object:i32,mut p:Vec3,
  direction_to_panorama:F)->Vec3 where F:Fn(Vec3)->Vec2{
 if matches!(cam.ty,CameraType::Perspective|CameraType::Orthographic){
  if object<0&&cam.ty==CameraType::Perspective{p=add(p,camera_position(cam));}
  return transform_perspective(&cam.worldtondc,p);
 }
 p=if object>=0{norm(transform_point(&cam.worldtocamera,p))}
   else{norm(transform_direction(&cam.worldtocamera,p))};
 if cam.ty==CameraType::Panorama{
  let uv=direction_to_panorama(p);[uv[0],uv[1],0.0]
 }else{p}}
fn motion_project(cam:&KernelCamera,center:Vec3,pre:Vec3,post:Vec3,
  direction:bool,panorama:&dyn Fn(Vec3)->Vec2)->Vec4{
 let (mut c,mut a,mut b)=(center,pre,post);
 match cam.ty{
  CameraType::Custom=>{
   let f=|m:&Mat4,v:Vec3|norm(if direction{transform_direction(m,v)}
     else{transform_point(m,v)});
   c=f(&cam.worldtocamera,c);a=f(&cam.motion_pass_pre,a);b=f(&cam.motion_pass_post,b);}
  CameraType::Panorama=>{
   let f=|m:&Mat4,v:Vec3|{let d=norm(if direction{transform_direction(m,v)}
      else{transform_point(m,v)});
     let uv=panorama(d);[uv[0]*cam.width,uv[1]*cam.height,0.0]};
   c=f(&cam.worldtocamera,c);a=f(&cam.motion_pass_pre,a);b=f(&cam.motion_pass_post,b);}
  _=>{
   c=transform_perspective(&cam.worldtoraster,c);
   a=transform_perspective(&cam.perspective_pre,a);
   b=transform_perspective(&cam.perspective_post,b);}}
 let pre=sub(a,c);let post=sub(c,b);
 [pre[0],pre[1],post[0],post[1]]}
pub fn camera_motion_vector(cam:&KernelCamera,center:Vec3,pre:Vec3,post:Vec3,
  panorama:&dyn Fn(Vec3)->Vec2)->Vec4{
 motion_project(cam,center,pre,post,false,panorama)}
pub fn camera_motion_vector_direction(cam:&KernelCamera,p:Vec3,d:Vec3,
  panorama:&dyn Fn(Vec3)->Vec2)->Vec4{
 if cam.ty==CameraType::Orthographic{
  // far point keeps rotation finite (original uses 1e4)
  let far=add(p,scale(d,1e4));
  return motion_project(cam,far,far,far,false,panorama);
 }
 motion_project(cam,d,d,d,true,panorama)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn aperture_disk(){let cam=KernelCamera{ty:CameraType::Perspective,
  rastertocamera:[[0.0;4];4],cameratoworld:[[0.0;4];4],worldtocamera:[[0.0;4];4],
  worldtondc:[[0.0;4];4],worldtoraster:[[0.0;4];4],perspective_pre:[[0.0;4];4],
  perspective_post:[[0.0;4];4],motion_pass_pre:[[0.0;4];4],motion_pass_post:[[0.0;4];4],
  have_perspective_motion:false,aperturesize:0.0,focaldistance:1.0,blades:0.0,
  bladesrotation:0.0,inv_aperture_ratio:1.0,nearclip:0.1,cliplength:100.0,
  interocular_offset:0.0,width:64.0,height:64.0,shuttertime:-1.0,
  rolling_shutter_type:0,rolling_shutter_duration:0.0,dx:[0.0;3],dy:[0.0;3],
  differential_scale:1.0};
  let b=camera_sample_aperture(&cam,[0.25,0.0]);
  assert!((b[0]-0.5).abs()<1e-6);}}
