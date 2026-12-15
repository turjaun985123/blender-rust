//! Ray intersection against motion-blurred triangle at shutter time.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/geom/motion_triangle_intersect.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/geom/motion_triangle_intersect.h";
pub const ORIGINAL_LINES: u32 = 127;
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

pub fn triangle_intersect_verts(v:[V3;3],ray_p:V3,ray_d:V3,tmin:f32,tmax:f32)->Option<(f32,f32,f32)>{
  let e1=v3_sub(v[1],v[0]);let e2=v3_sub(v[2],v[0]);
  let pv=v3_cross(ray_d,e2);let det=v3_dot(e1,pv);
  if det.abs()<1e-12{return None;}
  let inv=1.0/det;let tv=v3_sub(ray_p,v[0]);
  let u=v3_dot(tv,pv)*inv;if !(0.0..=1.0).contains(&u){return None;}
  let qv=v3_cross(tv,e1);let w=v3_dot(ray_d,qv)*inv;
  if w<0.0||u+w>1.0{return None;}
  let t=v3_dot(e2,qv)*inv;
  if t>=tmin&&t<=tmax{Some((t,u,w))}else{None}}
pub fn verts_at_time(steps:&[[V3;3]],time:f32)->[V3;3]{
  if steps.is_empty(){return [[0.0;3];3];}
  if steps.len()==1{return steps[0];}
  let x=clampf(time,0.0,1.0)*(steps.len()-1)as f32;
  let i=(x.floor()as usize).min(steps.len()-2);let t=x-i as f32;
  [v3_lerp(steps[i][0],steps[i+1][0],t),v3_lerp(steps[i][1],steps[i+1][1],t),v3_lerp(steps[i][2],steps[i+1][2],t)]}
pub fn motion_triangle_intersect(steps:&[[V3;3]],time:f32,ray_p:V3,ray_d:V3,tmin:f32,tmax:f32)->Option<(f32,f32,f32)>{
  triangle_intersect_verts(verts_at_time(steps,time),ray_p,ray_d,tmin,tmax)}
pub fn motion_triangle_intersect_local(steps:&[[V3;3]],time:f32,ray_p:V3,ray_d:V3,tmax:f32)->Option<(f32,f32,f32)>{
  motion_triangle_intersect(steps,time,ray_p,ray_d,0.0,tmax)}
#[cfg(test)]mod tests{use super::*;
#[test]fn hit(){let steps=[[[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]],
  [[0.0,0.0,1.0],[1.0,0.0,1.0],[0.0,1.0,1.0]]];
let h=motion_triangle_intersect(&steps,0.5,[0.25,0.25,3.0],[0.0,0.0,-1.0],0.0,10.0).unwrap();
assert!((h.0-2.5).abs()<1e-5);
assert!(motion_triangle_intersect(&steps,0.0,[2.0,2.0,3.0],[0.0,0.0,-1.0],0.0,10.0).is_none());}}
