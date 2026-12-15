//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btTriangleBuffer.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btTriangleBuffer.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 63;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btTriangleBuffer declaration (btTriangleCallback collecting indices).
#[derive(Clone,Copy,Debug,PartialEq)] pub struct BtTriangle{pub part_id:i32,pub triangle_index:i32}
pub trait BtTriangleCallback{fn process_triangle(&mut self,part_id:i32,triangle_index:i32);}
#[derive(Clone,Debug,Default)] pub struct BtTriangleBuffer{pub triangle_buffer:Vec<BtTriangle>}
impl BtTriangleBuffer{
 pub fn new()->Self{Self::default()}
 pub fn clear(&mut self){self.triangle_buffer.clear();}
 pub fn num_triangles(&self)->usize{self.triangle_buffer.len()}
 pub fn triangles(&self)->&[BtTriangle]{&self.triangle_buffer}
}
impl BtTriangleCallback for BtTriangleBuffer{
 fn process_triangle(&mut self,part_id:i32,triangle_index:i32){
  self.triangle_buffer.push(BtTriangle{part_id,triangle_index});}}
#[cfg(test)] mod tests{use super::*;#[test] fn cb(){let mut b=BtTriangleBuffer::new();b.process_triangle(1,2);assert_eq!(b.triangles()[0].part_id,1);}}
