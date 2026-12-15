//! Rust port of `extern/bullet2/src/btBulletCollisionCommon.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ body is not copied verbatim;
//! this is an independent safe-Rust reimplementation of its public
//! types/signatures and substantive logic (see STATUS for omissions).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/btBulletCollisionCommon.h";
pub const ORIGINAL_LINES: u32 = 65;
pub const STATUS: &str = "written";

/// Umbrella header: the upstream file is only an include list. It is
/// represented as data so build tooling can reproduce the same surface.
pub const INCLUDE_GUARD: &str = "BULLET_COLLISION_COMMON_H";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Include { pub path: &'static str, pub category: &'static str }
pub const INCLUDES: &[Include] = &[
    Include { path: "BulletCollision/CollisionDispatch/btCollisionWorld.h", category: "world" },
    Include { path: "BulletCollision/CollisionDispatch/btCollisionObject.h", category: "world" },
    Include { path: "BulletCollision/CollisionShapes/btBoxShape.h", category: "shape" },
    Include { path: "BulletCollision/CollisionShapes/btSphereShape.h", category: "shape" },
    Include { path: "BulletCollision/CollisionShapes/btCapsuleShape.h", category: "shape" },
    Include { path: "BulletCollision/CollisionShapes/btCylinderShape.h", category: "shape" },
    Include { path: "BulletCollision/CollisionShapes/btConeShape.h", category: "shape" },
    Include { path: "BulletCollision/CollisionShapes/btStaticPlaneShape.h", category: "shape" },
    Include { path: "BulletCollision/CollisionShapes/btConvexHullShape.h", category: "shape" },
    Include { path: "BulletCollision/CollisionShapes/btTriangleMesh.h", category: "shape" },
    Include { path: "BulletCollision/CollisionShapes/btConvexTriangleMeshShape.h", category: "shape" },
    Include { path: "BulletCollision/CollisionShapes/btBvhTriangleMeshShape.h", category: "shape" },
    Include { path: "BulletCollision/CollisionShapes/btScaledBvhTriangleMeshShape.h", category: "shape" },
    Include { path: "BulletCollision/CollisionShapes/btTriangleMeshShape.h", category: "shape" },
    Include { path: "BulletCollision/CollisionShapes/btTriangleIndexVertexArray.h", category: "shape" },
    Include { path: "BulletCollision/CollisionShapes/btCompoundShape.h", category: "shape" },
    Include { path: "BulletCollision/CollisionShapes/btTetrahedronShape.h", category: "shape" },
    Include { path: "BulletCollision/CollisionShapes/btEmptyShape.h", category: "shape" },
    Include { path: "BulletCollision/CollisionShapes/btMultiSphereShape.h", category: "shape" },
    Include { path: "BulletCollision/CollisionShapes/btUniformScalingShape.h", category: "shape" },
    Include { path: "BulletCollision/CollisionDispatch/btSphereSphereCollisionAlgorithm.h", category: "narrowphase" },
    Include { path: "BulletCollision/CollisionDispatch/btDefaultCollisionConfiguration.h", category: "dispatch" },
    Include { path: "BulletCollision/CollisionDispatch/btCollisionDispatcher.h", category: "dispatch" },
    Include { path: "BulletCollision/BroadphaseCollision/btSimpleBroadphase.h", category: "broadphase" },
    Include { path: "BulletCollision/BroadphaseCollision/btAxisSweep3.h", category: "broadphase" },
    Include { path: "BulletCollision/BroadphaseCollision/btDbvtBroadphase.h", category: "broadphase" },
    Include { path: "LinearMath/btQuaternion.h", category: "math" },
    Include { path: "LinearMath/btTransform.h", category: "math" },
    Include { path: "LinearMath/btDefaultMotionState.h", category: "math" },
    Include { path: "LinearMath/btQuickprof.h", category: "math" },
    Include { path: "LinearMath/btIDebugDraw.h", category: "math" },
    Include { path: "LinearMath/btSerializer.h", category: "math" },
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
