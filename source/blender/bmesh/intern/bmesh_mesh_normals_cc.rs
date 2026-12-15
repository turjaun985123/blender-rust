//! Scaffold stub for upstream Blender file `source/blender/bmesh/intern/bmesh_mesh_normals.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_mesh_normals.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2426;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] BMVertsCalcNormalsWithCoordsData
// - [ ] BMLoopsCalcNormalsWithCoordsData
// - [ ] BMLoopsCalcNormalsWithCoords_TLS
// - [ ] bm_vert_calc_normals_accum_loop
// - [ ] bm_vert_calc_normals_accum
// - [ ] bm_vert_calc_normals_from_coincident_verts
// - [ ] bm_vert_calc_normals_impl
// - [ ] bm_vert_calc_normals_cb
// - [ ] bm_vert_calc_normals_with_coords
// - [ ] bm_vert_calc_normals_with_coords_cb
// - [ ] bm_mesh_verts_calc_normals
// - [ ] bm_face_calc_normals_cb
// - [ ] BM_mesh_normals_update_ex
// - [ ] BM_mesh_normals_update
// - [ ] BM_mesh_normals_update_with_partial_ex
// - [ ] BM_mesh_normals_update_with_partial
// - [ ] BM_verts_calc_normal_vcos
// - [ ] BM_normals_loops_edges_tag
// - [ ] bm_mesh_edges_sharp_tag
// - [ ] BM_edges_sharp_from_angle_set
// - [ ] BM_loop_check_cyclic_smooth_fan
// - [ ] bm_mesh_loops_calc_normals_for_loop
// - [ ] bm_loop_index_cmp
// - [ ] bm_edge_is_smooth_no_angle_test
// - [ ] bm_edge_tag_from_smooth
// - [ ] bm_edge_tag_from_smooth_and_set_sharp
// - [ ] bm_mesh_loops_calc_normals_for_vert_with_clnors
// - [ ] bm_mesh_loops_calc_normals_for_vert_without_clnors
// - [ ] bm_mesh_loops_calc_normals__single_threaded
