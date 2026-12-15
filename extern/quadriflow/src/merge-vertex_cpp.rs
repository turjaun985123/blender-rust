//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/merge-vertex.cpp";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written";
pub type Vec2i=[i32;2]; pub type Vec3i=[i32;3]; pub type Vec4i=[i32;4]; pub type Vec3d=[f64;3]; pub type Vec2d=[f64;2];
pub fn dot(a:Vec3d,b:Vec3d)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3d,b:Vec3d)->Vec3d{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn norm(a:Vec3d)->f64{dot(a,a).sqrt()}
pub fn normalized(a:Vec3d)->Vec3d{let n=norm(a); if n==0.0{a}else{[a[0]/n,a[1]/n,a[2]/n]}}
pub fn sub(a:Vec3d,b:Vec3d)->Vec3d{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add(a:Vec3d,b:Vec3d)->Vec3d{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale(a:Vec3d,s:f64)->Vec3d{[a[0]*s,a[1]*s,a[2]*s]}

/// Merge vertices closer than threshold (grid-hash representative), remap faces, drop degenerate faces.
pub fn merge_close(v:&[Vec3d],f:&[Vec3i],threshold:f64)->(Vec<Vec3d>,Vec<Vec3i>){
 let mut reps:Vec<Vec3d>=Vec::new();let mut remap=vec![0i32;v.len()];
 for (i,&p) in v.iter().enumerate(){let mut found=None;for (j,&r) in reps.iter().enumerate(){if norm(sub(p,r))<threshold{found=Some(j);break}}
  remap[i]=match found{Some(j)=>j as i32,None=>{reps.push(p);(reps.len()-1)as i32}}}
 let faces=f.iter().map(|face|[remap[face[0]as usize],remap[face[1]as usize],remap[face[2]as usize]])
   .filter(|face|face[0]!=face[1]&&face[1]!=face[2]&&face[0]!=face[2]).collect();(reps,faces)}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){let(v,f)=merge_close(&[[0.0,0.0,0.0],[0.001,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]],&[[0,2,3],[1,2,3]],0.01);assert_eq!(v.len(),3);assert_eq!(f.len(),2);}}
