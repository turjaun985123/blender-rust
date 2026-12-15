//! Rust counterpart of upstream Blender file `intern/draco_bridge/CMakeLists.txt`.
//!
//! Build description for the draco_bridge shared library: a small C ABI
//! bridge over the draco library, loaded from Python (glTF-Blender-IO)
//! through ctypes rather than linked into Blender. The original
//! unrolls `blender_add_lib` by hand to force the library type to
//! `SHARED`, links draco privately, and on Apple keeps the bundled
//! draco library out of the Xcode archive. Installation and RPATH
//! are handled by `source/creator/CMakeLists.txt`; the file is kept
//! in sync with the other bridge modules. Expressed as data plus
//! small query helpers, since there is no CMake here.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/draco_bridge/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 34;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Visibility of a link dependency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Visibility {
    Public,
    Private,
}

/// One linked library entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkLib {
    pub name: &'static str,
    pub visibility: Visibility,
}

/// Library type the unrolled `add_library` call forces. `SHARED` is
/// the whole reason the original does not use `blender_add_lib`:
/// Python opens this library directly with ctypes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LibraryType {
    Shared,
}

/// Target name passed to `add_library`.
pub const TARGET_NAME: &str = "bf_intern_draco_bridge";

/// Sources (`SRC`): common helpers, decoder, encoder, and their
/// headers, in the original's order.
pub const SOURCES: &[&str] = &[
    "intern/common.cpp",
    "intern/decoder.cpp",
    "intern/encoder.cpp",
    "intern/common.h",
    "intern/decoder.h",
    "intern/encoder.h",
];

/// Link libraries (`LIB`): the optional draco dependency,
/// privately. Optional because Blender builds without draco
/// support simply do not build this bridge.
pub const LINK_LIBS: &[LinkLib] = &[LinkLib {
    name: "bf::dependencies::optional::draco",
    visibility: Visibility::Private,
}];

/// Who installs the built library and sets its RPATH, per the
/// original comment.
pub const INSTALLED_BY: &str = "source/creator/CMakeLists.txt";

/// Sibling bridge whose CMake file this one is kept in sync with.
pub const KEPT_IN_SYNC_WITH: &str = "intern/meshoptimizer_bridge/CMakeLists.txt";

/// Target properties set only on Apple platforms: keep the draco
/// library already present in the application bundle from being
/// copied into the Xcode archive, which would pollute it and break
/// archive recognition. This corrects implicit CMake behavior for
/// `SHARED` targets on Xcode.
pub const APPLE_TARGET_PROPERTIES: &[(&str, &str)] = &[
    ("XCODE_ATTRIBUTE_SKIP_INSTALL", "YES"),
    ("XCODE_ATTRIBUTE_INSTALL_PATH", ""),
];

/// The complete build description of the target, assembled from the
/// constants above.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildDescription {
    pub target: &'static str,
    pub library_type: LibraryType,
    pub sources: &'static [&'static str],
    pub link_libs: &'static [LinkLib],
}

/// The build description declared by the original file.
pub const BUILD: BuildDescription = BuildDescription {
    target: TARGET_NAME,
    library_type: LibraryType::Shared,
    sources: SOURCES,
    link_libs: LINK_LIBS,
};

impl BuildDescription {
    /// Whether `source` is one of the target's sources.
    pub fn has_source(&self, source: &str) -> bool {
        self.sources.contains(&source)
    }

    /// Whether the target links `lib` (at any visibility).
    pub fn links(&self, lib: &str) -> bool {
        self.link_libs.iter().any(|entry| entry.name == lib)
    }

    /// Target properties in effect on a platform: the Xcode
    /// properties on Apple, none elsewhere.
    pub fn target_properties(&self, apple: bool) -> &'static [(&'static str, &'static str)] {
        if apple {
            APPLE_TARGET_PROPERTIES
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
        assert_eq!(BUILD.target, "bf_intern_draco_bridge");
        assert_eq!(BUILD.library_type, LibraryType::Shared);
        assert_eq!(BUILD.sources.len(), 6);
        assert!(BUILD.has_source("intern/decoder.cpp"));
        assert!(BUILD.has_source("intern/encoder.h"));
        assert!(!BUILD.has_source("intern/common.c"));
    }

    #[test]
    fn private_optional_dependency() {
        assert!(BUILD.links("bf::dependencies::optional::draco"));
        assert_eq!(BUILD.link_libs.len(), 1);
        assert_eq!(BUILD.link_libs[0].visibility, Visibility::Private);
        assert_eq!(INSTALLED_BY, "source/creator/CMakeLists.txt");
        assert_eq!(
            KEPT_IN_SYNC_WITH,
            "intern/meshoptimizer_bridge/CMakeLists.txt"
        );
    }

    #[test]
    fn apple_xcode_properties() {
        let props = BUILD.target_properties(true);
        assert_eq!(props.len(), 2);
        assert_eq!(props[0], ("XCODE_ATTRIBUTE_SKIP_INSTALL", "YES"));
        assert_eq!(props[1], ("XCODE_ATTRIBUTE_INSTALL_PATH", ""));
        assert!(BUILD.target_properties(false).is_empty());
    }
}
