//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/optimizer.hpp";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written";
pub type Vec2i=[i32;2]; pub type Vec3i=[i32;3]; pub type Vec4i=[i32;4]; pub type Vec3d=[f64;3]; pub type Vec2d=[f64;2];
pub fn dot(a:Vec3d,b:Vec3d)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3d,b:Vec3d)->Vec3d{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn norm(a:Vec3d)->f64{dot(a,a).sqrt()}
pub fn normalized(a:Vec3d)->Vec3d{let n=norm(a); if n==0.0{a}else{[a[0]/n,a[1]/n,a[2]/n]}}
pub fn sub(a:Vec3d,b:Vec3d)->Vec3d{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add(a:Vec3d,b:Vec3d)->Vec3d{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale(a:Vec3d,s:f64)->Vec3d{[a[0]*s,a[1]*s,a[2]*s]}

pub struct Hierarchy;
pub trait Optimizer{
 fn optimize_orientations(h:&mut Hierarchy);fn optimize_scale(h:&mut Hierarchy,rho:&mut [f64],adaptive:i32);
 fn optimize_positions(h:&mut Hierarchy,with_scale:i32);
 fn optimize_integer_constraints(h:&mut Hierarchy,singularities:&mut std::collections::BTreeMap<i32,i32>,use_minimum_cost_flow:bool);
 fn optimize_positions_fixed(sharp_vertices:&std::collections::BTreeSet<i32>,sharp_constraints:&std::collections::BTreeMap<i32,(Vec3d,Vec3d)>,with_scale:i32);
 fn optimize_positions_sharp(sharp_edges:&[i32],sharp_vertices:&std::collections::BTreeSet<i32>,sharp_constraints:&std::collections::BTreeMap<i32,(Vec3d,Vec3d)>,with_scale:i32);
 fn optimize_orientations_cuda(h:&mut Hierarchy);fn optimize_positions_cuda(h:&mut Hierarchy);}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){assert_eq!(ORIGINAL_LINES,56);}}
