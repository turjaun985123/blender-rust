//! Configuration tables for the CMake consistency checker: ignored sources, allowed-missing references, ignored CMake files.
//!
//! Converted from upstream Blender `tools/check_source/check_cmake_consistency_config.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_source/check_cmake_consistency_config.py";
pub const ORIGINAL_LINES: u32 = 142;
pub const STATUS: &str = "written";

/// Source paths (substrings) CMake need not account for.
pub const IGNORE_SOURCE: &[&str] = &[
    "/lib/",
    "/test/",
    "/tests/gtests/",
    "extern/audaspace/",
    "extern/quadriflow/3rd/",
    "extern/mantaflow/",
    "extern/Eigen3/",
    "source/creator/blender_launcher_win32.c",
    "source/blender/freestyle/FRS_precomp.h",
    "extern/bullet2/src/BulletCollision/CollisionDispatch/btBox2dBox2dCollisionAlgorithm.cpp",
    "extern/bullet2/src/BulletCollision/CollisionDispatch/btConvex2dConvex2dAlgorithm.cpp",
    "extern/bullet2/src/BulletCollision/CollisionDispatch/btInternalEdgeUtility.cpp",
    "extern/bullet2/src/BulletCollision/CollisionShapes/btBox2dShape.cpp",
    "extern/bullet2/src/BulletCollision/CollisionShapes/btConvex2dShape.cpp",
    "extern/bullet2/src/BulletDynamics/Character/btKinematicCharacterController.cpp",
    "extern/bullet2/src/BulletDynamics/ConstraintSolver/btHinge2Constraint.cpp",
    "extern/bullet2/src/BulletDynamics/ConstraintSolver/btUniversalConstraint.cpp",
    "extern/bullet2/src/BulletCollision/BroadphaseCollision/btAxisSweep3Internal.h",
    "extern/bullet2/src/BulletCollision/CollisionDispatch/btBox2dBox2dCollisionAlgorithm.h",
    "extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionDispatcherMt.h",
    "extern/bullet2/src/BulletCollision/CollisionDispatch/btConvex2dConvex2dAlgorithm.h",
    "extern/bullet2/src/BulletCollision/CollisionDispatch/btInternalEdgeUtility.h",
    "extern/bullet2/src/BulletCollision/CollisionShapes/btBox2dShape.h",
    "extern/bullet2/src/BulletCollision/CollisionShapes/btConvex2dShape.h",
    "extern/bullet2/src/BulletCollision/Gimpact/btContactProcessingStructs.h",
    "extern/bullet2/src/BulletCollision/Gimpact/btGImpactBvhStructs.h",
    "extern/bullet2/src/BulletCollision/Gimpact/btGImpactQuantizedBvhStructs.h",
    "extern/bullet2/src/BulletCollision/Gimpact/gim_pair.h",
    "extern/bullet2/src/BulletDynamics/Character/btKinematicCharacterController.h",
    "extern/bullet2/src/BulletDynamics/ConstraintSolver/btBatchedConstraints.h",
    "extern/bullet2/src/BulletDynamics/ConstraintSolver/btHinge2Constraint.h",
    "extern/bullet2/src/BulletDynamics/ConstraintSolver/btSequentialImpulseConstraintSolverMt.h",
    "extern/bullet2/src/BulletDynamics/ConstraintSolver/btUniversalConstraint.h",
    "extern/bullet2/src/BulletDynamics/Dynamics/btDiscreteDynamicsWorldMt.h",
    "extern/bullet2/src/BulletDynamics/Dynamics/btSimulationIslandManagerMt.h",
    "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyFixedConstraint.h",
    "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyGearConstraint.h",
    "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyInplaceSolverIslandCallback.h",
    "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyMLCPConstraintSolver.h",
    "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodySliderConstraint.h",
    "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodySphericalJointMotor.h",
    "extern/bullet2/src/BulletSoftBody/DeformableBodyInplaceSolverIslandCallback.h",
    "extern/bullet2/src/BulletSoftBody/btCGProjection.h",
    "extern/bullet2/src/BulletSoftBody/btConjugateGradient.h",
    "extern/bullet2/src/BulletSoftBody/btConjugateResidual.h",
    "extern/bullet2/src/BulletSoftBody/btDeformableBackwardEulerObjective.h",
    "extern/bullet2/src/BulletSoftBody/btDeformableBodySolver.h",
    "extern/bullet2/src/BulletSoftBody/btDeformableContactConstraint.h",
    "extern/bullet2/src/BulletSoftBody/btDeformableContactProjection.h",
    "extern/bullet2/src/BulletSoftBody/btDeformableCorotatedForce.h",
    "extern/bullet2/src/BulletSoftBody/btDeformableGravityForce.h",
    "extern/bullet2/src/BulletSoftBody/btDeformableLagrangianForce.h",
    "extern/bullet2/src/BulletSoftBody/btDeformableLinearElasticityForce.h",
    "extern/bullet2/src/BulletSoftBody/btDeformableMassSpringForce.h",
    "extern/bullet2/src/BulletSoftBody/btDeformableMousePickingForce.h",
    "extern/bullet2/src/BulletSoftBody/btDeformableMultiBodyConstraintSolver.h",
    "extern/bullet2/src/BulletSoftBody/btDeformableMultiBodyDynamicsWorld.h",
    "extern/bullet2/src/BulletSoftBody/btDeformableNeoHookeanForce.h",
    "extern/bullet2/src/BulletSoftBody/btKrylovSolver.h",
    "extern/bullet2/src/BulletSoftBody/btPreconditioner.h",
    "extern/bullet2/src/BulletSoftBody/btSoftMultiBodyDynamicsWorld.h",
    "extern/bullet2/src/BulletSoftBody/poly34.h",
    "extern/bullet2/src/LinearMath/TaskScheduler/btThreadSupportInterface.h",
    "extern/bullet2/src/LinearMath/btImplicitQRSVD.h",
    "extern/bullet2/src/LinearMath/btModifiedGramSchmidt.h",
    "extern/bullet2/src/LinearMath/btReducedVector.h",
    "extern/bullet2/src/LinearMath/btThreads.h",
    "doc/doxygen/doxygen.extern.h",
    "doc/doxygen/doxygen.intern.h",
    "doc/doxygen/doxygen.main.h",
    "doc/doxygen/doxygen.source.h",
    "build_files/build_environment/patches/config_gmpxx.h",
    "intern/libmv/libmv/multiview/test_data_sets.h",
];

