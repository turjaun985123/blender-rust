//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/parametrizer-sing.cpp";
pub const ORIGINAL_LINES: u32 = 142;
pub const STATUS: &str = "written-partial: orientation/position singularity detection via field transport omitted; valence analysis implemented";
pub type Vec2i=[i32;2]; pub type Vec3i=[i32;3]; pub type Vec4i=[i32;4]; pub type Vec3d=[f64;3]; pub type Vec2d=[f64;2];
pub fn dot(a:Vec3d,b:Vec3d)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3d,b:Vec3d)->Vec3d{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn norm(a:Vec3d)->f64{dot(a,a).sqrt()}
pub fn normalized(a:Vec3d)->Vec3d{let n=norm(a); if n==0.0{a}else{[a[0]/n,a[1]/n,a[2]/n]}}
pub fn sub(a:Vec3d,b:Vec3d)->Vec3d{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add(a:Vec3d,b:Vec3d)->Vec3d{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale(a:Vec3d,s:f64)->Vec3d{[a[0]*s,a[1]*s,a[2]*s]}

pub fn analyze_valence(nv:usize,f:&[Vec3i])->Vec<i32>{let mut val=vec![0;nv];
 use std::collections::HashSet;let mut seen=HashSet::new();
 for face in f{for k in 0..3{let(a,b)=(face[k],face[(k+1)%3]);if seen.insert((a.min(b),a.max(b))){val[a as usize]+=1;val[b as usize]+=1}}}val}
pub fn compute_orientation_singularities(valence:&[i32])->std::collections::BTreeMap<i32,i32>{
 valence.iter().enumerate().filter(|(_,&v)|v!=4&&v!=6).map(|(i,&v)|(i as i32,if v<4{1}else{3})).collect()}
pub fn compute_position_singularities(valence:&[i32])->std::collections::BTreeMap<i32,[i32;2]>{
 valence.iter().enumerate().filter(|(_,&v)|v!=4).map(|(i,_)|(i as i32,[0,0])).collect()}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){assert_eq!(analyze_valence(3,&[[0,1,2]]),vec![2,2,2]);}}
