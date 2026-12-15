//! Aligned allocation interface (Eigen alignment); safe Vec-backed stand-in.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/base/aligned_malloc.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/base/aligned_malloc.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 34;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const DEFAULT_ALIGNMENT:usize=16;
pub fn aligned_len(size:usize,alignment:usize)->usize{
 let a=alignment.max(1);size.div_ceil(a)*a}
/// Safe stand-in for aligned_malloc: returns a zeroed buffer whose length is
/// padded to the requested alignment. No raw pointers escape.
pub fn aligned_alloc(size:usize,alignment:usize)->Vec<u8>{
 vec![0u8;aligned_len(size,alignment)]}
pub fn aligned_free(_buffer:Vec<u8>){}
pub fn is_aligned(ptr:usize,alignment:usize)->bool{alignment>0&&ptr%alignment==0}
#[cfg(test)] mod tests{use super::*;
 #[test] fn padding(){assert_eq!(aligned_len(17,16),32);assert_eq!(aligned_len(16,16),16);
  assert_eq!(aligned_alloc(3,16).len(),16);assert!(is_aligned(64,16));
  assert!(!is_aligned(65,16));aligned_free(vec![0u8;4]);}}
