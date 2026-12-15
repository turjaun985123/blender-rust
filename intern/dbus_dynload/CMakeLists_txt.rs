//! Rust counterpart of upstream Blender file `intern/dbus_dynload/CMakeLists.txt`.
//!
//! Build description for the D-Bus dynamic-loading target: the loader
//! and its utilities, the public headers under `extern/`, the
//! internal utility header, and the system D-Bus include directories
//! (headers only — libdbus itself is loaded at runtime, never
//! linked). Expressed as data plus small query helpers, since there
//! is no CMake here.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/dbus_dynload/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 28;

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
pub const TARGET_NAME: &str = "bf_intern_dbus_dynload";

/// Sources (`SRC`): the loader, its utilities, and the three
/// headers, in the original's order.
pub const SOURCES: &[&str] = &[
    "intern/dbus_dynload.c",
    "intern/dbus_dynload_utils.c",
    "extern/dbus_dynload.h",
    "extern/dbus_dynload_API.h",
    "intern/dbus_dynload_utils.h",
];

/// Include directories (`INC`): `extern` for consumers of the
/// public headers, `intern` for internal includes, as the original
/// comment puts it.
pub const INCLUDE_DIRS: &[IncludeDir] = &[
    IncludeDir {
        path: "extern",
        visibility: Visibility::Public,
        system: false,
    },
    IncludeDir {
        path: "intern",
        visibility: Visibility::Public,
        system: false,
    },
];

/// System include directories (`INC_SYS`): the `${dbus_INCLUDE_DIRS}`
/// CMake variable, kept symbolic since its value comes from the
/// build configuration. Only the D-Bus headers are used, to declare
/// and validate the dynamically loaded function signatures.
pub const SYSTEM_INCLUDE_DIRS: &[IncludeDir] = &[IncludeDir {
    path: "${dbus_INCLUDE_DIRS}",
    visibility: Visibility::Public,
    system: true,
}];

/// Link libraries (`LIB`): none. That is the point of the module —
/// libdbus is opened with `dlopen` at runtime so Blender does not
/// hard-depend on it.
pub const LINK_LIBS: &[LinkLib] = &[];

/// The complete build description of the target, assembled from the
/// constants above.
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

    /// Whether the target links `lib` (at any visibility). Always
    /// false here, including for libdbus itself.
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
    fn target_and_sources() {
        assert_eq!(BUILD.target, "bf_intern_dbus_dynload");
        assert_eq!(BUILD.sources.len(), 5);
        assert!(BUILD.has_source("intern/dbus_dynload.c"));
        assert!(BUILD.has_source("extern/dbus_dynload_API.h"));
        assert!(!BUILD.has_source("dbus_dynload.c"));
    }

    #[test]
    fn include_dirs() {
        assert_eq!(
            BUILD.public_include_dirs().collect::<Vec<_>>(),
            vec!["extern", "intern"]
        );
        assert_eq!(BUILD.system_include_dirs.len(), 1);
        assert_eq!(BUILD.system_include_dirs[0].path, "${dbus_INCLUDE_DIRS}");
        assert!(BUILD.system_include_dirs[0].system);
    }

    #[test]
    fn libdbus_is_not_linked() {
        assert!(BUILD.link_libs.is_empty());
        assert!(!BUILD.links("dbus-1"));
    }
}
