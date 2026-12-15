//! Scaffold stub for upstream Blender file `source/blender/blenkernel/intern/rigidbody.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/rigidbody.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2520;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] rbCollisionShape
// - [ ] rbConstraint
// - [ ] rbDynamicsWorld
// - [ ] rbRigidBody
// - [ ] blender
// - [ ] RigidBodyWorld_Runtime
// - [ ] KinematicSubstepData
// - [ ] BKE_rigidbody_world_init_runtime
// - [ ] BKE_rigidbody_world_physics
// - [ ] BKE_rigidbody_free_world
// - [ ] BKE_rigidbody_free_object
// - [ ] BKE_rigidbody_free_constraint
// - [ ] BKE_rigidbody_is_affected_by_simulation
// - [ ] rigidbody_get_mesh
// - [ ] rigidbody_get_shape_convexhull_from_mesh
// - [ ] rigidbody_get_shape_trimesh_from_mesh
// - [ ] rigidbody_validate_sim_shape_helper
// - [ ] rigidbody_validate_sim_shape
// - [ ] BKE_rigidbody_calc_volume
// - [ ] BKE_rigidbody_calc_center_of_mass
// - [ ] rigidbody_validate_sim_object
// - [ ] rigidbody_constraint_init_spring
// - [ ] rigidbody_constraint_set_limits
// - [ ] rigidbody_validate_sim_constraint
// - [ ] BKE_rigidbody_validate_sim_world
// - [ ] BKE_rigidbody_create_world
// - [ ] BKE_rigidbody_world_copy
// - [ ] BKE_rigidbody_world_groups_relink
// - [ ] BKE_rigidbody_create_object
// - [ ] BKE_rigidbody_create_constraint
