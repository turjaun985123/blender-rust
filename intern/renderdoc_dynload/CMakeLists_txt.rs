//! Rust counterpart of upstream Blender file
//! `intern/renderdoc_dynload/CMakeLists.txt`.
//!
//! Build description for the RenderDoc dynamic-loading wrapper:
//! sources (including the extern RenderDoc header, listed so CMake
//! knows it), include directories and no link dependencies — the
//! RenderDoc library is found at runtime, never linked. Expressed
//! as data plus query helpers.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/renderdoc_dynload/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 25;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Visibility of an include directory or link dependency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Visibility {
    Public,
    Private,
}

/// One include directory entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IncludeDir {
    pub path: &'static str,
    pub visibility: Visibility,
    pub system: bool,
}

/// Target name passed to `blender_add_lib`.
pub const TARGET_NAME: &str = "bf_intern_renderdoc_dynload";

/// Sources (`SRC`): the implementation, the public header, and the
/// extern RenderDoc API header (listed only so CMake tracks it).
pub const SOURCES: &[&str] = &[
    "intern/renderdoc_api.cc",
    "include/renderdoc_api.hh",
    "../../extern/renderdoc/include/renderdoc_app.h",
];

/// Include directories (`INC`): the public include dir and the
/// extern RenderDoc headers.
pub const INCLUDE_DIRS: &[IncludeDir] = &[
    IncludeDir {
        path: "include",
        visibility: Visibility::Public,
        system: false,
    },
    IncludeDir {
        path: "../../extern/renderdoc/include",
        visibility: Visibility::Public,
        system: false,
    },
];

/// System include directories (`INC_SYS`): none.
pub const SYSTEM_INCLUDE_DIRS: &[IncludeDir] = &[];

/// Link libraries (`LIB`): none — RenderDoc is loaded dynamically
/// at runtime if present.
pub const LINK_LIBS: &[&str] = &[];

/// The complete build description of the target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildDescription {
    pub target: &'static str,
    pub sources: &'static [&'static str],
    pub include_dirs: &'static [IncludeDir],
    pub system_include_dirs: &'static [IncludeDir],
    pub link_libs: &'static [&'static str],
}

/// The build description declared by the original file.
pub const BUILD: BuildDescription = BuildDescription {
    target: TARGET_NAME,
    sources: SOURCES,
    include_dirs: INCLUDE_DIRS,
    system_include_dirs: SYSTEM_INCLUDE_DIRS,
    link_libs: LINK_LIBS,
};

impl BuildDescription {
    /// Whether `source` is one of the target's sources.
    pub fn has_source(&self, source: &str) -> bool {
        self.sources.contains(&source)
    }

    /// Whether the target links anything at build time (it does not).
    pub fn links_anything(&self) -> bool {
        !self.link_libs.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dynload_target() {
        assert_eq!(BUILD.target, "bf_intern_renderdoc_dynload");
        assert_eq!(BUILD.sources.len(), 3);
        assert!(BUILD.has_source("../../extern/renderdoc/include/renderdoc_app.h"));
        assert_eq!(BUILD.include_dirs.len(), 2);
        assert!(BUILD.system_include_dirs.is_empty());
        assert!(!BUILD.links_anything());
    }
}
