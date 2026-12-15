//! Rust port of upstream Blender file `source/blender/simulation/CMakeLists.txt`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! The upstream file only declares the `bf_simulation` library: include
//! directories, source list and link libraries. Those declarations are
//! reproduced here as data so the Rust module tree can be checked against
//! the upstream layout. Original behaviour reimplemented; no copied code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/simulation/CMakeLists.txt";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 40;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Library target created by `blender_add_lib` upstream.
pub const LIBRARY_TARGET: &str = "bf_simulation";

/// Include directories (`INC`), relative to `source/blender/simulation`.
pub const INCLUDE_DIRS: &[&str] = &[".", "intern", "../makesrna"];

/// System include directories (`INC_SYS`); empty upstream.
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];

/// Translation units and headers (`SRC`), in upstream order.
pub const SOURCES: &[&str] = &[
    "intern/SIM_mass_spring.cc",
    "intern/hair_volume.cc",
    "intern/implicit_blender.cc",
    "intern/implicit_eigen.cc",
    "intern/ConstrainedConjugateGradient.h",
    "intern/eigen_utils.h",
    "intern/implicit.h",
    "SIM_mass_spring.h",
];

/// Link libraries (`LIB`), all private upstream.
pub const LINK_LIBRARIES: &[&str] = &[
    "bf::blenkernel",
    "bf::blenlib",
    "bf::depsgraph",
    "bf::dna",
    "bf::functions",
    "bf::imbuf",
    "bf::intern::guardedalloc",
    "bf::nodes",
    "bf::dependencies::eigen",
];

/// Whether `path` (relative to the simulation directory) is one of the
/// declared sources of the library.
pub fn is_library_source(path: &str) -> bool {
    SOURCES.contains(&path)
}

/// The `.cc` translation units among [`SOURCES`], in declaration order.
pub fn translation_units() -> impl Iterator<Item = &'static str> {
    SOURCES.iter().copied().filter(|s| s.ends_with(".cc"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_list_shape() {
        assert_eq!(SOURCES.len(), 8);
        assert_eq!(translation_units().count(), 4);
        assert!(is_library_source("intern/implicit_blender.cc"));
        assert!(!is_library_source("intern/implicit.cc"));
        assert_eq!(LINK_LIBRARIES.len(), 9);
        assert!(SYSTEM_INCLUDE_DIRS.is_empty());
    }
}