/// Per-CMake-file referenced paths allowed to be missing on disk
/// (e.g. HIPRT headers provided by the SDK).
pub const IGNORE_SOURCE_MISSING: &[(&str, &[&str])] = &[
    ("intern/cycles/kernel/device/hiprt/CMakeLists.txt", &["hiprt/impl/Aabb.h", "hiprt/impl/BvhNode.h", "hiprt/impl/Geometry.h", "hiprt/impl/hiprt_device_impl.h", "hiprt/impl/hiprt_kernels_bitcode.h", "hiprt/impl/Instance.h", "hiprt/impl/QrDecomposition.h", "hiprt/impl/Quaternion.h", "hiprt/impl/Scene.h", "hiprt/impl/Transform.h", "hiprt/impl/Triangle.h", "hiprt/hiprt_common.h", "hiprt/hiprt_device.h", "hiprt/hiprt_math.h", "hiprt/hiprt_types.h", "hiprt/hiprt_vec.h"]),
];

/// CMake files not scanned at all.
pub const IGNORE_CMAKE: &[&str] = &[
    "extern/audaspace/CMakeLists.txt",
];

pub const UTF8_CHECK: bool = true;

/// Directory layout relative to this file: source is two levels up,
/// the reference build dir is a sibling `build/` of the source tree.
pub const SOURCE_DIR_REL: &str = "../..";
pub const BUILD_DIR_REL_TO_SOURCE: &str = "../build";

pub fn is_ignored_source(path: &str) -> bool {
    IGNORE_SOURCE.iter().any(|p| path.contains(p))
}

pub fn is_ignored_cmake(path: &str) -> bool {
    IGNORE_CMAKE.iter().any(|p| path.contains(p))
}

pub fn ignored_missing_for(cmake_rel_path: &str) -> &'static [&'static str] {
    IGNORE_SOURCE_MISSING
        .iter()
        .find(|(k, _)| *k == cmake_rel_path)
        .map(|(_, v)| *v)
        .unwrap_or(&[])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables() {
        assert!(is_ignored_source("/src/lib/foo.c"));
        assert!(is_ignored_cmake("extern/audaspace/CMakeLists.txt"));
        assert!(!ignored_missing_for("intern/cycles/kernel/device/hiprt/CMakeLists.txt").is_empty());
        assert!(ignored_missing_for("nope/CMakeLists.txt").is_empty());
        assert!(UTF8_CHECK);
    }
}
