//! Rust port of upstream Blender file `source/blender/blenlib/tests/performance/CMakeLists.txt` (commit 7d892b4e).
//! Write-only conversion: the CMake data is represented as const data; the
//! test below checks it matches the upstream file. No build is performed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/performance/CMakeLists.txt";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 36;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// `set(INC ...)` include directories.
pub const INC: [&str; 3] = [".", "..", "../.."];

/// `set(INC_SYS ...)` system include directories (empty upstream).
pub const INC_SYS: [&str; 0] = [];

/// `set(LIB PRIVATE ...)` linked libraries.
pub const LIB: [&str; 3] = ["bf_blenlib", "bf::dna", "bf::intern::guardedalloc"];

/// One `blender_add_test_performance_executable(name "${SRC}" ...)` call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerformanceExecutable {
    pub name: &'static str,
    pub src: &'static [&'static str],
}

/// All performance test executables declared upstream, in order. Each uses
/// the same `INC`, `INC_SYS` and `LIB` above.
pub const PERFORMANCE_EXECUTABLES: [PerformanceExecutable; 3] = [
    PerformanceExecutable { name: "BLI_map_performance", src: &["BLI_map_performance_test.cc"] },
    PerformanceExecutable { name: "BLI_group_indices", src: &["BLI_group_indices.cc"] },
    PerformanceExecutable {
        name: "BLI_kdtree_performance",
        src: &["BLI_kdtree_performance_test.cc"],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmake_data() {
        assert_eq!(INC, [".", "..", "../.."]);
        assert!(INC_SYS.is_empty());
        assert_eq!(LIB, ["bf_blenlib", "bf::dna", "bf::intern::guardedalloc"]);
        assert_eq!(PERFORMANCE_EXECUTABLES.len(), 3);
        assert_eq!(PERFORMANCE_EXECUTABLES[0].name, "BLI_map_performance");
        assert_eq!(PERFORMANCE_EXECUTABLES[0].src, ["BLI_map_performance_test.cc"]);
        assert_eq!(PERFORMANCE_EXECUTABLES[1].name, "BLI_group_indices");
        assert_eq!(PERFORMANCE_EXECUTABLES[1].src, ["BLI_group_indices.cc"]);
        assert_eq!(PERFORMANCE_EXECUTABLES[2].name, "BLI_kdtree_performance");
        assert_eq!(PERFORMANCE_EXECUTABLES[2].src, ["BLI_kdtree_performance_test.cc"]);
    }
}
