//! Scaffold stub for upstream Blender file `source/blender/gpu/intern/gpu_index_buffer.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_index_buffer.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 415;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] gpu
// - [ ] GPU_indexbuf_init_ex
// - [ ] GPU_indexbuf_init
// - [ ] GPU_indexbuf_build_on_device
// - [ ] GPU_indexbuf_init_build_on_device
// - [ ] GPU_indexbuf_get_data
// - [ ] GPU_indexbuf_add_generic_vert
// - [ ] GPU_indexbuf_add_primitive_restart
// - [ ] GPU_indexbuf_add_point_vert
// - [ ] GPU_indexbuf_add_line_verts
// - [ ] GPU_indexbuf_add_tri_verts
// - [ ] GPU_indexbuf_add_line_adj_verts
// - [ ] init
// - [ ] init_build_on_device
// - [ ] init_subrange
// - [ ] squeeze_indices_short
// - [ ] GPU_indexbuf_calloc
// - [ ] GPU_indexbuf_build
// - [ ] GPU_indexbuf_create_subrange
// - [ ] GPU_indexbuf_build_in_place
// - [ ] GPU_indexbuf_build_in_place_ex
// - [ ] GPU_indexbuf_build_ex
// - [ ] GPU_indexbuf_build_from_memory
// - [ ] GPU_indexbuf_create_subrange_in_place
// - [ ] GPU_indexbuf_read
// - [ ] GPU_indexbuf_discard
// - [ ] GPU_indexbuf_is_init
// - [ ] GPU_indexbuf_primitive_len
// - [ ] GPU_indexbuf_use
