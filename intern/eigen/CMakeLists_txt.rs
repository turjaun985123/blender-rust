//! Rust counterpart of upstream Blender file `intern/eigen/CMakeLists.txt`.
//!
//! Build description for the Eigen wrapper target: sources, include
//! directories and the private Eigen dependency, expressed as data plus
//! query helpers (there is no CMake here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/eigen/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 30;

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

/// One linked library entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkLib {
    pub name: &'static str,
    pub visibility: Visibility,
}

/// Target name passed to `blender_add_lib`.
pub const TARGET_NAME: &str = "bf_intern_eigen";

/// Sources (`SRC`): the public C API header plus the four wrapper
/// translation units and their internal headers.
pub const SOURCES: &[&str] = &[
    "eigen_capi.h",
    "intern/eigenvalues.cc",
    "intern/linear_solver.cc",
    "intern/matrix.cc",
    "intern/svd.cc",
    "intern/eigenvalues.h",
    "intern/linear_solver.h",
    "intern/matrix.h",
    "intern/svd.h",
];

/// Include directories (`INC`): the module's own directory, so
/// consumers include `eigen_capi.h`.
pub const INCLUDE_DIRS: &[IncludeDir] = &[IncludeDir {
    path: ".",
    visibility: Visibility::Public,
    system: false,
}];

/// System include directories (`INC_SYS`): none; Eigen's include path
/// arrives through its dependency target.
pub const SYSTEM_INCLUDE_DIRS: &[IncludeDir] = &[];

/// Link libraries (`LIB`): Eigen, privately — consumers see only the
/// C API, never Eigen types.
pub const LINK_LIBS: &[LinkLib] = &[LinkLib {
    name: "bf::dependencies::eigen",
    visibility: Visibility::Private,
}];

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

    /// Include directories visible to consumers of this target.
    pub fn public_include_dirs(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.include_dirs
            .iter()
            .filter(|dir| dir.visibility == Visibility::Public)
            .map(|dir| dir.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_sources_and_dependency() {
        assert_eq!(BUILD.target, "bf_intern_eigen");
        assert_eq!(BUILD.sources.len(), 9);
        assert!(BUILD.has_source("eigen_capi.h"));
        assert!(BUILD.has_source("intern/linear_solver.cc"));
        assert!(!BUILD.has_source("intern/eigen.cc"));
        assert!(BUILD.links("bf::dependencies::eigen"));
        assert_eq!(BUILD.link_libs[0].visibility, Visibility::Private);
        assert_eq!(BUILD.public_include_dirs().collect::<Vec<_>>(), vec!["."]);
        assert!(BUILD.system_include_dirs.is_empty());
    }
}
