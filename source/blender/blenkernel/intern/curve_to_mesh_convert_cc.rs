//! Scaffold stub for upstream Blender file `source/blender/blenkernel/intern/curve_to_mesh_convert.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/curve_to_mesh_convert.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1098;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] CurvesInfo
// - [ ] ResultOffsets
// - [ ] CombinationInfo
// - [ ] segments_num_no_duplicate_edge
// - [ ] has_caps
// - [ ] fill_mesh_topology
// - [ ] mark_bezier_vector_edges_sharp
// - [ ] build_point_matrix
// - [ ] build_point_matrix_miter_scale
// - [ ] fill_mesh_positions
// - [ ] get_curves_info
// - [ ] offsets_contain_single_point
// - [ ] calculate_result_offsets
// - [ ] get_attribute_domain_for_mesh
// - [ ] should_add_attribute_to_mesh
// - [ ] evaluate_attribute
// - [ ] foreach_curve_combination
// - [ ] build_mesh_positions
// - [ ] copy_main_point_data_to_mesh_verts
// - [ ] copy_main_point_data_to_mesh_edges
// - [ ] copy_main_point_data_to_mesh_faces
// - [ ] try_sharing_point_data
// - [ ] try_direct_evaluate_point_data
// - [ ] copy_main_point_domain_attribute_to_mesh
// - [ ] copy_profile_point_data_to_mesh_verts
// - [ ] copy_profile_point_data_to_mesh_edges
// - [ ] copy_profile_point_data_to_mesh_faces
// - [ ] copy_profile_point_domain_attribute_to_mesh
// - [ ] copy_indices_to_offset_ranges
