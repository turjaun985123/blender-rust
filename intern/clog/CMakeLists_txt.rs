//! Rust counterpart of upstream Blender file `intern/clog/CMakeLists.txt`.
//!
//! Build description for the C Logging Library target: its sources,
//! include directories, link dependencies, compile definitions, and
//! the namespaced alias other targets link against. Expressed as data
//! plus small query helpers, since there is no CMake here.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/clog/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 27;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Visibility of an include directory or link dependency, as in the
/// original `PUBLIC` / `PRIVATE` keywords.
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
pub const TARGET_NAME: &str = "bf_intern_clog";

/// Namespaced alias (`bf::intern::clog`) other targets link against.
pub const TARGET_ALIAS: &str = "bf::intern::clog";

/// Sources (`SRC`): the implementation and its public header.
pub const SOURCES: &[&str] = &["clog.cc", "CLG_log.h"];

/// Include directories (`INC`): the module's own directory, exported
/// publicly so consumers can include `CLG_log.h`.
pub const INCLUDE_DIRS: &[IncludeDir] = &[IncludeDir {
    path: ".",
    visibility: Visibility::Public,
    system: false,
}];

/// System include directories (`INC_SYS`): none.
pub const SYSTEM_INCLUDE_DIRS: &[IncludeDir] = &[];

/// Link libraries (`LIB`): guardedalloc, privately — the logger's
/// only other dependency, used for its internal allocations.
pub const LINK_LIBS: &[LinkLib] = &[LinkLib {
    name: "bf::intern::guardedalloc",
    visibility: Visibility::Private,
}];

/// Compile definitions added unconditionally for this target.
///
/// `WITH_CLOG_PTHREADS` enables the mutex/atomic code paths in
/// `clog.cc`. The original comment notes it is disabled for the small
/// single-threaded `makesdna` and `makesrna` programs, which override
/// this by not defining it, to avoid linking pthreads.
pub const COMPILE_DEFINITIONS: &[&str] = &["WITH_CLOG_PTHREADS"];

/// Programs that build `clog.cc` without `WITH_CLOG_PTHREADS`.
pub const PTHREADS_DISABLED_FOR: &[&str] = &["makesdna", "makesrna"];

/// The complete build description of the target, assembled from the
/// constants above.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildDescription {
    pub target: &'static str,
    pub alias: &'static str,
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

    /// Whether building for `program` keeps the pthread code paths:
    /// true for the library itself, false for the small single-threaded
    /// programs named in the original comment.
    pub fn pthreads_enabled_for(&self, program: &str) -> bool {
        self.defines("WITH_CLOG_PTHREADS") && !PTHREADS_DISABLED_FOR.contains(&program)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_and_alias() {
        assert_eq!(BUILD.target, "bf_intern_clog");
        assert_eq!(BUILD.alias, "bf::intern::clog");
    }

    #[test]
    fn sources_and_includes() {
        assert!(BUILD.has_source("clog.cc"));
        assert!(BUILD.has_source("CLG_log.h"));
        assert!(!BUILD.has_source("clog.h"));
        assert_eq!(BUILD.public_include_dirs().collect::<Vec<_>>(), vec!["."]);
        assert!(BUILD.system_include_dirs.is_empty());
    }

    #[test]
    fn private_guardedalloc_dependency() {
        assert!(BUILD.links("bf::intern::guardedalloc"));
        assert_eq!(BUILD.link_libs.len(), 1);
        assert_eq!(BUILD.link_libs[0].visibility, Visibility::Private);
    }

    #[test]
    fn pthread_definition_and_exceptions() {
        assert!(BUILD.defines("WITH_CLOG_PTHREADS"));
        assert!(BUILD.pthreads_enabled_for("blender"));
        assert!(!BUILD.pthreads_enabled_for("makesdna"));
        assert!(!BUILD.pthreads_enabled_for("makesrna"));
    }
}
