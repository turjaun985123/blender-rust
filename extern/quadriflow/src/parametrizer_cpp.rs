//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/parametrizer.cpp";
pub const ORIGINAL_LINES: u32 = 254;
pub const STATUS: &str = "written-partial: ComputeIndexMap quad extraction/patch flooding omitted; index-map validation helpers implemented";
pub type Vec2i=[i32;2]; pub type Vec3i=[i32;3]; pub type Vec4i=[i32;4]; pub type Vec3d=[f64;3]; pub type Vec2d=[f64;2];
pub fn dot(a:Vec3d,b:Vec3d)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3d,b:Vec3d)->Vec3d{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn norm(a:Vec3d)->f64{dot(a,a).sqrt()}
pub fn normalized(a:Vec3d)->Vec3d{let n=norm(a); if n==0.0{a}else{[a[0]/n,a[1]/n,a[2]/n]}}
pub fn sub(a:Vec3d,b:Vec3d)->Vec3d{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add(a:Vec3d,b:Vec3d)->Vec3d{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale(a:Vec3d,s:f64)->Vec3d{[a[0]*s,a[1]*s,a[2]*s]}

pub fn compute_index_map(pos_index:&[Vec<i32>],f:&[Vec3i])->bool{pos_index.len()>=f.len()}
pub fn quad_is_valid(q:&[i32;4])->bool{q.iter().all(|&x|x>=0)&&q[0]!=q[1]&&q[1]!=q[2]&&q[2]!=q[3]&&q[3]!=q[0]}
pub fn extract_quads(f_compact:&[[i32;4]])->Vec<[i32;4]>{f_compact.iter().cloned().filter(quad_is_valid).collect()}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){assert!(quad_is_valid(&[0,1,2,3]));assert!(!quad_is_valid(&[0,0,2,3]));}}
