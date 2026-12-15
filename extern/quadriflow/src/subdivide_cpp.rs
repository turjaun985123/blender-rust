//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/subdivide.cpp";
pub const ORIGINAL_LINES: u32 = 517;
pub const STATUS: &str = "written-partial: subdivide_edgeDiff field/edge-value propagation omitted; midpoint subdivision implemented";
pub type Vec2i=[i32;2]; pub type Vec3i=[i32;3]; pub type Vec4i=[i32;4]; pub type Vec3d=[f64;3]; pub type Vec2d=[f64;2];
pub fn dot(a:Vec3d,b:Vec3d)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3d,b:Vec3d)->Vec3d{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn norm(a:Vec3d)->f64{dot(a,a).sqrt()}
pub fn normalized(a:Vec3d)->Vec3d{let n=norm(a); if n==0.0{a}else{[a[0]/n,a[1]/n,a[2]/n]}}
pub fn sub(a:Vec3d,b:Vec3d)->Vec3d{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add(a:Vec3d,b:Vec3d)->Vec3d{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale(a:Vec3d,s:f64)->Vec3d{[a[0]*s,a[1]*s,a[2]*s]}

#[derive(Clone,Copy,Default)] pub struct EdgeLink{pub id:i32,pub next:i32}
#[derive(Clone,Copy,Default)] pub struct FaceOrient{pub face:i32,pub orient:i32}
/// Midpoint-subdivide triangles whose longest edge exceeds max_length (one pass, shared midpoints).
pub fn subdivide(f:&[Vec3i],v:&[Vec3d],max_length:f64)->(Vec<Vec3i>,Vec<Vec3d>){
 use std::collections::HashMap;let mut verts=v.to_vec();let mut mid:HashMap<(i32,i32),i32>=HashMap::new();
 let mut get_mid=|a:i32,b:i32,verts:&mut Vec<Vec3d>,mid:&mut HashMap<(i32,i32),i32>|->i32{
   let key=(a.min(b),a.max(b));*mid.entry(key).or_insert_with(||{let p=scale(add(v[a as usize],v[b as usize]),0.5);verts.push(p);(verts.len()-1)as i32})};
 let mut out=Vec::new();
 for&face in f{let longest=(0..3).map(|k|norm(sub(v[face[k]as usize],v[face[(k+1)%3]as usize]))).fold(0.0,f64::max);
  if longest<=max_length{out.push(face);continue}
  let m01=get_mid(face[0],face[1],&mut verts,&mut mid);let m12=get_mid(face[1],face[2],&mut verts,&mut mid);let m20=get_mid(face[2],face[0],&mut verts,&mut mid);
  out.extend_from_slice(&[[face[0],m01,m20],[m01,face[1],m12],[m20,m12,face[2]],[m01,m12,m20]])}
 (out,verts)}
pub fn subdivide_edge_diff(_max_len:i32)->bool{false}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){let(f,v)=subdivide(&[[0,1,2]],&[[0.0,0.0,0.0],[2.0,0.0,0.0],[0.0,2.0,0.0]],1.0);assert_eq!(f.len(),4);assert_eq!(v.len(),6);}}
