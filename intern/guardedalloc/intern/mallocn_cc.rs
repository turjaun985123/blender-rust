//! Scaffold stub for upstream Blender file `intern/guardedalloc/intern/mallocn.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/guardedalloc/intern/mallocn.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 222;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] aligned_malloc
// - [ ] aligned_free
// - [ ] MEM_delete_void
// - [ ] MEM_new_zeroed
// - [ ] MEM_new_uninitialized
// - [ ] MEM_new_array_uninitialized
// - [ ] MEM_new_uninitialized_aligned
// - [ ] assert_for_allocator_change
// - [ ] MEM_use_lockfree_allocator
// - [ ] MEM_use_guarded_allocator
