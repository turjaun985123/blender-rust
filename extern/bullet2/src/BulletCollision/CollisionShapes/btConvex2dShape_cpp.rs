//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btConvex2dShape.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btConvex2dShape.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 86;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btConvex2dShape implementation: child convex shape flattened to z=0 plane (margin in z).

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

#[derive(Clone,Debug)] pub struct BtConvex2dShape{pub child_points:Vec<Vec3>,pub margin:f32,pub local_scaling:Vec3}
impl BtConvex2dShape{
 pub fn new(child_points:Vec<Vec3>)->Self{Self{child_points,margin:0.04,local_scaling:[1.0;3]}}
 fn flat(&self,p:Vec3)->Vec3{[p[0]*self.local_scaling[0],p[1]*self.local_scaling[1],0.0]}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{
  // z component of direction is ignored for the flattened child, as upstream.
  let pts:Vec<Vec3>=self.child_points.iter().map(|p|self.flat(*p)).collect();
  support_of(&pts,[dir[0],dir[1],0.0])}
 pub fn support(&self,dir:Vec3)->Vec3{let p=self.support_without_margin(dir);add(p,scale(normalized(dir),self.margin))}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn local_aabb(&self)->(Vec3,Vec3){let pts:Vec<Vec3>=self.child_points.iter().map(|p|self.flat(*p)).collect();let (mut lo,mut hi)=aabb_of(&pts);lo[2]=-self.margin;hi[2]=self.margin;(lo,hi)}
 pub fn calculate_local_inertia(&self,mass:f32)->Vec3{
  let (lo,hi)=self.local_aabb();let ex=hi[0]-lo[0];let ey=hi[1]-lo[1];
  // Thin plate inertia.
  [mass*ey*ey/12.0,mass*ex*ex/12.0,mass*(ex*ex+ey*ey)/12.0]}
 pub fn num_preferred_penetration_directions(&self)->usize{1}
 pub fn preferred_penetration_direction(&self,index:usize)->Option<Vec3>{if index==0{Some([0.0,0.0,1.0])}else{None}}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn set_margin(&mut self,m:f32){self.margin=m.max(0.0);}
 pub fn name(&self)->&'static str{"Convex2d"}
}
#[cfg(test)] mod tests{use super::*;#[test] fn flat(){let s=BtConvex2dShape::new(vec![[1.0,0.0,5.0],[-1.0,0.0,-5.0]]);assert_eq!(s.support_without_margin([1.0,0.0,9.0]),[1.0,0.0,0.0]);}}
