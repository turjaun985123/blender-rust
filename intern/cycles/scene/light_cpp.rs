//! Scaffold stub for upstream Blender file `intern/cycles/scene/light.cpp`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/scene/light.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1689;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] LightTreeFlatten
// - [ ] shade_background_pixels
// - [ ] PointLight
// - [ ] area
// - [ ] copy_to_kernel
// - [ ] SpotLight
// - [ ] AreaLight
// - [ ] SunLight
// - [ ] BackgroundLight
// - [ ] tag_update
// - [ ] has_contribution
// - [ ] get_shader
// - [ ] compute_bounds
// - [ ] apply_transform
// - [ ] get_uv_tiles
// - [ ] primitive_type
// - [ ] light_object_visibility_flags
// - [ ] LightManager
// - [ ] has_background_light
// - [ ] test_enabled_lights
// - [ ] device_update_distribution
// - [ ] light_tree_node_copy_to_device
// - [ ] light_tree_leaf_emitters_copy_and_flatten
// - [ ] light_tree_flatten
// - [ ] light_tree_emitters_copy_and_flatten
// - [ ] light_tree_specialize_nodes_flatten
// - [ ] device_update_tree
// - [ ] background_cdf
// - [ ] device_update_background
// - [ ] count_lights
