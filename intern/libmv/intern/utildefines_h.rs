//! Allocation macros (guarded-alloc vs malloc): safe Box/Vec equivalents.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/utildefines.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/utildefines.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 60;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const WITH_LIBMV_GUARDED_ALLOC:bool=true;
pub fn object_new<T>(value:T)->Box<T>{Box::new(value)}
pub fn object_delete<T>(value:Option<Box<T>>){drop(value);}
pub fn struct_new<T:Clone>(value:T,count:usize)->Vec<T>{vec![value;count]}
pub fn struct_delete<T>(values:Vec<T>){drop(values);}
pub fn func_name()->&'static str{"libmv"}
#[cfg(test)] mod tests{use super::*;
 #[test] fn alloc_helpers(){let b=object_new(5);assert_eq!(*b,5);
  object_delete(Some(b));assert_eq!(struct_new(0u8,3).len(),3);
  struct_delete(vec![1,2]);}}
