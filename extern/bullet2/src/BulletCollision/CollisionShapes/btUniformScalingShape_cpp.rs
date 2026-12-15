//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btUniformScalingShape.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btUniformScalingShape.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 150;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btUniformScalingShape impl: convex child under uniform scale factor.

pub type Vec3=[f32;3];
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn length(a:Vec3)->f32{dot(a,a).sqrt()}
pub fn normalized(a:Vec3)->Vec3{let l=length(a);if l>1e-12{scale(a,1.0/l)}else{[0.0;3]}}
pub fn mul_comp(a:Vec3,b:Vec3)->Vec3{[a[0]*b[0],a[1]*b[1],a[2]*b[2]]}
pub fn aabb_of(points:&[Vec3])->(Vec3,Vec3){let mut lo=[f32::INFINITY;3];let mut hi=[f32::NEG_INFINITY;3];for p in points{for i in 0..3{lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}}if points.is_empty(){([0.0;3],[0.0;3])}else{(lo,hi)}}
pub fn support_of(points:&[Vec3],dir:Vec3)->Vec3{let mut best=[0.0;3];let mut bd=f32::NEG_INFINITY;for p in points{let d=dot(*p,dir);if d>bd{bd=d;best=*p;}}best}

#[derive(Clone,Debug)] pub struct BtUniformScalingShape{
 pub child_points:Vec<Vec3>,pub uniform_scaling_factor:f32,pub margin:f32}
impl BtUniformScalingShape{
 pub fn new(child_points:Vec<Vec3>,factor:f32)->Self{
  Self{child_points,uniform_scaling_factor:factor,margin:0.04}}
 pub fn uniform_scaling_factor(&self)->f32{self.uniform_scaling_factor}
 pub fn set_uniform_scaling_factor(&mut self,f:f32){self.uniform_scaling_factor=f;}
 pub fn scaled_points(&self)->Vec<Vec3>{
  self.child_points.iter().map(|p|scale(*p,self.uniform_scaling_factor)).collect()}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{
  // Upstream: child support in same direction, scaled by factor.
  scale(support_of(&self.child_points,dir),self.uniform_scaling_factor)}
 pub fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin))}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn local_aabb(&self)->(Vec3,Vec3){aabb_of(&self.scaled_points())}
 pub fn calculate_local_inertia(&self,mass:f32)->Vec3{
  let (lo,hi)=aabb_of(&self.child_points);let e=scale(sub(hi,lo),self.uniform_scaling_factor);
  let k=mass/12.0;[k*(e[1]*e[1]+e[2]*e[2]),k*(e[0]*e[0]+e[2]*e[2]),k*(e[0]*e[0]+e[1]*e[1])]}
 pub fn num_preferred_penetration_directions(&self)->usize{0}
 pub fn name(&self)->&'static str{"UniformScaling"}
}
#[cfg(test)] mod tests{use super::*;#[test] fn uniform(){let s=BtUniformScalingShape::new(vec![[1.0,0.0,0.0],[-1.0,0.0,0.0]],3.0);assert_eq!(s.support_without_margin([1.0,0.0,0.0]),[3.0,0.0,0.0]);}}
