//! Scaffold stub for upstream Blender file `intern/rigidbody/rb_bullet_api.cpp`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/rigidbody/rb_bullet_api.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1297;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] rbDynamicsWorld
// - [ ] rbRigidBody
// - [ ] rbVert
// - [ ] rbTri
// - [ ] rbMeshData
// - [ ] rbCollisionShape
// - [ ] rbFilterCallback
// - [ ] copy_v3_btvec3
// - [ ] copy_quat_btquat
// - [ ] RB_dworld_new
// - [ ] RB_dworld_delete
// - [ ] RB_dworld_get_gravity
// - [ ] RB_dworld_set_gravity
// - [ ] RB_dworld_set_solver_iterations
// - [ ] RB_dworld_set_split_impulse
// - [ ] RB_dworld_step_simulation
// - [ ] RB_dworld_export
// - [ ] RB_dworld_add_body
// - [ ] RB_dworld_remove_body
// - [ ] RB_world_convex_sweep_test
// - [ ] RB_body_new
// - [ ] RB_body_delete
// - [ ] RB_body_set_collision_shape
// - [ ] RB_body_get_mass
// - [ ] RB_body_set_mass
// - [ ] RB_body_get_friction
// - [ ] RB_body_set_friction
// - [ ] RB_body_get_restitution
// - [ ] RB_body_set_restitution
// - [ ] RB_body_get_linear_damping
