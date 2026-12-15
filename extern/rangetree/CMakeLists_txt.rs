//! 
//! Third-party: RangeTree (rangetree-c), Apache-2.0, (c) 2016 Campbell Barton.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/rangetree/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written";

// Blender CMake glue: GPL-2.0-or-later (file header).
pub const LIB_NAME:&str="extern_rangetree";
pub const INCLUDE_DIRS:&[&str]=&["."];
pub const SOURCES:&[&str]=&["range_tree.h","intern/generic_alloc_impl.h","intern/range_tree.c"];
pub const LINK_LIBS:&[&str]=&[];
#[cfg(test)] mod tests{use super::*; #[test] fn t(){assert_eq!(SOURCES.len(),3);assert!(LINK_LIBS.is_empty());}}
