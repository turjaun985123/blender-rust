//! Scaffold stub for upstream Blender file `tests/python/bl_pyapi_gpu.py`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/bl_pyapi_gpu.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 343;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] TestGpuInit
// - [ ] TestGpuFrameBuffer
// - [ ] TestGpuStorageBuf
// - [ ] TestGpuPointSize
// - [ ] TestGpuTextureUpdate
// - [ ] test_gpu_module_is_usable_after_init
// - [ ] test_read_color_bounds_check
// - [ ] setUp
// - [ ] test_create_update_read
// - [ ] test_padding
// - [ ] test_compute_shader_binding
// - [ ] test_typedef_source_struct_array
// - [ ] _make_point_batch
// - [ ] _make_point_shader
// - [ ] _draw_point
// - [ ] _point_size_warnings
// - [ ] test_shader_writes_point_size
// - [ ] test_shader_without_point_size
// - [ ] test_deprecated_point_builtin
// - [ ] _rgba8_payload
// - [ ] test_update_rgba8_ubyte_buffer
// - [ ] test_update_uses_ubyte_default_format
// - [ ] test_update_rejects_float_buffer
// - [ ] test_update_rejects_non_ubyte_format
// - [ ] test_update_rejects_non_rgba8_texture
// - [ ] test_update_rejects_wrong_byte_count
// - [ ] test_update_rejects_non_2d_texture
// - [ ] test_update_rejects_array_and_cube_texture
