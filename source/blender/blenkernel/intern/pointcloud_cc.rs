//! Scaffold stub for upstream Blender file `source/blender/blenkernel/intern/pointcloud.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/pointcloud.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 532;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] bke
// - [ ] pointcloud_init_data
// - [ ] pointcloud_copy_data
// - [ ] pointcloud_free_data
// - [ ] pointcloud_foreach_id
// - [ ] pointcloud_foreach_working_space_color
// - [ ] pointcloud_blend_write
// - [ ] pointcloud_blend_read_data
// - [ ] positions
// - [ ] positions_for_write
// - [ ] radius
// - [ ] radius_for_write
// - [ ] BKE_pointcloud_add
// - [ ] BKE_pointcloud_new_nomain
// - [ ] BKE_pointcloud_nomain_to_pointcloud
// - [ ] bounds_min_max
// - [ ] bounds_set_eager
// - [ ] material_index_max
// - [ ] count_memory
// - [ ] attributes
// - [ ] attributes_for_write
// - [ ] BKE_pointcloud_attribute_required
// - [ ] BKE_pointcloud_material_remap
// - [ ] pointcloud_copy_parameters
// - [ ] pointcloud_resize
// - [ ] BKE_pointcloud_copy_for_eval
// - [ ] pointcloud_evaluate_modifiers
// - [ ] take_pointcloud_ownership_from_geometry_set
// - [ ] BKE_pointcloud_data_update
