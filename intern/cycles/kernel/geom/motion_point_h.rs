//! Motion-blurred point position interpolation.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/geom/motion_point.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/geom/motion_point.h";
pub const ORIGINAL_LINES: u32 = 73;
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

pub fn offset_for_step(num_verts:usize,step:usize)->usize{step*num_verts}
pub fn point_for_step(steps:&[V4],time:f32)->V4{
  if steps.is_empty(){return [0.0;4];}
  if steps.len()==1{return steps[0];}
  let x=clampf(time,0.0,1.0)*(steps.len()-1)as f32;
  let i=(x.floor()as usize).min(steps.len()-2);let t=x-i as f32;
  let (a,b)=(steps[i],steps[i+1]);
  [a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t,a[2]+(b[2]-a[2])*t,a[3]+(b[3]-a[3])*t]}
pub fn motion_point(all_steps:&[V4],num_verts:usize,prim:usize,time:f32,has_motion:bool)->V4{
  if !has_motion||num_verts==0{return all_steps.get(prim).copied().unwrap_or([0.0;4]);}
  let steps:Vec<V4>=all_steps.chunks(num_verts).filter_map(|c|c.get(prim).copied()).collect();
  point_for_step(&steps,time)}
#[cfg(test)]mod tests{use super::*;
#[test]fn mp(){assert_eq!(offset_for_step(10,2),20);
assert_eq!(point_for_step(&[[0.0,0.0,0.0,1.0],[2.0,0.0,0.0,1.0]],0.5),[1.0,0.0,0.0,1.0]);
assert_eq!(motion_point(&[[1.0,2.0,3.0,1.0]],1,0,0.5,false),[1.0,2.0,3.0,1.0]);}}
