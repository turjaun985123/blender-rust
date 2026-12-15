//! Rust port of `extern/bullet2/src/btBulletDynamicsCommon.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ body is not copied verbatim;
//! this is an independent safe-Rust reimplementation of its public
//! types/signatures and substantive logic (see STATUS for omissions).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/btBulletDynamicsCommon.h";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written";

/// Umbrella header: the upstream file is only an include list. It is
/// represented as data so build tooling can reproduce the same surface.
pub const INCLUDE_GUARD: &str = "BULLET_DYNAMICS_COMMON_H";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Include { pub path: &'static str, pub category: &'static str }
pub const INCLUDES: &[Include] = &[
    Include { path: "btBulletCollisionCommon.h", category: "collision" },
    Include { path: "BulletDynamics/Dynamics/btDiscreteDynamicsWorld.h", category: "world" },
    Include { path: "BulletDynamics/Dynamics/btSimpleDynamicsWorld.h", category: "world" },
    Include { path: "BulletDynamics/Dynamics/btRigidBody.h", category: "body" },
    Include { path: "BulletDynamics/ConstraintSolver/btPoint2PointConstraint.h", category: "constraint" },
    Include { path: "BulletDynamics/ConstraintSolver/btHingeConstraint.h", category: "constraint" },
    Include { path: "BulletDynamics/ConstraintSolver/btConeTwistConstraint.h", category: "constraint" },
    Include { path: "BulletDynamics/ConstraintSolver/btGeneric6DofConstraint.h", category: "constraint" },
    Include { path: "BulletDynamics/ConstraintSolver/btSliderConstraint.h", category: "constraint" },
    Include { path: "BulletDynamics/ConstraintSolver/btGeneric6DofSpringConstraint.h", category: "constraint" },
    Include { path: "BulletDynamics/ConstraintSolver/btUniversalConstraint.h", category: "constraint" },
    Include { path: "BulletDynamics/ConstraintSolver/btHinge2Constraint.h", category: "constraint" },
    Include { path: "BulletDynamics/ConstraintSolver/btGearConstraint.h", category: "constraint" },
    Include { path: "BulletDynamics/ConstraintSolver/btFixedConstraint.h", category: "constraint" },
    Include { path: "BulletDynamics/ConstraintSolver/btSequentialImpulseConstraintSolver.h", category: "solver" },
    Include { path: "BulletDynamics/Vehicle/btRaycastVehicle.h", category: "vehicle" },
];
pub fn include_paths() -> Vec<&'static str> { INCLUDES.iter().map(|i| i.path).collect() }
pub fn includes_in_category(cat: &str) -> Vec<&'static str> {
    INCLUDES.iter().filter(|i| i.category == cat).map(|i| i.path).collect() }
pub fn categories() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = Vec::new();
    for i in INCLUDES { if !v.contains(&i.category) { v.push(i.category); } } v }
pub fn has_include(path: &str) -> bool { INCLUDES.iter().any(|i| i.path == path) }
pub fn include_count() -> usize { INCLUDES.len() }
/// Header stem (file name without directory/extension), e.g. `btBoxShape`.
pub fn header_stem(path: &str) -> &str {
    let file = path.rsplit('/').next().unwrap_or(path);
    file.strip_suffix(".h").unwrap_or(file) }
pub fn stems() -> Vec<&'static str> { INCLUDES.iter().map(|i| header_stem(i.path)).collect() }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn manifest() {
        assert_eq!(include_count(), INCLUDES.len());
        assert!(!categories().is_empty());
        assert!(stems().iter().all(|s| !s.is_empty()));
    } }
