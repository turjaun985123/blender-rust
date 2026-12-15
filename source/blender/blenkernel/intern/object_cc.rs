//! Scaffold stub for upstream Blender file `source/blender/blenkernel/intern/object.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/object.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 5740;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] forward_compat
// - [ ] ObTfmBack
// - [ ] ObjectModifierUpdateContext
// - [ ] object_init_data
// - [ ] object_copy_data
// - [ ] object_free_data
// - [ ] library_foreach_modifiersForeachIDLink
// - [ ] library_foreach_gpencil_modifiersForeachIDLink
// - [ ] library_foreach_shaderfxForeachIDLink
// - [ ] library_foreach_constraintObjectLooper
// - [ ] library_foreach_particlesystemsObjectLooper
// - [ ] object_foreach_id
// - [ ] object_foreach_path_pointcache
// - [ ] object_foreach_path_particles
// - [ ] object_foreach_path
// - [ ] object_foreach_cache
// - [ ] object_foreach_working_space_color
// - [ ] create_legacy_geometry_nodes_properties
// - [ ] free_legacy_geometry_nodes_properties
// - [ ] object_blend_write
// - [ ] object_blend_read_data
// - [ ] object_blend_read_after_liblink
// - [ ] BKE_object_do_version_give_parteff_245
// - [ ] object_lib_override_apply_post
// - [ ] object_asset_dimensions_property
// - [ ] object_asset_metadata_ensure
// - [ ] BKE_object_workob_clear
// - [ ] BKE_object_free_particlesystems
// - [ ] BKE_object_free_softbody
