//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/localsat.hpp";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written";
pub type Vec2i=[i32;2]; pub type Vec3i=[i32;3]; pub type Vec4i=[i32;4]; pub type Vec3d=[f64;3]; pub type Vec2d=[f64;2];
pub fn dot(a:Vec3d,b:Vec3d)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3d,b:Vec3d)->Vec3d{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn norm(a:Vec3d)->f64{dot(a,a).sqrt()}
pub fn normalized(a:Vec3d)->Vec3d{let n=norm(a); if n==0.0{a}else{[a[0]/n,a[1]/n,a[2]/n]}}
pub fn sub(a:Vec3d,b:Vec3d)->Vec3d{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add(a:Vec3d,b:Vec3d)->Vec3d{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale(a:Vec3d,s:f64)->Vec3d{[a[0]*s,a[1]*s,a[2]*s]}

#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum SolverStatus{Sat,Unsat,Timeout}
pub trait LocalSat{fn solve_sat_problem(&mut self,n_variable:i32,value:&mut Vec<i32>,flexible:&[bool],variable_eq:&[Vec3i],constant_eq:&[Vec3i],variable_ge:&[[i32;4]],constant_ge:&[Vec2i],timeout:i32)->SolverStatus;
 fn export_local_sat(&mut self,edge_diff:&mut Vec<Vec2i>,face_edge_ids:&[Vec3i],face_edge_orients:&[Vec3i],f:&[Vec3i],v2e:&[i32],e2e:&[i32]);}
pub const DEFAULT_TIMEOUT:i32=8;
#[cfg(test)] mod tests{use super::*; #[test] fn t(){assert_eq!(DEFAULT_TIMEOUT,8);assert_ne!(SolverStatus::Sat,SolverStatus::Unsat);}}
