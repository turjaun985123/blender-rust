//! Primitive attributes, UV, tangent, motion vectors and reflection projection.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/geom/primitive.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/geom/primitive.h";
pub const ORIGINAL_LINES: u32 = 356;
pub const STATUS: &str = "written-partial: attribute-map fetches per primitive type, ptex lookup";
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(i32)]
pub enum PrimitiveType{Triangle=0,Curve=1,Point=2,Volume=3,GSplat=4}
pub fn surface_attribute(values:[f32;3],u:f32,v:f32)->f32{
  values[0]*(1.0-u-v)+values[1]*u+values[2]*v}
pub fn is_volume_attribute(prim_type:PrimitiveType)->bool{prim_type==PrimitiveType::Volume}
pub fn volume_attribute(value:V4)->V4{value}
pub fn primitive_uv(uvs:[V2;3],u:f32,v:f32)->V3{
  let w=1.0-u-v;
  [uvs[0][0]*w+uvs[1][0]*u+uvs[2][0]*v,uvs[0][1]*w+uvs[1][1]*u+uvs[2][1]*v,0.0]}
pub fn primitive_tangent(dpdu:V3,normal:V3)->V3{
  v3_norm(v3_sub(dpdu,v3_scale(normal,v3_dot(dpdu,normal))))}
pub fn motion_position(p:V3,pre:V3,post:V3,time:f32)->V3{
  // time in [0,1] across the shutter; p is the center-step position.
  if time<0.5{v3_lerp(pre,p,time*2.0)}else{v3_lerp(p,post,(time-0.5)*2.0)}}
pub fn motion_vector(p:V3,pre:V3,post:V3)->V4{
  let back=v3_sub(pre,p);let fwd=v3_sub(post,p);
  [back[0],back[1],fwd[0],fwd[1]]}
pub fn motion_data_without_camera(p:V3,pre:V3,post:V3)->(V3,V3){(v3_sub(pre,p),v3_sub(post,p))}
/// Project a reflected point back for denoising motion vectors.
pub fn project_reflection(reflector_p:V3,reflector_n:V3,p:V3)->V3{
  let d=v3_sub(p,reflector_p);
  v3_sub(p,v3_scale(reflector_n,2.0*v3_dot(d,reflector_n)))}
pub fn motion_vector_reflection(reflector_p:V3,reflector_n:V3,p:V3,pre:V3,post:V3)->V4{
  let rp=project_reflection(reflector_p,reflector_n,p);
  let rpre=project_reflection(reflector_p,reflector_n,pre);
  let rpost=project_reflection(reflector_p,reflector_n,post);
  motion_vector(rp,rpre,rpost)}
pub fn ptex_lookup(face:usize,uv:V2,faces:&[f32])->Option<f32>{
  let _=uv;faces.get(face).copied()}
#[cfg(test)]mod tests{use super::*;
#[test]fn prim(){assert_eq!(surface_attribute([0.0,1.0,0.0],0.5,0.0),0.5);
assert_eq!(primitive_uv([[0.0,0.0],[1.0,0.0],[0.0,1.0]],0.25,0.25),[0.25,0.25,0.0]);
assert_eq!(project_reflection([0.0;3],[0.0,0.0,1.0],[1.0,2.0,3.0]),[1.0,2.0,-3.0]);
assert_eq!(motion_position([0.0;3],[-1.0,0.0,0.0],[1.0,0.0,0.0],0.75),[0.5,0.0,0.0]);}}
