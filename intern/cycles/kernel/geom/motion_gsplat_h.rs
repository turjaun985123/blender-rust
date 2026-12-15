//! Motion-blurred Gaussian splats: interpolated center/rotation/scale/radiance/opacity.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/geom/motion_gsplat.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/geom/motion_gsplat.h";
pub const ORIGINAL_LINES: u32 = 300;
pub const STATUS: &str = "written-partial: attribute offset resolution in kernel arrays";
pub type V2=[f32;2]; pub type V3=[f32;3]; pub type V4=[f32;4];
pub fn v3_add(a:V3,b:V3)->V3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn v3_sub(a:V3,b:V3)->V3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn v3_scale(a:V3,s:f32)->V3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn v3_dot(a:V3,b:V3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn v3_cross(a:V3,b:V3)->V3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn v3_len(a:V3)->f32{v3_dot(a,a).sqrt()}
pub fn v3_norm(a:V3)->V3{let l=v3_len(a);if l>0.0{v3_scale(a,1.0/l)}else{[0.0;3]}}
pub fn v3_lerp(a:V3,b:V3,t:f32)->V3{[a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t,a[2]+(b[2]-a[2])*t]}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{if x<lo{lo}else if x>hi{hi}else{x}}
pub fn average3(a:V3)->f32{(a[0]+a[1]+a[2])/3.0}

#[derive(Clone,Copy,Debug,Default)]
pub struct GSplatMotionInfo{pub center:V3,pub rotation:V4,pub scale:V3,pub radiance_base:V4,pub opacity:f32}
pub fn attr_offset(base:i32,has_motion:bool,step:usize,num:usize)->i32{
  if has_motion{base+(step*num)as i32}else{base}}
pub fn step_factor(time:f32,num_steps:usize)->(usize,f32){
  if num_steps<=1{return (0,0.0);}
  let x=clampf(time,0.0,1.0)*(num_steps-1)as f32;
  let i=(x.floor()as usize).min(num_steps-2);(i,x-i as f32)}
pub fn quat_slerp(a:V4,b:V4,t:f32)->V4{
  let mut bb=b;let mut dot=a[0]*b[0]+a[1]*b[1]+a[2]*b[2]+a[3]*b[3];
  if dot<0.0{bb=[-b[0],-b[1],-b[2],-b[3]];dot=-dot;}
  if dot>0.9995{let r=[a[0]+(bb[0]-a[0])*t,a[1]+(bb[1]-a[1])*t,a[2]+(bb[2]-a[2])*t,a[3]+(bb[3]-a[3])*t];
    let l=(r[0]*r[0]+r[1]*r[1]+r[2]*r[2]+r[3]*r[3]).sqrt();
    return if l>0.0{[r[0]/l,r[1]/l,r[2]/l,r[3]/l]}else{a};}
  let theta=dot.acos();let s=theta.sin();
  let wa=((1.0-t)*theta).sin()/s;let wb=(t*theta).sin()/s;
  [a[0]*wa+bb[0]*wb,a[1]*wa+bb[1]*wb,a[2]*wa+bb[2]*wb,a[3]*wa+bb[3]*wb]}
pub fn motion_point(steps:&[V4],time:f32)->V4{
  if steps.is_empty(){return [0.0;4];}
  let (i,t)=step_factor(time,steps.len());
  if i+1>=steps.len(){return steps[i];}
  let (a,b)=(steps[i],steps[i+1]);
  [a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t,a[2]+(b[2]-a[2])*t,a[3]+(b[3]-a[3])*t]}
pub fn motion_rotation(steps:&[V4],time:f32)->V4{
  if steps.is_empty(){return [0.0,0.0,0.0,1.0];}
  let (i,t)=step_factor(time,steps.len());
  if i+1>=steps.len(){steps[i]}else{quat_slerp(steps[i],steps[i+1],t)}}
pub fn motion_scale(steps:&[V3],time:f32)->V3{
  if steps.is_empty(){return [1.0;3];}
  let (i,t)=step_factor(time,steps.len());
  if i+1>=steps.len(){steps[i]}else{v3_lerp(steps[i],steps[i+1],t)}}
pub fn motion_opacity(steps:&[f32],time:f32)->f32{
  if steps.is_empty(){return 1.0;}
  let (i,t)=step_factor(time,steps.len());
  if i+1>=steps.len(){steps[i]}else{steps[i]+(steps[i+1]-steps[i])*t}}
pub fn compute_motion_info(centers:&[V4],rotations:&[V4],scales:&[V3],radiance:&[V4],opacities:&[f32],time:f32)->GSplatMotionInfo{
  let c=motion_point(centers,time);
  GSplatMotionInfo{center:[c[0],c[1],c[2]],rotation:motion_rotation(rotations,time),
    scale:motion_scale(scales,time),radiance_base:motion_point(radiance,time),
    opacity:motion_opacity(opacities,time)}}
#[cfg(test)]mod tests{use super::*;
#[test]fn motion(){let info=compute_motion_info(&[[0.0,0.0,0.0,1.0],[2.0,0.0,0.0,1.0]],
  &[[0.0,0.0,0.0,1.0],[0.0,0.0,0.0,1.0]],&[[1.0;3],[3.0;3]],&[[1.0,0.0,0.0,1.0]],&[0.0,1.0],0.5);
assert_eq!(info.center,[1.0,0.0,0.0]);assert_eq!(info.scale,[2.0;3]);assert_eq!(info.opacity,0.5);
assert_eq!(attr_offset(10,false,2,5),10);assert_eq!(attr_offset(10,true,2,5),20);}}
