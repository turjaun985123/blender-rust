//! Shader setup for motion-blurred triangle: position, normals, derivatives.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/geom/motion_triangle_shader.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/geom/motion_triangle_shader.h";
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

#[derive(Clone,Copy,Debug,Default)]
pub struct MotionShaderData{pub p:V3,pub ng:V3,pub n:V3,pub dpdu:V3,pub dpdv:V3,pub u:f32,pub v:f32}
pub fn setup(verts:[V3;3],normals:[V3;3],u:f32,v:f32)->MotionShaderData{
  let w=1.0-u-v;
  let p=v3_add(v3_add(v3_scale(verts[0],w),v3_scale(verts[1],u)),v3_scale(verts[2],v));
  let ng=v3_norm(v3_cross(v3_sub(verts[1],verts[0]),v3_sub(verts[2],verts[0])));
  let n=v3_norm(v3_add(v3_add(v3_scale(normals[0],w),v3_scale(normals[1],u)),v3_scale(normals[2],v)));
  MotionShaderData{p,ng,n,dpdu:v3_sub(verts[1],verts[0]),dpdv:v3_sub(verts[2],verts[0]),u,v}}
pub fn setup_at_time(vert_steps:&[[V3;3]],normal_steps:&[[V3;3]],time:f32,u:f32,v:f32)->MotionShaderData{
  let pick=|steps:&[[V3;3]]|->[V3;3]{
    if steps.is_empty(){return [[0.0;3];3];}
    if steps.len()==1{return steps[0];}
    let x=clampf(time,0.0,1.0)*(steps.len()-1)as f32;
    let i=(x.floor()as usize).min(steps.len()-2);let t=x-i as f32;
    [v3_lerp(steps[i][0],steps[i+1][0],t),v3_lerp(steps[i][1],steps[i+1][1],t),v3_lerp(steps[i][2],steps[i+1][2],t)]};
  setup(pick(vert_steps),pick(normal_steps),u,v)}
#[cfg(test)]mod tests{use super::*;
#[test]fn sd(){let v=[[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]];
let sd=setup(v,[[0.0,0.0,1.0];3],0.25,0.25);
assert_eq!(sd.p,[0.25,0.25,0.0]);assert_eq!(sd.ng,[0.0,0.0,1.0]);assert_eq!(sd.dpdu,[1.0,0.0,0.0]);}}
