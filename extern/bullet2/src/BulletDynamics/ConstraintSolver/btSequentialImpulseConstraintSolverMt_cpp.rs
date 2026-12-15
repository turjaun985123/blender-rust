//! Scaffold stub for upstream Blender file `extern/bullet2/src/BulletDynamics/ConstraintSolver/btSequentialImpulseConstraintSolverMt.cpp`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btSequentialImpulseConstraintSolverMt.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1554;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] SetupContactConstraintsLoop
// - [ ] CollectContactManifoldCachedInfoLoop
// - [ ] AllocContactConstraintsLoop
// - [ ] InitJointsLoop
// - [ ] ConvertJointsLoop
// - [ ] ConvertBodiesLoop
// - [ ] ContactSplitPenetrationImpulseSolverLoop
// - [ ] JointSolverLoop
// - [ ] ContactSolverLoop
// - [ ] ContactFrictionSolverLoop
// - [ ] InterleavedContactSolverLoop
// - [ ] ContactRollingFrictionSolverLoop
// - [ ] WriteContactPointsLoop
// - [ ] WriteJointsLoop
// - [ ] WriteBodiesLoop
// - [ ] btSequentialImpulseConstraintSolverMt
// - [ ] setupBatchedContactConstraints
// - [ ] setupBatchedJointConstraints
// - [ ] internalSetupContactConstraints
// - [ ] setupAllContactConstraints
// - [ ] getOrInitSolverBodyThreadsafe
// - [ ] internalCollectContactManifoldCachedInfo
// - [ ] internalAllocContactConstraints
// - [ ] allocAllContactConstraints
// - [ ] convertContacts
// - [ ] internalInitMultipleJoints
// - [ ] internalConvertMultipleJoints
// - [ ] convertJoints
// - [ ] internalConvertBodies
// - [ ] convertBodies
