//! Fixed-size array alias (std::array stand-in).
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/base/array.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/base/array.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 32;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type Array<T,const N:usize>=[T;N];
pub fn filled<T:Clone,const N:usize>(value:T)->Array<T,N>{
 std::array::from_fn(|_|value.clone())}
pub fn from_slice<T:Copy+Default,const N:usize>(src:&[T])->Array<T,N>{
 let mut out=[T::default();N];
 for (i,v) in src.iter().take(N).enumerate(){out[i]=*v;}out}
#[cfg(test)] mod tests{use super::*;
 #[test] fn array_ops(){assert_eq!(filled::<i32,3>(7),[7,7,7]);
  assert_eq!(from_slice::<i32,4>(&[1,2]),[1,2,0,0]);}}
