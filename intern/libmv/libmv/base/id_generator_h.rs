//! Monotonic id generator.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/base/id_generator.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/base/id_generator.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 38;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug)] pub struct IdGenerator{next:i64}
impl Default for IdGenerator{fn default()->Self{Self{next:0}}}
impl IdGenerator{
 pub fn new()->Self{Self::default()}
 pub fn starting_at(first:i64)->Self{Self{next:first}}
 pub fn next_id(&mut self)->i64{let id=self.next;self.next+=1;id}
 pub fn peek(&self)->i64{self.next}
 pub fn reset(&mut self){self.next=0;}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn monotonic(){let mut g=IdGenerator::new();
  assert_eq!((g.next_id(),g.next_id(),g.peek()),(0,1,2));
  g.reset();assert_eq!(g.next_id(),0);
  assert_eq!(IdGenerator::starting_at(10).peek(),10);}}
