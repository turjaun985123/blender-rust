//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/Silhouette.cpp` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/Silhouette.cpp";
pub const ORIGINAL_LINES: u32 = 414;
pub const STATUS: &str = "written-partial: ViewShape/material lookup via indices; shaded-color image sampling omitted";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

#[derive(Clone,Debug,Default)]
pub struct VertexInfo{pub shape_id:(i64,i64),pub importance:f32,pub qi:i32,
 pub occluders:Vec<usize>,pub occludee_empty:bool,pub occluded_shape:Option<usize>,
 pub z_discontinuity:f64,pub point2d:Vec3,pub point3d:Vec3}
impl VertexInfo{
 pub fn occluders_empty(&self)->bool{self.occluders.is_empty()}
 pub fn occluders_size(&self)->i32{self.occluders.len()as i32}}
#[derive(Clone,Debug,Default)]
pub struct EdgeInfo{pub shape_id:(i64,i64),pub importance:f32,pub qi:i32,pub occluders:Vec<usize>,
 pub occludee_empty:bool,pub occluded_shape:Option<usize>,pub z_discontinuity:f64,
 pub a2d:Vec3,pub b2d:Vec3,pub a3d:Vec3,pub b3d:Vec3,pub viewedge_nature:u32}
impl EdgeInfo{
 pub fn orientation2d(&self)->Vec3{normalize3(sub3(self.b2d,self.a2d))}
 pub fn orientation3d(&self)->Vec3{normalize3(sub3(self.b3d,self.a3d))}
 pub fn curvature2d(&self)->f64{0.0}
 pub fn curvature2d_as_vector(&self)->Vec3{let o=self.orientation2d();[o[1],-o[0],0.0]}
 pub fn curvature2d_as_angle(&self)->f64{let o=self.orientation2d();o[1].atan2(o[0])}}
/// Local average depth / variance over samples (combination selects subset
/// upstream; here caller supplies the combined sample set).
pub fn local_average_depth(samples:&[f32])->f32{
 if samples.is_empty(){0.0}else{samples.iter().sum::<f32>()/samples.len()as f32}}
pub fn local_depth_variance(samples:&[f32])->f32{
 if samples.is_empty(){return 0.0;}
 let m=local_average_depth(samples);
 samples.iter().map(|x|(x-m)*(x-m)).sum::<f32>()/samples.len()as f32}
/// Gaussian-weighted local density, sigma default 2.3 upstream.
pub fn local_average_density(distances:&[f64],sigma:f64)->f64{
 let s=if sigma==0.0{2.3}else{sigma};
 distances.iter().map(|d|(-d*d/(2.0*s*s)).exp()).sum()}
pub const DEFAULT_SIGMA:f32=2.3;
pub fn shape_importance(importances:&[f32],shape:Option<usize>)->f32{
 shape.and_then(|i|importances.get(i).copied()).unwrap_or(0.0)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn stats(){assert_eq!(local_average_depth(&[1.0,3.0]),2.0);
  assert_eq!(local_depth_variance(&[1.0,3.0]),1.0);
  assert!((local_average_density(&[0.0],2.3)-1.0).abs()<1e-12);}}
