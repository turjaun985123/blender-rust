//! Scaffold stub for upstream Blender file `source/blender/blenkernel/intern/multires_unsubdivide.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/multires_unsubdivide.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1361;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] is_vertex_in_id
// - [ ] is_vertex_pole_three
// - [ ] is_vertex_pole
// - [ ] unsubdivide_find_any_pole
// - [ ] unsubdivide_is_all_quads
// - [ ] is_vertex_diagonal
// - [ ] unsubdivide_face_center_vertex_tag
// - [ ] unsubdivide_is_center_vertex_tag_valid
// - [ ] unsubdivide_tag_disconnected_mesh_element
// - [ ] unsubdivide_init_elem_ids
// - [ ] unsubdivide_build_base_mesh_from_tags
// - [ ] multires_unsubdivide_single_level
// - [ ] edge_step
// - [ ] face_step
// - [ ] get_initial_edge_y
// - [ ] write_loop_in_face_grid
// - [ ] write_face_grid_in_unsubdivide_grid
// - [ ] store_grid_data
// - [ ] store_vertex_data
// - [ ] multires_unsubdivide_extract_single_grid_from_face_edge
// - [ ] unsubdivide_walk_to_tagged_vert
// - [ ] multires_unsubdivide_get_grid_corners_on_base_mesh
// - [ ] get_bmesh_from_mesh
// - [ ] multires_unsubdivide_free_original_datalayers
// - [ ] multires_unsubdivide_add_original_index_datalayers
// - [ ] multires_unsubdivide_prepare_original_bmesh_for_extract
// - [ ] multires_unsubdivide_flip_grid_x_axis
// - [ ] multires_unsubdivide_extract_grids
// - [ ] multires_unsubdivide_private_extract_data_free
