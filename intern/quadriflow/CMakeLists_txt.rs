//! Rust counterpart of upstream Blender file
//! `intern/quadriflow/CMakeLists.txt`.
//!
//! Build description for the QuadriFlow remeshing wrapper: sources,
//! include directories (including the extern QuadriFlow sources as a
//! system include) and link dependencies, expressed as data plus
//! query helpers.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/quadriflow/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 24;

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

/// One linked library entry. A `None` visibility is a plain CMake
/// library name without a keyword (the `extern_quadriflow` entry).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkLib {
    pub name: &'static str,
    pub visibility: Option<Visibility>,
}

/// Target name passed to `blender_add_lib`.
pub const TARGET_NAME: &str = "bf_intern_quadriflow";

/// Sources (`SRC`): the C API implementation and header.
pub const SOURCES: &[&str] = &["quadriflow_capi.cpp", "quadriflow_capi.hpp"];

/// Include directories (`INC`): the module's own directory.
pub const INCLUDE_DIRS: &[IncludeDir] = &[IncludeDir {
    path: ".",
    visibility: Visibility::Public,
    system: false,
}];

/// System include directories (`INC_SYS`): the extern QuadriFlow
/// sources (`optimizer.hpp`, `parametrizer.hpp`).
pub const SYSTEM_INCLUDE_DIRS: &[IncludeDir] = &[IncludeDir {
    path: "../../extern/quadriflow/src",
    visibility: Visibility::Private,
    system: true,
}];

/// Link libraries (`LIB`): guardedalloc for output allocation, Eigen
/// (QuadriFlow's math backend), and the extern QuadriFlow library.
pub const LINK_LIBS: &[LinkLib] = &[
    LinkLib {
        name: "bf::intern::guardedalloc",
        visibility: Some(Visibility::Private),
    },
    LinkLib {
        name: "bf::dependencies::eigen",
        visibility: Some(Visibility::Private),
    },
    LinkLib {
        name: "extern_quadriflow",
        visibility: None,
    },
];

/// The complete build description of the target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildDescription {
    pub target: &'static str,
    pub sources: &'static [&'static str],
    pub include_dirs: &'static [IncludeDir],
    pub system_include_dirs: &'static [IncludeDir],
    pub link_libs: &'static [LinkLib],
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

    /// Whether the target links `lib` (at any visibility).
    pub fn links(&self, lib: &str) -> bool {
        self.link_libs.iter().any(|entry| entry.name == lib)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_sources_and_libs() {
        assert_eq!(BUILD.target, "bf_intern_quadriflow");
        assert!(BUILD.has_source("quadriflow_capi.cpp"));
        assert!(BUILD.has_source("quadriflow_capi.hpp"));
        assert_eq!(BUILD.link_libs.len(), 3);
        assert!(BUILD.links("extern_quadriflow"));
        assert!(BUILD.links("bf::dependencies::eigen"));
        assert_eq!(BUILD.system_include_dirs[0].path, "../../extern/quadriflow/src");
        assert!(BUILD.system_include_dirs[0].system);
    }
}
