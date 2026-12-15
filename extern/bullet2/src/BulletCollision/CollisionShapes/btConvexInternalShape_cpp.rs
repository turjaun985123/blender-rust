//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btConvexInternalShape.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btConvexInternalShape.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 137;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btConvexInternalShape impl: implicit dimensions, margin handling, AABB slow path, scaling.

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

#[derive(Clone,Debug)] pub struct BtConvexInternalShape{pub implicit_dimensions:Vec3,pub margin:f32,pub local_scaling:Vec3,pub padding:i32}
impl BtConvexInternalShape{
 pub fn new(dimensions:Vec3)->Self{Self{implicit_dimensions:dimensions,margin:0.04,local_scaling:[1.0;3],padding:0}}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{
  // Box-like implicit shape: sign(dir)*dimensions (sphere/box/capsule refine in subclasses upstream).
  let d=mul_comp(self.implicit_dimensions,self.local_scaling);
  [if dir[0]>=0.0{d[0]}else{-d[0]},if dir[1]>=0.0{d[1]}else{-d[1]},if dir[2]>=0.0{d[2]}else{-d[2]}]}
 pub fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin))}
 pub fn aabb_slow(&self)->(Vec3,Vec3){
  // Sample support along axes (upstream uses 3 axis supports with margin).
  let mut lo=[0.0;3];let mut hi=[0.0;3];
  for i in 0..3{let mut e=[0.0;3];e[i]=1.0;hi[i]=self.support(e)[i];lo[i]=self.support(scale(e,-1.0))[i];}(lo,hi)}
 pub fn set_local_scaling(&mut self,s:Vec3){
  // Keep implicit dimensions consistent: rescale by ratio, as upstream does.
  for i in 0..3{if self.local_scaling[i]!=0.0{self.implicit_dimensions[i]*=s[i]/self.local_scaling[i];}}
  self.local_scaling=s;}
 pub fn set_margin(&mut self,m:f32){self.margin=m.max(0.0);}
 pub fn set_safe_margin(&mut self,min_dimension:f32,mult:f32){self.margin=(mult*min_dimension).min(0.04).max(0.0);}
 pub fn num_preferred_penetration_directions(&self)->usize{3}
 pub fn preferred_penetration_direction(&self,i:usize)->Option<Vec3>{let mut v=[0.0;3];if i<3{v[i]=1.0;Some(v)}else{None}}
 pub fn calculate_local_inertia(&self,mass:f32)->Vec3{let e=scale(mul_comp(self.implicit_dimensions,self.local_scaling),2.0);let k=mass/12.0;[k*(e[1]*e[1]+e[2]*e[2]),k*(e[0]*e[0]+e[2]*e[2]),k*(e[0]*e[0]+e[1]*e[1])]}
}
#[cfg(test)] mod tests{use super::*;#[test] fn scaling(){let mut s=BtConvexInternalShape::new([1.0,2.0,3.0]);s.set_local_scaling([2.0,1.0,1.0]);assert_eq!(s.implicit_dimensions[0],2.0);}}
