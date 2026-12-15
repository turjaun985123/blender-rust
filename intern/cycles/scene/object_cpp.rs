//! Scaffold stub for upstream Blender file `intern/cycles/scene/object.cpp`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/scene/object.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1421;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] UpdateObjectTransformState
// - [ ] Object
// - [ ] update_motion
// - [ ] compute_bounds
// - [ ] apply_transform
// - [ ] tag_update
// - [ ] use_motion
// - [ ] motion_time
// - [ ] motion_step
// - [ ] is_traceable
// - [ ] visibility_for_tracing
// - [ ] compute_volume_step_size
// - [ ] get_device_index
// - [ ] usable_as_light
// - [ ] has_light_linking
// - [ ] has_shadow_linking
// - [ ] adjust_volume_tfm
// - [ ] set_tfm
// - [ ] tfm_equals
// - [ ] set_motion_tfm
// - [ ] ObjectManager
// - [ ] update_interactive_motion
// - [ ] object_volume_density
// - [ ] object_num_motion_verts
// - [ ] device_update_object_transform
// - [ ] device_update_prim_offsets
// - [ ] device_update_transforms
// - [ ] device_update
// - [ ] device_update_flags
// - [ ] update_gsplat_std_point_attribute_offset_and_flag
