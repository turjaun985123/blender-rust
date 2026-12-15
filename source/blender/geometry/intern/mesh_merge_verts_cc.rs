//! Scaffold stub for upstream Blender file `source/blender/geometry/intern/mesh_merge_verts.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/mesh_merge_verts.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1450;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] WeldFace
// - [ ] RemovedFacesAndCorners
// - [ ] WeldMesh
// - [ ] MergePropagationMap
// - [ ] WeldVertexCluster
// - [ ] foreach_weld_face_corner
// - [ ] weld_assert_removed_edges_num
// - [ ] weld_assert_removed_faces_and_corners_num
// - [ ] weld_assert_face_no_vert_repetition
// - [ ] find_affected_verts
// - [ ] find_collapsed_and_weld_edges
// - [ ] find_duplicate_edges
// - [ ] weld_face_corner_ctx_alloc
// - [ ] weld_face_split_recursive
// - [ ] collapse_weld_face
// - [ ] weld_face_corner_ctx_setup_collapsed_and_split
// - [ ] weld_face_find_doubles
// - [ ] weld_mesh_context_create
// - [ ] merge_survivors
// - [ ] merge_propagation_map
// - [ ] merge_src_to_dst_map
// - [ ] copy_and_mix_attributes
// - [ ] mix_vertex_groups
// - [ ] get_vertex_group_names
// - [ ] create_merged_mesh
// - [ ] mesh_merge_by_distance_all
// - [ ] mesh_merge_by_distance_connected
// - [ ] mesh_merge_verts
