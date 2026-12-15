//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/hierarchy.hpp";
pub const ORIGINAL_LINES: u32 = 99;
pub const STATUS: &str = "written";
pub type Vec2i=[i32;2]; pub type Vec3i=[i32;3]; pub type Vec4i=[i32;4]; pub type Vec3d=[f64;3]; pub type Vec2d=[f64;2];
pub fn dot(a:Vec3d,b:Vec3d)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3d,b:Vec3d)->Vec3d{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn norm(a:Vec3d)->f64{dot(a,a).sqrt()}
pub fn normalized(a:Vec3d)->Vec3d{let n=norm(a); if n==0.0{a}else{[a[0]/n,a[1]/n,a[2]/n]}}
pub fn sub(a:Vec3d,b:Vec3d)->Vec3d{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add(a:Vec3d,b:Vec3d)->Vec3d{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale(a:Vec3d,s:f64)->Vec3d{[a[0]*s,a[1]*s,a[2]*s]}

pub const RCPOVERFLOW:f32=2.93873587705571876e-39;
pub type Link=(i32,f64); pub type AdjacentMatrix=Vec<Vec<Link>>;
#[derive(Default)] pub struct Hierarchy{
 pub m_scale:f64,pub rng_seed:i32,pub m_f:Vec<Vec3i>,pub m_e2e:Vec<i32>,
 pub m_adj:Vec<AdjacentMatrix>,pub m_v:Vec<Vec<Vec3d>>,pub m_n:Vec<Vec<Vec3d>>,pub m_a:Vec<Vec<f64>>,
 pub m_phases:Vec<Vec<Vec<i32>>>,pub m_q:Vec<Vec<Vec3d>>,pub m_o:Vec<Vec<Vec3d>>,
 pub m_to_lower:Vec<Vec<i32>>,pub m_to_upper:Vec<Vec<[i32;2]>>,pub m_s:Vec<Vec<Vec3d>>,pub m_k:Vec<Vec<Vec3d>>,
 pub m_cq:Vec<Vec<Vec3d>>,pub m_co:Vec<Vec<Vec3d>>,pub m_cqw:Vec<Vec<f64>>,pub m_cow:Vec<Vec<f64>>,
 pub with_scale:i32,pub m_to_upper_faces:Vec<Vec<i32>>,pub m_sing:Vec<Vec<i32>>,
 pub m_to_upper_edges:Vec<Vec<i32>>,pub m_to_upper_orients:Vec<Vec<i32>>,
 pub m_fq:Vec<Vec<Vec3i>>,pub m_f2e:Vec<Vec<Vec3i>>,pub m_e2f:Vec<Vec<Vec2i>>,
 pub m_allow_changes:Vec<Vec<i32>>,pub m_edge_diff:Vec<Vec<Vec2i>>}
impl Hierarchy{pub const MAX_DEPTH:i32=25;
 pub fn depth(&self)->usize{self.m_v.len()}
 pub fn clear_constraints(&mut self){self.m_cq.clear();self.m_co.clear();self.m_cqw.clear();self.m_cow.clear()}
 pub fn copy_to_device(&mut self){} pub fn copy_to_host(&mut self){} // CUDA buffers omitted in CPU build
}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){assert_eq!(Hierarchy::MAX_DEPTH,25);assert!(RCPOVERFLOW>0.0);}}
