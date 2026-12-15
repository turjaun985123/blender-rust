//! Build description for the mikktspace module.
//!
//! Own-word Rust mirror of `intern/mikktspace/CMakeLists.txt`
//! (SPDX: GPL-2.0-or-later, 2006 Blender Authors). The original only
//! declares a header-only INTERFACE library; there is no compiled
//! source and no build logic beyond the declarations captured below.

pub const ORIGINAL_PATH: &str = "intern/mikktspace/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written";

/// CMake target name of the header-only library.
pub const LIBRARY_NAME: &str = "bf_intern_mikktspace";

/// The library is `INTERFACE`: consumers compile the headers
/// themselves; nothing is built from this directory alone.
pub const LIBRARY_KIND: &str = "INTERFACE";

/// Include directory exported to consumers (the module directory).
pub const INTERFACE_INCLUDE_DIR: &str = ".";

/// Optional dependency linked through the interface: TBB, used by
/// `mikktspace.hh` for parallel tangent generation when available
/// (`WITH_TBB`). Absence degrades to the sequential path.
pub const INTERFACE_LINK_LIBRARIES: &[&str] = &["bf::dependencies::optional::tbb"];

/// Header sources listed in the original `SRC` variable, in order.
/// (The sibling `README.md` is documentation, not a source.)
pub const SOURCES: &[&str] = &[
    "mikk_atomic_hash_set.hh",
    "mikk_float3.hh",
    "mikk_util.hh",
    "mikktspace.hh",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sources_are_the_four_headers() {
        assert_eq!(SOURCES.len(), 4);
        assert!(SOURCES.iter().all(|s| s.ends_with(".hh")));
        assert_eq!(LIBRARY_KIND, "INTERFACE");
    }
}
