//! Rust conversion of upstream Blender file `intern/cycles/util/queue.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/queue.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 13;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub use std::collections::VecDeque as Queue;
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let mut q=Queue::new();q.push_back(1);assert_eq!(q.pop_front(),Some(1));}}
