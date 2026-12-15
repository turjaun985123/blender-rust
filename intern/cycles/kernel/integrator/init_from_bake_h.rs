//! Bake initialization: barycentric jitter, center offset, pixel-to-surface mapping.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/init_from_bake.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/integrator/init_from_bake.h";
pub const ORIGINAL_LINES: u32 = 343;
pub const STATUS: &str = "written-partial: bake image/filter fetches and integrator-state initialization";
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

/// Jitter barycentrics inside the triangle, keeping u+v<=1.
pub fn bake_jitter_barycentric(u:f32,v:f32,rand_x:f32,rand_y:f32,amount:f32)->(f32,f32){
  let mut nu=u+(rand_x-0.5)*amount;
  let mut nv=v+(rand_y-0.5)*amount;
  nu=clampf(nu,0.0,1.0);nv=clampf(nv,0.0,1.0);
  if nu+nv>1.0{let s=nu+nv;nu/=s;nv/=s;}
  (nu,nv)}
/// Offset a bake UV toward the triangle centroid to avoid edge bleeding.
pub fn bake_offset_towards_center(uv:V2,centroid:V2,amount:f32)->V2{
  [uv[0]+(centroid[0]-uv[0])*amount,uv[1]+(centroid[1]-uv[1])*amount]}
#[derive(Clone,Copy,Debug,Default)]
pub struct BakeSample{pub p:V3,pub n:V3,pub u:f32,pub v:f32,pub object:i32,pub prim:i32,pub valid:bool}
pub fn init_from_bake(verts:[V3;3],normals:[V3;3],u:f32,v:f32,object:i32,prim:i32)->BakeSample{
  if u<0.0||v<0.0||u+v>1.0{return BakeSample{object,prim,valid:false,..Default::default()};}
  let w=1.0-u-v;
  let p=v3_add(v3_add(v3_scale(verts[0],w),v3_scale(verts[1],u)),v3_scale(verts[2],v));
  let n=v3_norm(v3_add(v3_add(v3_scale(normals[0],w),v3_scale(normals[1],u)),v3_scale(normals[2],v)));
  BakeSample{p,n,u,v,object,prim,valid:true}}
pub fn bake_pixel_uv(x:usize,y:usize,width:usize,height:usize)->V2{
  [(x as f32+0.5)/width.max(1)as f32,(y as f32+0.5)/height.max(1)as f32]}
#[cfg(test)]mod tests{use super::*;
#[test]fn bake(){let (u,v)=bake_jitter_barycentric(0.9,0.9,1.0,1.0,0.1);assert!(u+v<=1.0+1e-6);
assert_eq!(bake_offset_towards_center([0.0,0.0],[1.0,1.0],0.5),[0.5,0.5]);
let s=init_from_bake([[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]],[[0.0,0.0,1.0];3],0.25,0.25,1,2);
assert!(s.valid);assert_eq!(s.p,[0.25,0.25,0.0]);
assert!(!init_from_bake([[0.0;3];3],[[0.0;3];3],0.8,0.8,0,0).valid);}}
