//! Scaffold stub for upstream Blender file `source/blender/blenkernel/intern/collision.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/collision.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1752;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] ColDetectData
// - [ ] SelfColDetectData
// - [ ] collision_move_object
// - [ ] bvhtree_build_from_mvert
// - [ ] bvhtree_update_from_mvert
// - [ ] next_ind
// - [ ] compute_collision_point_tri_tri
// - [ ] compute_collision_point_edge_tri
// - [ ] collision_compute_barycentric
// - [ ] collision_interpolateOnTriangle
// - [ ] cloth_collision_impulse_vert
// - [ ] cloth_collision_response_static
// - [ ] cloth_selfcollision_response_static
// - [ ] cloth_bvh_collision_is_active
// - [ ] cloth_collision
// - [ ] cloth_bvh_selfcollision_is_active
// - [ ] cloth_selfcollision
// - [ ] hair_collision
// - [ ] add_collision_object
// - [ ] BKE_collision_relations_create
// - [ ] BKE_collision_relations_free
// - [ ] BKE_collision_objects_create
// - [ ] BKE_collision_objects_free
// - [ ] BKE_collider_cache_create
// - [ ] BKE_collider_cache_free
// - [ ] cloth_bvh_objcollisions_nearcheck
// - [ ] cloth_bvh_selfcollisions_nearcheck
// - [ ] cloth_bvh_objcollisions_resolve
// - [ ] cloth_bvh_selfcollisions_resolve
