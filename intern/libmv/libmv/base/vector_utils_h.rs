//! DeleteElements: clear a container of owned elements.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/base/vector_utils.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/base/vector_utils.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 33;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub fn delete_elements<T>(array:&mut Vec<T>){array.clear();array.shrink_to_fit();}
pub fn delete_elements_count<T>(array:&mut Vec<T>)->usize{
 let n=array.len();delete_elements(array);n}
#[cfg(test)] mod tests{use super::*;
 #[test] fn clears(){let mut v=vec![Box::new(1),Box::new(2)];
  assert_eq!(delete_elements_count(&mut v),2);assert!(v.is_empty());}}
