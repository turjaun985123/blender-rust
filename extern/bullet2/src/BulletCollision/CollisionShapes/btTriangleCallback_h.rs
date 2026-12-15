//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btTriangleCallback.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btTriangleCallback.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 37;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btTriangleCallback / btInternalTriangleIndexCallback declarations.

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

pub trait BtTriangleCallback{
 fn process_triangle(&mut self,triangle:[Vec3;3],part_id:i32,triangle_index:i32);
}
pub trait BtInternalTriangleIndexCallback{
 fn internal_process_triangle_index(&mut self,triangle:[Vec3;3],part_id:i32,triangle_index:i32);
}
/// Counting callback.
#[derive(Clone,Debug,Default)] pub struct CountTriangles{pub count:usize,pub total_area:f32}
impl BtTriangleCallback for CountTriangles{
 fn process_triangle(&mut self,triangle:[Vec3;3],_part_id:i32,_triangle_index:i32){
  self.count+=1;
  self.total_area+=0.5*length(cross(sub(triangle[1],triangle[0]),sub(triangle[2],triangle[0])));}}
impl BtInternalTriangleIndexCallback for CountTriangles{
 fn internal_process_triangle_index(&mut self,triangle:[Vec3;3],part_id:i32,triangle_index:i32){
  self.process_triangle(triangle,part_id,triangle_index);}}
#[cfg(test)] mod tests{use super::*;#[test] fn area(){let mut c=CountTriangles::default();c.process_triangle([[0.0;3],[2.0,0.0,0.0],[0.0,2.0,0.0]],0,0);assert_eq!(c.total_area,2.0);}}
