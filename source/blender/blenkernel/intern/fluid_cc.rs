//! Scaffold stub for upstream Blender file `source/blender/blenkernel/intern/fluid.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/fluid.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 5072;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] FluidObjectBB
// - [ ] ObstaclesFromDMData
// - [ ] EmitFromParticlesData
// - [ ] EmitFromDMData
// - [ ] UpdateEffectorsData
// - [ ] BKE_fluid_reallocate_fluid
// - [ ] BKE_fluid_reallocate_copy_fluid
// - [ ] BKE_fluid_cache_free_all
// - [ ] BKE_fluid_cache_free
// - [ ] manta_pos_to_cell
// - [ ] manta_set_domain_from_mesh
// - [ ] update_final_gravity
// - [ ] fluid_modifier_init
// - [ ] get_light
// - [ ] clamp_bounds_in_domain
// - [ ] is_static_object
// - [ ] bb_boundInsert
// - [ ] bb_allocateData
// - [ ] bb_freeData
// - [ ] bb_combineMaps
// - [ ] apply_effector_fields
// - [ ] update_velocities
// - [ ] obstacles_from_mesh_task_cb
// - [ ] obstacles_from_mesh
// - [ ] ensure_obstaclefields
// - [ ] update_obstacleflags
// - [ ] escape_effectorobject
// - [ ] compute_obstaclesemission
// - [ ] update_obstacles
