//! Rust conversion of upstream Blender file `intern/cycles/util/unique_ptr.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/unique_ptr.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 14;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type UniquePtr<T>=Box<T>;
pub fn make_unique<T>(v:T)->UniquePtr<T>{Box::new(v)}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){assert_eq!(*make_unique(3),3);}}
