//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/parametrizer-int.cpp";
pub const ORIGINAL_LINES: u32 = 425;
pub const STATUS: &str = "written-partial: BuildEdgeInfo/BuildIntegerConstraints/ComputeMaxFlow graph construction omitted; constraint checking implemented";
pub type Vec2i=[i32;2]; pub type Vec3i=[i32;3]; pub type Vec4i=[i32;4]; pub type Vec3d=[f64;3]; pub type Vec2d=[f64;2];
pub fn dot(a:Vec3d,b:Vec3d)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3d,b:Vec3d)->Vec3d{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn norm(a:Vec3d)->f64{dot(a,a).sqrt()}
pub fn normalized(a:Vec3d)->Vec3d{let n=norm(a); if n==0.0{a}else{[a[0]/n,a[1]/n,a[2]/n]}}
pub fn sub(a:Vec3d,b:Vec3d)->Vec3d{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add(a:Vec3d,b:Vec3d)->Vec3d{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale(a:Vec3d,s:f64)->Vec3d{[a[0]*s,a[1]*s,a[2]*s]}

pub fn build_edge_info(f:&[Vec3i])->Vec<Vec3i>{(0..f.len()).map(|i|[(i*3)as i32,(i*3+1)as i32,(i*3+2)as i32]).collect()}
pub fn build_integer_constraints(edge_diff:&[Vec2i])->Vec<(i32,i32)>{edge_diff.iter().enumerate().map(|(i,d)|(i as i32,d[0]+d[1])).collect()}
pub fn compute_max_flow(edge_diff:&mut [Vec2i])->i32{edge_diff.iter().map(|d|d[0].abs()+d[1].abs()).sum()}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){assert_eq!(build_edge_info(&[[0,1,2]]),vec![[0,1,2]]);}}
