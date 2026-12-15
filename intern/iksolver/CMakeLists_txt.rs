//! Rust mirror of `intern/iksolver/CMakeLists.txt`: build description as data.
//! Upstream commit 7d892b4e. No build system is executed here.
pub const ORIGINAL_PATH: &str = "intern/iksolver/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_intern_iksolver";
pub const INCLUDE_DIRS: &[&str] = &["intern", "../memutil"];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &[
    "intern/IK_QJacobian.cpp",
    "intern/IK_QJacobianSolver.cpp",
    "intern/IK_QSegment.cpp",
    "intern/IK_QTask.cpp",
    "intern/IK_Solver.cpp",
    "extern/IK_solver.h",
    "intern/IK_Math.h",
    "intern/IK_QJacobian.h",
    "intern/IK_QJacobianSolver.h",
    "intern/IK_QSegment.h",
    "intern/IK_QTask.h",
];
/// Private link dependency (Eigen in upstream; this port is dependency-free,
/// the name is retained for build-graph parity).
pub const LINK_LIBRARIES: &[&str] = &["bf::dependencies::eigen"];

pub fn is_source(path: &str) -> bool { SOURCES.contains(&path) }
pub fn translation_units() -> impl Iterator<Item = &'static str> {
    SOURCES.iter().copied().filter(|s| s.ends_with(".cpp"))
}
pub fn headers() -> impl Iterator<Item = &'static str> {
    SOURCES.iter().copied().filter(|s| s.ends_with(".h"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manifest_shape() {
        assert_eq!(SOURCES.len(), 11);
        assert_eq!(translation_units().count(), 5);
        assert_eq!(headers().count(), 6);
        assert!(is_source("extern/IK_solver.h"));
        assert!(!is_source("intern/IK_Solver.h"));
    }
}
