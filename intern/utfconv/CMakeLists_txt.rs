//! Rust counterpart of upstream Blender file
//! `intern/utfconv/CMakeLists.txt`.
//!
//! Build description for the UTF conversion target: its sources
//! (including the Windows-only helpers appended under `WIN32`), its
//! public include directory, and the namespaced alias other targets
//! link against. It links nothing. Expressed as data plus small query
//! helpers, since there is no CMake here.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/utfconv/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 33;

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

/// Platform the build description is evaluated for. Only the `WIN32`
/// distinction matters to this file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Platform {
    Windows,
    Other,
}

/// Target name passed to `blender_add_lib`.
pub const TARGET_NAME: &str = "bf_intern_utfconv";

/// Namespaced alias (`bf::intern::utfconv`) other targets link against.
pub const TARGET_ALIAS: &str = "bf::intern::utfconv";

/// Sources (`SRC`) compiled on every platform: the converter
/// implementation and its public header.
pub const SOURCES: &[&str] = &["utfconv.cc", "utfconv.hh"];

/// Sources appended to `SRC` only under `if(WIN32)`: the wide-char
/// file/environment wrappers. The original comment calls the check odd
/// ("this is only used for windows") and keeps it in case the helpers
/// are one day wanted elsewhere.
pub const WINDOWS_SOURCES: &[&str] = &["utf_winfunc.cc", "utf_winfunc.hh"];

/// Include directories (`INC`): the module's own directory, exported
/// publicly so consumers can include `utfconv.hh`.
pub const INCLUDE_DIRS: &[IncludeDir] = &[IncludeDir {
    path: ".",
    visibility: Visibility::Public,
    system: false,
}];

/// System include directories (`INC_SYS`): none.
pub const SYSTEM_INCLUDE_DIRS: &[IncludeDir] = &[];

/// Link libraries (`LIB`): none; the converter uses only the C library.
pub const LINK_LIBS: &[LinkLib] = &[];

/// Compile definitions added by this file: none.
pub const COMPILE_DEFINITIONS: &[&str] = &[];

/// The complete build description of the target, assembled from the
/// constants above. The Windows-only sources are kept separate and
/// merged by [`BuildDescription::sources_for`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildDescription {
    pub target: &'static str,
    pub alias: &'static str,
    pub sources: &'static [&'static str],
    pub windows_sources: &'static [&'static str],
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
    windows_sources: WINDOWS_SOURCES,
    include_dirs: INCLUDE_DIRS,
    system_include_dirs: SYSTEM_INCLUDE_DIRS,
    link_libs: LINK_LIBS,
    compile_definitions: COMPILE_DEFINITIONS,
};

impl BuildDescription {
    /// All sources compiled for `platform`, in the original order:
    /// the unconditional `SRC` first, then the `WIN32` appends.
    pub fn sources_for(&self, platform: Platform) -> Vec<&'static str> {
        let mut sources: Vec<&'static str> = self.sources.to_vec();
        if platform == Platform::Windows {
            sources.extend_from_slice(self.windows_sources);
        }
        sources
    }

    /// Whether `source` is compiled for `platform`.
    pub fn has_source(&self, platform: Platform, source: &str) -> bool {
        self.sources.contains(&source)
            || (platform == Platform::Windows && self.windows_sources.contains(&source))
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_and_alias() {
        assert_eq!(BUILD.target, "bf_intern_utfconv");
        assert_eq!(BUILD.alias, "bf::intern::utfconv");
    }

    #[test]
    fn windows_sources_only_on_windows() {
        assert_eq!(
            BUILD.sources_for(Platform::Other),
            vec!["utfconv.cc", "utfconv.hh"]
        );
        assert_eq!(
            BUILD.sources_for(Platform::Windows),
            vec!["utfconv.cc", "utfconv.hh", "utf_winfunc.cc", "utf_winfunc.hh"]
        );
        assert!(BUILD.has_source(Platform::Windows, "utf_winfunc.cc"));
        assert!(!BUILD.has_source(Platform::Other, "utf_winfunc.cc"));
        assert!(BUILD.has_source(Platform::Other, "utfconv.cc"));
    }

    #[test]
    fn public_include_and_no_dependencies() {
        assert_eq!(BUILD.public_include_dirs().collect::<Vec<_>>(), vec!["."]);
        assert!(BUILD.system_include_dirs.is_empty());
        assert!(BUILD.link_libs.is_empty());
        assert!(BUILD.compile_definitions.is_empty());
    }
}
