//! Scaffold stub for upstream Blender file `source/blender/editors/mesh/mesh_data.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/mesh_data.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1123;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] SkinState
// - [ ] mesh_uv_reset_array
// - [ ] reset_uvs_bmesh
// - [ ] reset_uvs_mesh
// - [ ] reset_uv_map
// - [ ] ED_mesh_uv_loop_reset
// - [ ] ED_mesh_uv_add
// - [ ] get_corner_boolean_attribute
// - [ ] ED_mesh_uv_map_pin_layer_get
// - [ ] ensure_corner_boolean_attribute
// - [ ] ED_mesh_uv_map_pin_layer_ensure
// - [ ] ED_mesh_uv_ensure
// - [ ] ED_mesh_color_add
// - [ ] ED_mesh_color_ensure
// - [ ] uv_maps_poll
// - [ ] uv_texture_remove_poll
// - [ ] mesh_uv_texture_add_exec
// - [ ] MESH_OT_uv_texture_add
// - [ ] mesh_uv_texture_remove_exec
// - [ ] MESH_OT_uv_texture_remove
// - [ ] mesh_customdata_mask_clear_poll
// - [ ] mesh_customdata_mask_clear_exec
// - [ ] mesh_customdata_face_sets_clear_poll
// - [ ] mesh_customdata_face_sets_clear_exec
// - [ ] MESH_OT_customdata_face_sets_clear
// - [ ] MESH_OT_customdata_mask_clear
// - [ ] mesh_customdata_skin_state
// - [ ] mesh_customdata_skin_add_poll
// - [ ] mesh_customdata_skin_add_exec
