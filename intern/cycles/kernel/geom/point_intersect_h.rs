//! Point (sphere) ray intersection and shader setup.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/geom/point_intersect.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/geom/point_intersect.h";
pub const ORIGINAL_LINES: u32 = 143;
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

/// Ray vs sphere stored as (center, radius); optional backface culling
/// keeps only entry hits when enabled.
pub fn point_intersect_test(point:V4,ray_p:V3,ray_d:V3,tmin:f32,tmax:f32,backface_culling:bool)->Option<f32>{
  let center=[point[0],point[1],point[2]];let radius=point[3];
  let oc=v3_sub(ray_p,center);
  let a=v3_dot(ray_d,ray_d);if a==0.0{return None;}
  let b=2.0*v3_dot(oc,ray_d);let c=v3_dot(oc,oc)-radius*radius;
  let disc=b*b-4.0*a*c;if disc<0.0{return None;}
  let sq=disc.sqrt();let t0=(-b-sq)/(2.0*a);let t1=(-b+sq)/(2.0*a);
  if backface_culling{
    if t0>=tmin&&t0<=tmax{Some(t0)}else{None}}
  else if t0>=tmin&&t0<=tmax{Some(t0)}
  else if t1>=tmin&&t1<=tmax{Some(t1)}else{None}}
#[derive(Clone,Copy,Debug,Default)]
pub struct PointShaderData{pub p:V3,pub n:V3,pub ng:V3}
pub fn point_shader_setup(point:V4,t:f32,ray_p:V3,ray_d:V3)->PointShaderData{
  let p=v3_add(ray_p,v3_scale(ray_d,t));
  let center=[point[0],point[1],point[2]];
  let n=v3_norm(v3_sub(p,center));
  PointShaderData{p,n,ng:n}}
#[cfg(test)]mod tests{use super::*;
#[test]fn sphere(){let pt=[0.0,0.0,0.0,1.0];
assert_eq!(point_intersect_test(pt,[0.0,0.0,3.0],[0.0,0.0,-1.0],0.0,10.0,true),Some(2.0));
assert_eq!(point_intersect_test(pt,[0.0,0.0,0.0],[0.0,0.0,-1.0],0.0,10.0,true),None);
assert_eq!(point_intersect_test(pt,[0.0,0.0,0.0],[0.0,0.0,-1.0],0.0,10.0,false),Some(1.0));
let sd=point_shader_setup(pt,2.0,[0.0,0.0,3.0],[0.0,0.0,-1.0]);assert_eq!(sd.n,[0.0,0.0,1.0]);}}
