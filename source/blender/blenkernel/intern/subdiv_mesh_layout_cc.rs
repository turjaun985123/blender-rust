//! Scaffold stub for upstream Blender file `source/blender/blenkernel/intern/subdiv_mesh_layout.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/subdiv_mesh_layout.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1227;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] TraversalContext
// - [ ] FaceCornerOutputs
// - [ ] num_ptex_faces_per_face_get
// - [ ] num_edges_per_ptex_face_get
// - [ ] num_inner_edges_per_ptex_face_get
// - [ ] num_faces_per_ptex_get
// - [ ] ptex_face_resolution_get
// - [ ] build_mesh_layout
// - [ ] context_from_mesh
// - [ ] subdiv_foreach_inner_vertices_regular
// - [ ] subdiv_foreach_inner_vertices_special
// - [ ] face_corner_ptex_coord
// - [ ] fill_face_corner_edge_ptex_coords
// - [ ] fill_inner_vert_ptex_coords
// - [ ] subdiv_foreach_edges_row
// - [ ] subdiv_foreach_edges_column
// - [ ] subdiv_foreach_edges_all_patches_regular
// - [ ] subdiv_foreach_edges_all_patches_special
// - [ ] fill_base_edge_edges
// - [ ] fill_inner_edges
// - [ ] rotate_indices
// - [ ] subdiv_foreach_loops_of_face
// - [ ] subdiv_foreach_loops_corner_index
// - [ ] subdiv_foreach_loops_regular
// - [ ] subdiv_foreach_loops_special
// - [ ] subdiv_foreach_loops
// - [ ] fill_corner_verts_and_edges
// - [ ] fill_corner_ptex_coords
