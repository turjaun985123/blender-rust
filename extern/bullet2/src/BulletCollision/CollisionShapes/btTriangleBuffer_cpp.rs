//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btTriangleBuffer.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btTriangleBuffer.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 28;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btTriangleBuffer impl: collects (partId, triangleIndex) from BVH traversal.
#[derive(Clone,Copy,Debug,PartialEq)] pub struct BtTriangle{pub part_id:i32,pub triangle_index:i32}
#[derive(Clone,Debug,Default)] pub struct BtTriangleBuffer{pub triangle_buffer:Vec<BtTriangle>}
impl BtTriangleBuffer{
 pub fn new()->Self{Self::default()}
 pub fn process_triangle(&mut self,part_id:i32,triangle_index:i32){
  self.triangle_buffer.push(BtTriangle{part_id,triangle_index});}
 pub fn process_triangles(&mut self,part_id:i32,indices:&[i32]){
  for &i in indices{self.process_triangle(part_id,i);}}
 pub fn clear(&mut self){self.triangle_buffer.clear();}
 pub fn num_triangles(&self)->usize{self.triangle_buffer.len()}
 pub fn triangle(&self,i:usize)->Option<BtTriangle>{self.triangle_buffer.get(i).copied()}
 pub fn contains(&self,part_id:i32,triangle_index:i32)->bool{
  self.triangle_buffer.contains(&BtTriangle{part_id,triangle_index})}
 pub fn sort_dedupe(&mut self){
  self.triangle_buffer.sort_by_key(|t|(t.part_id,t.triangle_index));
  self.triangle_buffer.dedup();}
}
#[cfg(test)] mod tests{use super::*;#[test] fn buffer(){let mut b=BtTriangleBuffer::new();b.process_triangle(0,5);b.process_triangle(0,5);b.sort_dedupe();assert_eq!(b.num_triangles(),1);}}
