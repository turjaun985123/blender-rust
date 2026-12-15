//! Rust counterpart of upstream Blender file
//! `intern/meshoptimizer_bridge/CMakeLists.txt`.
//!
//! Build description for the meshoptimizer bridge: unlike most intern
//! targets it is a SHARED library (so the optional meshoptimizer
//! dependency stays dynamically loadable), built with an unrolled,
//! stripped-down equivalent of `blender_add_lib`. On Apple it also
//! sets Xcode properties so the bundled meshopt library is not copied
//! into the distribution archive. Expressed as data plus query
//! helpers. Installed by `source/creator/CMakeLists.txt`, which also
//! sets the RPATH; keep in sync with `intern/draco_bridge`.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/meshoptimizer_bridge/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 36;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Library type of the target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LibraryType {
    Static,
    Shared,
}

/// Target name passed to `add_library`.
pub const TARGET_NAME: &str = "bf_intern_meshopt_bridge";

/// The bridge is deliberately SHARED, not the usual static intern lib.
pub const LIBRARY_TYPE: LibraryType = LibraryType::Shared;

/// Sources (`SRC`).
pub const SOURCES: &[&str] = &[
    "intern/common.cpp",
    "intern/encoder.cpp",
    "intern/decoder.cpp",
    "intern/common.h",
    "intern/encoder.h",
    "intern/decoder.h",
];

/// Link libraries (`LIB`): the optional meshoptimizer dependency,
/// privately.
pub const LINK_LIBS: &[&str] = &["bf::dependencies::optional::meshoptimizer"];

/// Xcode target properties set on Apple platforms, as
/// `(property, value)` pairs. They stop Xcode from copying the
/// already-bundled meshopt library into the app archive.
pub const APPLE_XCODE_PROPERTIES: &[(&str, &str)] = &[
    ("XCODE_ATTRIBUTE_SKIP_INSTALL", "YES"),
    ("XCODE_ATTRIBUTE_INSTALL_PATH", ""),
];

/// Whether the Apple Xcode properties apply on `platform`
/// (CMake's `if(APPLE)`).
pub fn apple_properties_apply(platform: &str) -> bool {
    platform == "APPLE"
}

/// The complete build description of the target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildDescription {
    pub target: &'static str,
    pub library_type: LibraryType,
    pub sources: &'static [&'static str],
    pub link_libs: &'static [&'static str],
}

/// The build description declared by the original file.
pub const BUILD: BuildDescription = BuildDescription {
    target: TARGET_NAME,
    library_type: LIBRARY_TYPE,
    sources: SOURCES,
    link_libs: LINK_LIBS,
};

impl BuildDescription {
    /// Whether `source` is one of the target's sources.
    pub fn has_source(&self, source: &str) -> bool {
        self.sources.contains(&source)
    }

    /// Whether the target links `lib`.
    pub fn links(&self, lib: &str) -> bool {
        self.link_libs.contains(&lib)
    }

    /// Xcode properties for a platform: the Apple set on APPLE, none
    /// elsewhere.
    pub fn xcode_properties(&self, platform: &str) -> &'static [(&'static str, &'static str)] {
        if apple_properties_apply(platform) {
            APPLE_XCODE_PROPERTIES
        } else {
            &[]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_bridge_target() {
        assert_eq!(BUILD.target, "bf_intern_meshopt_bridge");
        assert_eq!(BUILD.library_type, LibraryType::Shared);
        assert_eq!(BUILD.sources.len(), 6);
        assert!(BUILD.has_source("intern/encoder.cpp"));
        assert!(BUILD.links("bf::dependencies::optional::meshoptimizer"));
    }

    #[test]
    fn apple_xcode_properties() {
        assert_eq!(BUILD.xcode_properties("APPLE").len(), 2);
        assert_eq!(
            BUILD.xcode_properties("APPLE")[0],
            ("XCODE_ATTRIBUTE_SKIP_INSTALL", "YES")
        );
        assert!(BUILD.xcode_properties("WIN32").is_empty());
        assert!(BUILD.xcode_properties("UNIX").is_empty());
    }
}
