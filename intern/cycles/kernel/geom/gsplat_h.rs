//! Gaussian splat radiance (SH evaluation) and normal.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/geom/gsplat.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/geom/gsplat.h";
pub const ORIGINAL_LINES: u32 = 154;
pub const STATUS: &str = "written-partial: spherical-harmonics coefficient fetch and shader-data wiring";
pub type V2=[f32;2]; pub type V3=[f32;3]; pub type V4=[f32;4];
pub fn v3_add(a:V3,b:V3)->V3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn v3_sub(a:V3,b:V3)->V3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn v3_scale(a:V3,s:f32)->V3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn v3_dot(a:V3,b:V3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn v3_cross(a:V3,b:V3)->V3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn v3_len(a:V3)->f32{v3_dot(a,a).sqrt()}
pub fn v3_norm(a:V3)->V3{let l=v3_len(a);if l>0.0{v3_scale(a,1.0/l)}else{[0.0;3]}}
pub fn v3_lerp(a:V3,b:V3,t:f32)->V3{[a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t,a[2]+(b[2]-a[2])*t]}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{if x<lo{lo}else if x>hi{hi}else{x}}
pub fn average3(a:V3)->f32{(a[0]+a[1]+a[2])/3.0}

pub const SH_C0:f32=0.28209479; pub const SH_C1:f32=0.48860251;
pub const SH_C2:[f32;5]=[1.09254843,-1.09254843,0.31539157,-1.09254843,0.54627422];
/// Degree-0/1/2 spherical harmonics radiance from packed coefficients.
/// `coeffs` holds RGB triples: 1 + 3 + 5 = 9 for degree 2.
pub fn gsplat_radiance(coeffs:&[V3],dir:V3)->V3{
  if coeffs.is_empty(){return [0.0;3];}
  let d=v3_norm(dir);let (x,y,z)=(d[0],d[1],d[2]);
  let mut basis=vec![SH_C0];
  if coeffs.len()>1{basis.extend([-SH_C1*y,SH_C1*z,-SH_C1*x]);}
  if coeffs.len()>4{basis.extend([SH_C2[0]*x*y,SH_C2[1]*y*z,SH_C2[2]*(3.0*z*z-1.0),SH_C2[3]*x*z,SH_C2[4]*(x*x-y*y)]);}
  let mut r=[0.0;3];
  for (i,c) in coeffs.iter().enumerate(){if i>=basis.len(){break;}
    r=v3_add(r,v3_scale(*c,basis[i]));}
  [r[0].max(0.0),r[1].max(0.0),r[2].max(0.0)]}
/// Splat normal: shortest covariance axis, flipped toward the viewer.
pub fn gsplat_normal(scale:V3,rotation:V4,view_dir:V3)->V3{
  let axis=if scale[0]<=scale[1]&&scale[0]<=scale[2]{[1.0,0.0,0.0]}
    else if scale[1]<=scale[2]{[0.0,1.0,0.0]}else{[0.0,0.0,1.0]};
  let n=quat_rotate(rotation,axis);
  if v3_dot(n,view_dir)>0.0{v3_scale(n,-1.0)}else{n}}
pub fn quat_rotate(q:V4,v:V3)->V3{
  let u=[q[0],q[1],q[2]];let s=q[3];
  v3_add(v3_add(v3_scale(u,2.0*v3_dot(u,v)),v3_scale(v,s*s-v3_dot(u,u))),v3_scale(v3_cross(u,v),2.0*s))}
pub fn covariance(scale:V3,rotation:V4)->[[f32;3];3]{
  let axes=[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
  let mut cols=[[0.0;3];3];
  for i in 0..3{cols[i]=v3_scale(quat_rotate(rotation,axes[i]),scale[i]);}
  let mut m=[[0.0;3];3];
  for i in 0..3{for j in 0..3{m[i][j]=cols[0][i]*cols[0][j]+cols[1][i]*cols[1][j]+cols[2][i]*cols[2][j];}}
  m}
#[cfg(test)]mod tests{use super::*;
#[test]fn sh(){let r=gsplat_radiance(&[[1.0,0.5,0.0]],[0.0,0.0,1.0]);
assert!((r[0]-SH_C0).abs()<1e-6);assert_eq!(r[2],0.0);
let n=gsplat_normal([1.0,1.0,0.1],[0.0,0.0,0.0,1.0],[0.0,0.0,-1.0]);
assert!((n[2]-1.0).abs()<1e-6);}}
