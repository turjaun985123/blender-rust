//! Motion-blurred triangle vertices/normals and smooth normal.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/geom/motion_triangle.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/geom/motion_triangle.h";
pub const ORIGINAL_LINES: u32 = 260;
pub const STATUS: &str = "written-partial: kernel array fetches for vertex/normal steps";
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
pub struct MotionTriangleInfo{pub verts:[V3;3],pub normals:[V3;3],pub has_motion:bool}
pub fn step_factor(time:f32,num_steps:usize)->(usize,f32){
  if num_steps<=1{return (0,0.0);}
  let x=clampf(time,0.0,1.0)*(num_steps-1)as f32;
  let i=(x.floor()as usize).min(num_steps-2);(i,x-i as f32)}
pub fn verts_for_step(steps:&[[V3;3]],time:f32)->[V3;3]{
  if steps.is_empty(){return [[0.0;3];3];}
  let (i,t)=step_factor(time,steps.len());
  if i+1>=steps.len()||t==0.0{return steps[i];}
  [v3_lerp(steps[i][0],steps[i+1][0],t),v3_lerp(steps[i][1],steps[i+1][1],t),v3_lerp(steps[i][2],steps[i+1][2],t)]}
pub fn normals_for_step(steps:&[[V3;3]],time:f32)->[V3;3]{
  let v=verts_for_step(steps,time);
  [v3_norm(v[0]),v3_norm(v[1]),v3_norm(v[2])]}
pub fn compute_info(vert_steps:&[[V3;3]],normal_steps:&[[V3;3]],time:f32)->MotionTriangleInfo{
  MotionTriangleInfo{verts:verts_for_step(vert_steps,time),
    normals:if normal_steps.is_empty(){let v=verts_for_step(vert_steps,time);
      let n=face_normal(v);[n,n,n]}else{normals_for_step(normal_steps,time)},
    has_motion:vert_steps.len()>1}}
pub fn face_normal(v:[V3;3])->V3{v3_norm(v3_cross(v3_sub(v[1],v[0]),v3_sub(v[2],v[0])))}
pub fn smooth_normal(normals:[V3;3],u:f32,v:f32)->V3{
  let w=1.0-u-v;
  v3_norm(v3_add(v3_add(v3_scale(normals[0],w),v3_scale(normals[1],u)),v3_scale(normals[2],v)))}
pub fn vertices_and_normals(vert_steps:&[[V3;3]],normal_steps:&[[V3;3]],time:f32)->([V3;3],[V3;3]){
  let info=compute_info(vert_steps,normal_steps,time);(info.verts,info.normals)}
#[cfg(test)]mod tests{use super::*;
#[test]fn mt(){let steps=[[[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]],
  [[0.0,0.0,2.0],[1.0,0.0,2.0],[0.0,1.0,2.0]]];
let v=verts_for_step(&steps,0.5);assert_eq!(v[0],[0.0,0.0,1.0]);
assert_eq!(face_normal(steps[0]),[0.0,0.0,1.0]);
assert_eq!(smooth_normal([[0.0,0.0,1.0];3],0.25,0.25),[0.0,0.0,1.0]);}}
