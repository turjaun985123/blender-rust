//! Scaffold stub for upstream Blender file `source/blender/blenkernel/intern/pbvh_uv_islands.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/pbvh_uv_islands.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1681;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] FanSegment
// - [ ] Fan
// - [ ] HeapEntry
// - [ ] uv_edge_append_to_uv_verts
// - [ ] uv_primitive_append_to_uv_edges
// - [ ] uv_primitive_append_to_uv_verts
// - [ ] primitive_get_other_uv_vert
// - [ ] get_uv_corner
// - [ ] tri_contains_verts
// - [ ] face_corner_of_edge
// - [ ] faces_have_shared_uv_edge
// - [ ] mesh_data_init_topology
// - [ ] mesh_data_init_primitive_uv_island_ids
// - [ ] mesh_data_init
// - [ ] MeshData
// - [ ] uv_vert_init_flags
// - [ ] UVVert
// - [ ] has_same_verts
// - [ ] get_other_uv_vert
// - [ ] lookup
// - [ ] lookup_or_create
// - [ ] add_primitive
// - [ ] extract_borders
// - [ ] add_uv_primitive_shared_uv_edge
// - [ ] find_fill_primitive
// - [ ] add_uv_primitive_fill
// - [ ] extend_at_vert
// - [ ] reset_extendability_flags
// - [ ] extend_border
