//! Rust conversion of upstream Blender file `intern/cycles/util/static_assert.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/static_assert.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 21;

/// Conversion status of this file.
pub const STATUS: &str = "written";

macro_rules! static_assert{($cond:expr)=>{const _:()=assert!($cond);};}
macro_rules! static_assert_align{($t:ty,$align:expr)=>
 {const _:()=assert!(std::mem::size_of::<$t>()%$align==0,"structure must be strictly aligned");};}
pub const fn is_aligned_size(size:usize,align:usize)->bool{align!=0&&size%align==0}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){assert!(is_aligned_size(16,16));assert!(!is_aligned_size(12,16));}}
