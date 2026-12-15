//! Triangle ray intersection and shader setup.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/geom/triangle_intersect.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/geom/triangle_intersect.h";
pub const ORIGINAL_LINES: u32 = 190;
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

pub fn triangle_intersect(v:[V3;3],ray_p:V3,ray_d:V3,tmin:f32,tmax:f32)->Option<(f32,f32,f32)>{
  let e1=v3_sub(v[1],v[0]);let e2=v3_sub(v[2],v[0]);
  let pv=v3_cross(ray_d,e2);let det=v3_dot(e1,pv);
  if det.abs()<1e-12{return None;}
  let inv=1.0/det;let tv=v3_sub(ray_p,v[0]);
  let u=v3_dot(tv,pv)*inv;if !(0.0..=1.0).contains(&u){return None;}
  let qv=v3_cross(tv,e1);let w=v3_dot(ray_d,qv)*inv;
  if w<0.0||u+w>1.0{return None;}
  let t=v3_dot(e2,qv)*inv;
  if t>=tmin&&t<=tmax{Some((t,u,w))}else{None}}
pub fn triangle_intersect_local(v:[V3;3],ray_p:V3,ray_d:V3,tmax:f32)->Option<(f32,f32,f32)>{
  triangle_intersect(v,ray_p,ray_d,0.0,tmax)}
pub fn point_from_uv(v:[V3;3],u:f32,w:f32)->V3{
  v3_add(v3_add(v3_scale(v[0],1.0-u-w),v3_scale(v[1],u)),v3_scale(v[2],w))}
#[derive(Clone,Copy,Debug,Default)]
pub struct TriangleShaderData{pub p:V3,pub ng:V3,pub n:V3,pub dpdu:V3,pub dpdv:V3}
pub fn shader_setup(v:[V3;3],normals:[V3;3],u:f32,w:f32)->TriangleShaderData{
  let ng=v3_norm(v3_cross(v3_sub(v[1],v[0]),v3_sub(v[2],v[0])));
  let n=v3_norm(point_from_uv(normals,u,w));
  TriangleShaderData{p:point_from_uv(v,u,w),ng,n,
    dpdu:v3_sub(v[1],v[0]),dpdv:v3_sub(v[2],v[0])}}
#[cfg(test)]mod tests{use super::*;
#[test]fn hit(){let v=[[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]];
let h=triangle_intersect(v,[0.25,0.25,1.0],[0.0,0.0,-1.0],0.0,10.0).unwrap();
assert_eq!(h.0,1.0);assert!((h.1-0.25).abs()<1e-6);
assert!(triangle_intersect(v,[2.0,2.0,1.0],[0.0,0.0,-1.0],0.0,10.0).is_none());
let sd=shader_setup(v,[[0.0,0.0,1.0];3],0.25,0.25);assert_eq!(sd.p,[0.25,0.25,0.0]);}}
