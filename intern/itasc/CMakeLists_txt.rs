//! Rust port of upstream Blender file `intern/itasc/CMakeLists.txt`.
//! Upstream commit: 7d892b4e. Build manifest: bf_intern_itasc library, 83 SRC entries, public Eigen dependency.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/CMakeLists.txt";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 106;
/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Library target created by `blender_add_lib`.
pub const LIBRARY_NAME: &str = "bf_intern_itasc";
/// `remove_strict_flags()` is called before the target is defined.
pub const REMOVE_STRICT_FLAGS: bool = true;
/// Include directories (`INC`): none.
pub const INC: &[&str] = &[];
/// System include directories (`INC_SYS`): none.
pub const INC_SYS: &[&str] = &[];
/// Linked libraries (`LIB`): Eigen, publicly.
pub const LIB_PUBLIC: &[&str] = &["bf::dependencies::eigen"];

/// Every entry of `SRC`, in upstream order: 14 iTaSC sources,
/// 21 KDL sources, 14 iTaSC headers, 31 KDL headers and
/// 3 KDL inline files (83 entries total).
pub const SRC: &[&str] = &[
    "Armature.cpp",
    "Cache.cpp",
    "ConstraintSet.cpp",
    "ControlledObject.cpp",
    "CopyPose.cpp",
    "Distance.cpp",
    "FixedObject.cpp",
    "MovingFrame.cpp",
    "Scene.cpp",
    "UncontrolledObject.cpp",
    "WDLSSolver.cpp",
    "WSDLSSolver.cpp",
    "WorldObject.cpp",
    "eigen_types.cpp",
    "kdl/chain.cpp",
    "kdl/chainfksolverpos_recursive.cpp",
    "kdl/chainjnttojacsolver.cpp",
    "kdl/frameacc.cpp",
    "kdl/frames.cpp",
    "kdl/frames_io.cpp",
    "kdl/framevel.cpp",
    "kdl/inertia.cpp",
    "kdl/jacobian.cpp",
    "kdl/jntarray.cpp",
    "kdl/jntarrayacc.cpp",
    "kdl/jntarrayvel.cpp",
    "kdl/joint.cpp",
    "kdl/kinfam_io.cpp",
    "kdl/segment.cpp",
    "kdl/tree.cpp",
    "kdl/treefksolverpos_recursive.cpp",
    "kdl/treejnttojacsolver.cpp",
    "kdl/utilities/error_stack.cpp",
    "kdl/utilities/utility.cpp",
    "kdl/utilities/utility_io.cpp",
    "Armature.hpp",
    "Cache.hpp",
    "ConstraintSet.hpp",
    "ControlledObject.hpp",
    "CopyPose.hpp",
    "Distance.hpp",
    "FixedObject.hpp",
    "MovingFrame.hpp",
    "Object.hpp",
    "Scene.hpp",
    "Solver.hpp",
    "UncontrolledObject.hpp",
    "WDLSSolver.hpp",
    "WSDLSSolver.hpp",
    "WorldObject.hpp",
    "eigen_types.hpp",
    "kdl/chain.hpp",
    "kdl/chainfksolver.hpp",
    "kdl/chainfksolverpos_recursive.hpp",
    "kdl/chainjnttojacsolver.hpp",
    "kdl/frameacc.hpp",
    "kdl/frames.hpp",
    "kdl/frames_io.hpp",
    "kdl/framevel.hpp",
    "kdl/inertia.hpp",
    "kdl/jacobian.hpp",
    "kdl/jntarray.hpp",
    "kdl/jntarrayacc.hpp",
    "kdl/jntarrayvel.hpp",
    "kdl/joint.hpp",
    "kdl/kinfam_io.hpp",
    "kdl/segment.hpp",
    "kdl/tree.hpp",
    "kdl/treefksolver.hpp",
    "kdl/treefksolverpos_recursive.hpp",
    "kdl/treejnttojacsolver.hpp",
    "kdl/utilities/error.h",
    "kdl/utilities/error_stack.h",
    "kdl/utilities/kdl-config.h",
    "kdl/utilities/rall1d.h",
    "kdl/utilities/rall2d.h",
    "kdl/utilities/svd_eigen_HH.hpp",
    "kdl/utilities/traits.h",
    "kdl/utilities/utility.h",
    "kdl/utilities/utility_io.h",
    "kdl/frameacc.inl",
    "kdl/frames.inl",
    "kdl/framevel.inl",
];

pub fn source_count() -> usize { SRC.len() }
pub fn cpp_sources() -> impl Iterator<Item = &&'static str> {
    SRC.iter().filter(|p| p.ends_with(".cpp"))
}
pub fn header_files() -> impl Iterator<Item = &&'static str> {
    SRC.iter().filter(|p| !p.ends_with(".cpp"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manifest_shape() {
        assert_eq!(LIBRARY_NAME, "bf_intern_itasc");
        assert!(REMOVE_STRICT_FLAGS);
        assert!(INC.is_empty() && INC_SYS.is_empty());
        assert_eq!(LIB_PUBLIC, &["bf::dependencies::eigen"]);
        assert_eq!(source_count(), 83);
        assert_eq!(cpp_sources().count(), 35);
        assert_eq!(header_files().count(), 48);
        assert_eq!(SRC[0], "Armature.cpp");
        assert_eq!(SRC[82], "kdl/framevel.inl");
    }
}
