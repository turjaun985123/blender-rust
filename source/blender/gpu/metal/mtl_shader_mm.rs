//! Scaffold stub for upstream Blender file `source/blender/gpu/metal/mtl_shader.mm`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_shader.mm";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1191;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] to_string
// - [ ] shader_stage_define
// - [ ] MTLShader
// - [ ] patch_create_info
// - [ ] entry_point_name_get
// - [ ] get_compile_options
// - [ ] create_shader_library
// - [ ] vertex_shader_from_glsl
// - [ ] geometry_shader_from_glsl
// - [ ] fragment_shader_from_glsl
// - [ ] compute_shader_from_glsl
// - [ ] finalize
// - [ ] bind
// - [ ] unbind
// - [ ] uniform_float
// - [ ] uniform_int
// - [ ] warm_cache
// - [ ] populate_specialization_constant_values
// - [ ] get_buffers_binding_mask
// - [ ] get_images_binding_mask
// - [ ] get_samplers_binding_mask
// - [ ] parse_reflection_data
// - [ ] bake_current_pipeline_state
// - [ ] bake_graphic_pipeline_state
// - [ ] bake_compute_pipeline_state
// - [ ] MTLShaderCompiler
// - [ ] compile_shader
// - [ ] specialize_shader
