//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btShapeHull.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btShapeHull.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 60;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btShapeHull declaration.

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

#[derive(Clone,Debug,Default)] pub struct BtShapeHull{pub vertices:Vec<Vec3>,pub indices:Vec<u32>,pub num_indices:usize}
impl BtShapeHull{
 pub fn new()->Self{Self::default()}
 pub fn build_from_points(&mut self,points:&[Vec3])->bool{
  // Keep extreme points along sampled directions as hull vertices (upstream uses support sampling + hull computer).
  let mut verts:Vec<Vec3>=Vec::new();
  for i in 0..26{
   let dir=normalized([(i%3) as f32-1.0,((i/3)%3) as f32-1.0,(i/9) as f32-1.0]);
   if length(dir)==0.0{continue;}
   let p=support_of(points,dir);
   if !verts.contains(&p){verts.push(p);}}
  self.vertices=verts;self.indices.clear();self.num_indices=0;
  !self.vertices.is_empty()}
 pub fn num_vertices(&self)->usize{self.vertices.len()}
 pub fn num_indices(&self)->usize{self.num_indices}
 pub fn vertex(&self,i:usize)->Option<Vec3>{self.vertices.get(i).copied()}
}
#[cfg(test)] mod tests{use super::*;#[test] fn extremes(){let mut h=BtShapeHull::new();assert!(h.build_from_points(&[[1.0,0.0,0.0],[-1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,-1.0,0.0],[0.0,0.0,1.0],[0.0,0.0,-1.0]]));assert_eq!(h.num_vertices(),6);}}
