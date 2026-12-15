//! Scaffold stub for upstream Blender file `source/blender/gpu/metal/mtl_backend.mm`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_backend.mm";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 663;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] init_resources
// - [ ] delete_resources
// - [ ] context_alloc
// - [ ] batch_alloc
// - [ ] fence_alloc
// - [ ] work_in_flight_alloc
// - [ ] framebuffer_alloc
// - [ ] indexbuf_alloc
// - [ ] pixelbuf_alloc
// - [ ] querypool_alloc
// - [ ] shader_alloc
// - [ ] texture_alloc
// - [ ] texturepool_alloc
// - [ ] uniformbuf_alloc
// - [ ] storagebuf_alloc
// - [ ] vertbuf_alloc
// - [ ] tlas_alloc
// - [ ] blas_alloc
// - [ ] render_begin
// - [ ] render_end
// - [ ] render_step
// - [ ] is_inside_render_boundary
// - [ ] platform_and_capabilities_ensure
// - [ ] platform_init
// - [ ] platform_exit
// - [ ] mtl_extensions_get_null
// - [ ] supports_barycentric_whitelist
// - [ ] is_apple_sillicon
// - [ ] get_num_performance_cpu_cores
