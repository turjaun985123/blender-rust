//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btSphereShape.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btSphereShape.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 65;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btSphereShape impl: radius in implicit dimensions, support, inertia, scaling.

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

#[derive(Clone,Debug)] pub struct BtSphereShape{pub implicit_dimensions:Vec3,pub margin:f32,pub local_scaling:Vec3}
impl BtSphereShape{
 pub fn new(radius:f32)->Self{Self{implicit_dimensions:[radius.abs();3],margin:0.04,local_scaling:[1.0;3]}}
 pub fn radius(&self)->f32{self.implicit_dimensions[0]}
 pub fn set_radius(&mut self,r:f32){self.implicit_dimensions=[r.abs();3];}
 pub fn scaled_radius(&self)->f32{self.radius()*self.local_scaling[0]}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{
  // Ellipsoid support under non-uniform scaling.
  let d=mul_comp(dir,self.local_scaling);
  scale(normalized(d),self.radius())}
 pub fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin))}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn local_aabb(&self)->(Vec3,Vec3){
  let r=add(scale(self.local_scaling,self.radius()),[self.margin;3]);(scale(r,-1.0),r)}
 pub fn calculate_local_inertia(&self,mass:f32)->Vec3{
  let r=self.scaled_radius();[0.4*mass*r*r;3]}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn name(&self)->&'static str{"SPHERE"}
 pub fn volume(&self)->f32{4.0/3.0*std::f32::consts::PI*self.radius().powi(3)}
 pub fn is_inside(&self,pt:Vec3,tol:f32)->bool{length(pt)<=self.scaled_radius()+tol}
}
#[cfg(test)] mod tests{use super::*;#[test] fn sphere(){let s=BtSphereShape::new(2.0);assert_eq!(s.support_without_margin([0.0,3.0,0.0]),[0.0,2.0,0.0]);}}
