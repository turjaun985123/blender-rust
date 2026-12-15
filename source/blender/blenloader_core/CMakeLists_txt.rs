//! Rust port of upstream Blender file
//! `source/blender/blenloader_core/CMakeLists.txt` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run.
//!
//! The upstream file declares the `bf_blenloader_core` static library
//! (alias `bf::blenloader_core`): its sources, public include directory,
//! and private link dependencies. That build description is captured
//! here as data so the module layout stays auditable from Rust.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenloader_core/CMakeLists.txt";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 28;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// CMake target name passed to `blender_add_lib`.
pub const LIBRARY_NAME: &str = "bf_blenloader_core";
/// Namespaced alias target (`add_library(... ALIAS ...)`).
pub const LIBRARY_ALIAS: &str = "bf::blenloader_core";

/// `INC`: public include directories (`.` — the module root, so other
/// modules include `BLO_core_*.hh` directly).
pub const INCLUDE_DIRS_PUBLIC: &[&str] = &["."];
/// `INC_SYS`: system include directories (none).
pub const INCLUDE_DIRS_SYSTEM: &[&str] = &[];

/// `SRC`: translation units and headers of the library, in upstream
/// order.
pub const SOURCES: &[&str] = &[
    "intern/blo_core_bhead.cc",
    "intern/blo_core_blend_header.cc",
    "intern/blo_core_file_reader.cc",
    "BLO_core_bhead.hh",
    "BLO_core_blend_header.hh",
    "BLO_core_file_reader.hh",
];

/// Visibility of a link dependency, as written in the `LIB` list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkVisibility {
    Public,
    Private,
}

/// One entry of the `LIB` list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkDependency {
    pub visibility: LinkVisibility,
    pub target: &'static str,
}

/// `LIB`: private dependencies — `blenlib` (file reader, endian defines,
/// magic checks) and `guardedalloc` (the allocator behind `FileReader`).
/// Both are private: consumers of `bf::blenloader_core` do not inherit
/// them, which is why the public headers only forward-declare
/// `FileReader`.
pub const LINK_LIBRARIES: &[LinkDependency] = &[
    LinkDependency { visibility: LinkVisibility::Private, target: "bf::blenlib" },
    LinkDependency {
        visibility: LinkVisibility::Private,
        target: "bf::intern::guardedalloc",
    },
];

/// True if `path` (relative to the module root) is one of the library's
/// declared sources.
pub fn is_source(path: &str) -> bool {
    SOURCES.contains(&path)
}

/// The `.cc` translation units among [`SOURCES`], in order.
pub fn translation_units() -> impl Iterator<Item = &'static str> {
    SOURCES.iter().copied().filter(|path| path.ends_with(".cc"))
}

/// The public headers among [`SOURCES`], in order.
pub fn public_headers() -> impl Iterator<Item = &'static str> {
    SOURCES.iter().copied().filter(|path| path.ends_with(".hh"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_shape() {
        assert_eq!(LIBRARY_NAME, "bf_blenloader_core");
        assert_eq!(LIBRARY_ALIAS, "bf::blenloader_core");
        assert_eq!(INCLUDE_DIRS_PUBLIC, ["."]);
        assert!(INCLUDE_DIRS_SYSTEM.is_empty());
        assert_eq!(SOURCES.len(), 6);
        assert_eq!(translation_units().count(), 3);
        assert_eq!(public_headers().count(), 3);
    }

    #[test]
    fn dependencies_are_private() {
        assert_eq!(LINK_LIBRARIES.len(), 2);
        assert!(LINK_LIBRARIES
            .iter()
            .all(|dep| dep.visibility == LinkVisibility::Private));
        assert!(LINK_LIBRARIES.iter().any(|dep| dep.target == "bf::blenlib"));
    }

    #[test]
    fn source_membership() {
        assert!(is_source("intern/blo_core_bhead.cc"));
        assert!(is_source("BLO_core_bhead.hh"));
        assert!(!is_source("CMakeLists.txt"));
    }
}
