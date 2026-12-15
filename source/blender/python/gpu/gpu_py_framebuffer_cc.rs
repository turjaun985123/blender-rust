//! Scaffold stub for upstream Blender file `source/blender/python/gpu/gpu_py_framebuffer.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_framebuffer.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 968;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] PyFrameBufferStackContext
// - [ ] pygpu_framebuffer_valid_check
// - [ ] pygpu_framebuffer_free_if_possible
// - [ ] pygpu_framebuffer_free_safe
// - [ ] pygpu_framebuffer_stack_push_and_bind_or_error
// - [ ] pygpu_framebuffer_stack_pop_and_restore_or_error
// - [ ] pygpu_framebuffer_stack_context__tp_dealloc
// - [ ] pygpu_framebuffer_stack_context_enter
// - [ ] pygpu_framebuffer_stack_context_exit
// - [ ] pygpu_framebuffer_bind
// - [ ] pygpu_framebuffer_new_parse_arg
// - [ ] pygpu_framebuffer__tp_new
// - [ ] pygpu_framebuffer_is_bound
// - [ ] pygpu_framebuffer_clear
// - [ ] pygpu_framebuffer_viewport_set
// - [ ] pygpu_framebuffer_viewport_get
// - [ ] pygpu_framebuffer_read_color
// - [ ] pygpu_framebuffer_read_depth
// - [ ] pygpu_framebuffer_free
// - [ ] BPyGPUFrameBuffer__tp_dealloc
// - [ ] BPyGPUFrameBuffer_CreatePyObject
