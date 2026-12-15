//! Rust counterpart of upstream Blender file `intern/profile/CMakeLists.txt`.
//!
//! Build description for the profiling wrapper target: a header-only
//! interface library whose single header wraps the Tracy client API.
//! Expressed as data plus small query helpers, since there is no CMake
//! here.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/profile/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 24;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Visibility of an include directory or link dependency, as in the
/// original `INTERFACE` / `PUBLIC` / `PRIVATE` keywords. This target
/// uses `INTERFACE` throughout: it compiles nothing itself and passes
/// everything on to consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Visibility {
    Interface,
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
pub const TARGET_NAME: &str = "bf_intern_profile";

/// Namespaced alias (`bf::intern::profile`) other targets link against.
pub const TARGET_ALIAS: &str = "bf::intern::profile";

/// Sources (`SRC`): only the public header. There is no `.cc` file;
/// the `PRF_*` macros expand inline in each consumer, or to nothing
/// when Tracy is disabled.
pub const SOURCES: &[&str] = &["PRF_profile.hh"];

/// Include directories (`INC`): the module's own directory, exposed as
/// `INTERFACE` so consumers can include `PRF_profile.hh` while the
/// target itself builds nothing.
pub const INCLUDE_DIRS: &[IncludeDir] = &[IncludeDir {
    path: ".",
    visibility: Visibility::Interface,
    system: false,
}];

/// System include directories (`INC_SYS`): none.
pub const SYSTEM_INCLUDE_DIRS: &[IncludeDir] = &[];

/// Link libraries (`LIB`): the optional Tracy client dependency,
/// propagated as `INTERFACE` so consumers that enable Tracy link the
/// client, and consumers that do not link nothing extra.
pub const LINK_LIBS: &[LinkLib] = &[LinkLib {
    name: "bf::dependencies::optional::tracy_client",
    visibility: Visibility::Interface,
}];

/// Compile definitions added by this file: none. Whether Tracy is
/// active is decided by the consumer-side `WITH_TRACY` definition,
/// which this file does not set.
pub const COMPILE_DEFINITIONS: &[&str] = &[];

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

    /// Whether this is a header-only interface target: every source is
    /// a header and every include/link entry is `INTERFACE`, so the
    /// target produces no object files of its own.
    pub fn is_header_only_interface(&self) -> bool {
        self.sources
            .iter()
            .all(|source| source.ends_with(".hh") || source.ends_with(".h"))
            && self
                .include_dirs
                .iter()
                .all(|dir| dir.visibility == Visibility::Interface)
            && self
                .link_libs
                .iter()
                .all(|lib| lib.visibility == Visibility::Interface)
    }

    /// Include directories propagated to consumers of this target
    /// (`INTERFACE` and `PUBLIC` entries).
    pub fn consumer_include_dirs(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.include_dirs
            .iter()
            .filter(|dir| dir.visibility != Visibility::Private)
            .map(|dir| dir.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_and_alias() {
        assert_eq!(BUILD.target, "bf_intern_profile");
        assert_eq!(BUILD.alias, "bf::intern::profile");
    }

    #[test]
    fn header_only_interface_target() {
        assert!(BUILD.has_source("PRF_profile.hh"));
        assert_eq!(BUILD.sources.len(), 1);
        assert!(BUILD.is_header_only_interface());
        assert_eq!(BUILD.consumer_include_dirs().collect::<Vec<_>>(), vec!["."]);
        assert!(BUILD.system_include_dirs.is_empty());
    }

    #[test]
    fn optional_tracy_client_propagated() {
        assert!(BUILD.links("bf::dependencies::optional::tracy_client"));
        assert_eq!(BUILD.link_libs.len(), 1);
        assert_eq!(BUILD.link_libs[0].visibility, Visibility::Interface);
        // WITH_TRACY is a consumer-side switch, not set here.
        assert!(!BUILD.defines("WITH_TRACY"));
    }
}
