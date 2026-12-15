//! Aligned-allocator vector alias (Eigen aligned_allocator stand-in: plain Vec).
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/base/vector.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/base/vector.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 43;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type Vector<T>=Vec<T>;
pub fn with_capacity<T>(n:usize)->Vector<T>{Vec::with_capacity(n)}
pub fn aligned_capacity<T>(n:usize)->usize{
 let align=std::mem::align_of::<T>().max(16);
 n.div_ceil(align)*align}
#[cfg(test)] mod tests{use super::*;
 #[test] fn vector_alias(){let mut v:Vector<i32>=with_capacity(4);
  v.push(1);v.push(2);assert_eq!(v.len(),2);assert!(aligned_capacity::<f64>(3)>=3);}}
