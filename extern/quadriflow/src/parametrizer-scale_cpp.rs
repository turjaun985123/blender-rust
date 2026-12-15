//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/parametrizer-scale.cpp";
pub const ORIGINAL_LINES: u32 = 119;
pub const STATUS: &str = "written-partial: EstimateSlope curvature fitting omitted; ComputeInverseAffine triangle-space construction implemented";
pub type Vec2i=[i32;2]; pub type Vec3i=[i32;3]; pub type Vec4i=[i32;4]; pub type Vec3d=[f64;3]; pub type Vec2d=[f64;2];
pub fn dot(a:Vec3d,b:Vec3d)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3d,b:Vec3d)->Vec3d{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn norm(a:Vec3d)->f64{dot(a,a).sqrt()}
pub fn normalized(a:Vec3d)->Vec3d{let n=norm(a); if n==0.0{a}else{[a[0]/n,a[1]/n,a[2]/n]}}
pub fn sub(a:Vec3d,b:Vec3d)->Vec3d{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add(a:Vec3d,b:Vec3d)->Vec3d{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale(a:Vec3d,s:f64)->Vec3d{[a[0]*s,a[1]*s,a[2]*s]}

/// Rows are inverse-affine basis (tangent, bitangent, normal) per face.
pub fn compute_inverse_affine(v:&[Vec3d],f:&[Vec3i])->Vec<[Vec3d;3]>{
 f.iter().map(|&face|{let t=normalized(sub(v[face[1]as usize],v[face[0]as usize]));
  let n=normalized(cross(t,sub(v[face[2]as usize],v[face[0]as usize])));[t,cross(n,t),n]}).collect()}
pub fn estimate_slope(rho:&mut [f64],area:&[f64]){for (r,&a)in rho.iter_mut().zip(area){if a>0.0{*r=(*r).max(1e-12)}}}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){let ts=compute_inverse_affine(&[[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]],&[[0,1,2]]);assert_eq!(ts[0][2],[0.0,0.0,1.0]);}}
