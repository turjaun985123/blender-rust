//! Motion-blurred curve key interpolation between shutter steps.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/geom/motion_curve.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/geom/motion_curve.h";
pub const ORIGINAL_LINES: u32 = 142;
pub const STATUS: &str = "written";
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

pub fn step_lerp_factor(time:f32,num_steps:usize)->(usize,f32){
  if num_steps<=1{return (0,0.0);}
  let x=clampf(time,0.0,1.0)*(num_steps-1)as f32;
  let i=(x.floor()as usize).min(num_steps-2);(i,x-i as f32)}
/// Keys for one shutter step, linearly interpolated between stored steps.
/// `steps` is step-major: steps[s][key].
pub fn keys_for_step_linear(steps:&[Vec<V4>],time:f32)->Vec<V4>{
  if steps.is_empty(){return Vec::new();}
  let (i,t)=step_lerp_factor(time,steps.len());
  if t==0.0||i+1>=steps.len(){return steps[i].clone();}
  steps[i].iter().zip(steps[i+1].iter()).map(|(a,b)|{
    [a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t,a[2]+(b[2]-a[2])*t,a[3]+(b[3]-a[3])*t]}).collect()}
pub fn keys_linear(steps:&[Vec<V4>],time:f32)->Vec<V4>{keys_for_step_linear(steps,time)}
/// Non-linear (Catmull-Rom in time) variant used when enough steps exist.
pub fn keys_for_step(steps:&[Vec<V4>],time:f32)->Vec<V4>{
  if steps.len()<4{return keys_for_step_linear(steps,time);}
  let (i,t)=step_lerp_factor(time,steps.len());
  let get=|s:i32|->&Vec<V4>{&steps[s.clamp(0,steps.len()as i32-1)as usize]};
  let (p0,p1,p2,p3)=(get(i as i32-1),get(i as i32),get(i as i32+1),get(i as i32+2));
  let (t2,t3)=(t*t,t*t*t);
  let w=[0.5*(-t+2.0*t2-t3),0.5*(2.0-5.0*t2+3.0*t3),0.5*(t+4.0*t2-3.0*t3),0.5*(-t2+t3)];
  (0..p1.len()).map(|k|{let mut r=[0.0;4];
    for (wi,src) in w.iter().zip([p0,p1,p2,p3]){for j in 0..4{r[j]+=src[k][j]*wi;}}r}).collect()}
#[cfg(test)]mod tests{use super::*;
#[test]fn keys(){let steps=vec![vec![[0.0,0.0,0.0,0.1]],vec![[2.0,0.0,0.0,0.3]]];
let k=keys_for_step_linear(&steps,0.5);assert_eq!(k[0],[1.0,0.0,0.0,0.2]);
assert_eq!(keys_for_step(&steps,0.0)[0][0],0.0);}}
