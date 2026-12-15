//! Build description for the dual-contouring library (`bf_intern_dualcon`):
//! include dirs, source list and the Eigen dependency, as data.
//!
//! Dual-contouring conversion (write-only batch DUA2): the upstream
//! CMake lists are extracted fully as data; no build logic is run here.

pub const ORIGINAL_PATH: &str = "intern/dualcon/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written";

/// Library target name passed to `blender_add_lib` upstream.
pub const TARGET: &str = "bf_intern_dualcon";

/// Include directories (`INC`), relative to `intern/dualcon`.
pub const INC: &[&str] = &[".", "intern", "../guardedalloc"];

/// System include directories (`INC_SYS`): none upstream.
pub const INC_SYS: &[&str] = &[];

/// Sources and headers (`SRC`), in upstream order.
pub const SRC: &[&str] = &[
    "intern/manifold_table.cpp",
    "intern/marching_cubes_table.cpp",
    "intern/octree.cpp",
    "intern/Projections.cpp",
    "intern/cubes.h",
    "intern/GeoCommon.h",
    "intern/manifold_table.h",
    "intern/marching_cubes_table.h",
    "intern/MemoryAllocator.h",
    "intern/ModelReader.h",
    "intern/octree.h",
    "intern/Projections.h",
    "intern/Queue.h",
    "intern/dualcon_c_api.cpp",
    "dualcon.h",
];

/// Linked libraries (`LIB`): Eigen, private linkage.
pub const LIB: &[&str] = &["PRIVATE bf::dependencies::eigen"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_match_upstream() {
        assert_eq!(TARGET, "bf_intern_dualcon");
        assert_eq!(INC.len(), 3);
        assert!(INC_SYS.is_empty());
        assert_eq!(SRC.len(), 15);
        assert_eq!(SRC[0], "intern/manifold_table.cpp");
        assert_eq!(SRC[14], "dualcon.h");
        assert_eq!(LIB, ["PRIVATE bf::dependencies::eigen"]);
    }
}
