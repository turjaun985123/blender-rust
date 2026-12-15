//! Rust conversion of upstream Blender file `intern/cycles/util/set.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/set.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 19;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub use std::collections::{BTreeSet as Set,HashSet as UnorderedSet};
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let mut s=Set::new();s.insert(2);s.insert(1);
 assert_eq!(s.iter().copied().collect::<Vec<_>>(),vec![1,2]);}}
