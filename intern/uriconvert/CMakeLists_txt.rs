//! Rust counterpart of upstream Blender file
//! `intern/uriconvert/CMakeLists.txt`.
//!
//! Build description for the URI conversion target: its sources and
//! include directory. It links nothing. Expressed as data plus small
//! query helpers, since there is no CMake here.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/uriconvert/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 22;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Visibility of an include directory or link dependency, as in the
/// original `PUBLIC` / `PRIVATE` keywords. Entries listed without a
/// keyword (as this file lists its include directory) are private to
/// the target in the `blender_add_lib` convention.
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
    /// System include directories (`INC_SYS`) are searched with
    /// `-isystem` semantics and their warnings suppressed.
    pub system: bool,
}

/// One linked library entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkLib {
    pub name: &'static str,
    pub visibility: Visibility,
}

/// Target name passed to `blender_add_lib`.
pub const TARGET_NAME: &str = "bf_intern_uriconvert";

/// Namespaced alias: this file declares none (no `add_library(... ALIAS
/// ...)` line), so consumers link the plain target name.
pub const TARGET_ALIAS: Option<&str> = None;

/// Sources (`SRC`): the implementation and its public header.
pub const SOURCES: &[&str] = &["uri_convert.cc", "uri_convert.hh"];

/// Include directories (`INC`): the module's own directory, listed
/// without a visibility keyword.
pub const INCLUDE_DIRS: &[IncludeDir] = &[IncludeDir {
    path: ".",
    visibility: Visibility::Private,
    system: false,
}];

/// System include directories (`INC_SYS`): none.
pub const SYSTEM_INCLUDE_DIRS: &[IncludeDir] = &[];

/// Link libraries (`LIB`): none; the encoder uses only the C library.
pub const LINK_LIBS: &[LinkLib] = &[];

/// Compile definitions added by this file: none.
pub const COMPILE_DEFINITIONS: &[&str] = &[];

/// The complete build description of the target, assembled from the
/// constants above.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildDescription {
    pub target: &'static str,
    pub alias: Option<&'static str>,
    pub sources: &'static [&'static str],
    pub include_dirs: &'static [IncludeDir],
    pub system_include_dirs: &'static [IncludeDir],
    pub link_libs: &'static [LinkLib],
    pub compile_definitions: &'static [&'static str],
}

/// The build description declared by the original file.
pub const BUILD: BuildDescription = BuildDescription {
    target: TARGET_NAME,
    alias: TARGET_ALIAS,
    sources: SOURCES,
    include_dirs: INCLUDE_DIRS,
    system_include_dirs: SYSTEM_INCLUDE_DIRS,
    link_libs: LINK_LIBS,
    compile_definitions: COMPILE_DEFINITIONS,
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

    /// Whether `definition` is defined when building this target.
    pub fn defines(&self, definition: &str) -> bool {
        self.compile_definitions.contains(&definition)
    }

    /// Include directories visible to consumers of this target.
    pub fn public_include_dirs(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.include_dirs
            .iter()
            .filter(|dir| dir.visibility == Visibility::Public)
            .map(|dir| dir.path)
    }

    /// Name consumers use to link this target: the alias when one is
    /// declared, otherwise the plain target name.
    pub fn link_name(&self) -> &'static str {
        self.alias.unwrap_or(self.target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_without_alias() {
        assert_eq!(BUILD.target, "bf_intern_uriconvert");
        assert_eq!(BUILD.alias, None);
        assert_eq!(BUILD.link_name(), "bf_intern_uriconvert");
    }

    #[test]
    fn sources_and_includes() {
        assert!(BUILD.has_source("uri_convert.cc"));
        assert!(BUILD.has_source("uri_convert.hh"));
        assert_eq!(BUILD.sources.len(), 2);
        // Listed without a keyword: not exported to consumers.
        assert_eq!(BUILD.public_include_dirs().count(), 0);
        assert!(BUILD.system_include_dirs.is_empty());
    }

    #[test]
    fn no_dependencies() {
        assert!(BUILD.link_libs.is_empty());
        assert!(!BUILD.links("bf::intern::guardedalloc"));
        assert!(BUILD.compile_definitions.is_empty());
    }
}
