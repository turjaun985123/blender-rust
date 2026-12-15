//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/post-solver.cpp";
pub const ORIGINAL_LINES: u32 = 429;
pub const STATUS: &str = "written-partial: Ceres face/vertex constraint solve and standalone main omitted; smoothing solve and OBJ save implemented";
pub type Vec2i=[i32;2]; pub type Vec3i=[i32;3]; pub type Vec4i=[i32;4]; pub type Vec3d=[f64;3]; pub type Vec2d=[f64;2];
pub fn dot(a:Vec3d,b:Vec3d)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3d,b:Vec3d)->Vec3d{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn norm(a:Vec3d)->f64{dot(a,a).sqrt()}
pub fn normalized(a:Vec3d)->Vec3d{let n=norm(a); if n==0.0{a}else{[a[0]/n,a[1]/n,a[2]/n]}}
pub fn sub(a:Vec3d,b:Vec3d)->Vec3d{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add(a:Vec3d,b:Vec3d)->Vec3d{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale(a:Vec3d,s:f64)->Vec3d{[a[0]*s,a[1]*s,a[2]*s]}

pub fn dot_product(a:Vec3d,b:Vec3d)->f64{dot(a,b)} pub fn length2(a:Vec3d)->f64{dot(a,a)}
#[derive(Clone,Copy)] pub struct FaceConstraint{pub face:i32,pub weight:f64}
#[derive(Clone,Copy)] pub struct VertexConstraint{pub vertex:i32,pub target:Vec3d,pub weight:f64}
pub fn solve(o_quad:&mut [Vec3d],f_quad:&[[i32;4]],iters:usize){
 for _ in 0..iters{let old=o_quad.to_vec();let mut acc=vec![[0.0;3];o_quad.len()];let mut cnt=vec![0.0;o_quad.len()];
  for q in f_quad{for k in 0..4{let i=q[k]as usize;acc[i]=add(acc[i],old[q[(k+1)%4]as usize]);acc[i]=add(acc[i],old[q[(k+3)%4]as usize]);cnt[i]+=2.0}}
  for i in 0..o_quad.len(){if cnt[i]>0.0{o_quad[i]=scale(add(old[i],scale(acc[i],1.0/cnt[i])),0.5)}}}}
pub fn optimize_quad_positions(o_quad:&mut [Vec3d],f_quad:&[[i32;4]],just_serialize:bool){if !just_serialize{solve(o_quad,f_quad,10)}}
pub fn save_obj(v:&[Vec3d],f:&[[i32;4]])->String{let mut s=String::new();
 for p in v{s+=&format!("v {} {} {}\n",p[0],p[1],p[2])}for q in f{s+=&format!("f {} {} {} {}\n",q[0]+1,q[1]+1,q[2]+1,q[3]+1)}s}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){assert!(save_obj(&[[0.0,0.0,0.0]],&[]).starts_with("v 0"));assert_eq!(length2([3.0,4.0,0.0]),25.0);}}
