//! Rust equivalent of upstream `extern/wcwidth/CMakeLists.txt`.
//!
//! The original declares the `extern_wcwidth` static library (alias
//! `bf::extern::wcwidth`) from `wcwidth.c`/`wcwidth.h`, with the current
//! directory as both a private include path and a PUBLIC system include
//! path, and no link dependencies. This file carries that build definition
//! as data plus the small amount of logic a build driver needs over it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/wcwidth/CMakeLists.txt";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 23;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Library target name passed to `blender_add_lib`.
pub const LIBRARY_NAME: &str = "extern_wcwidth";
/// Alias target (`add_library(bf::extern::wcwidth ALIAS extern_wcwidth)`).
pub const LIBRARY_ALIAS: &str = "bf::extern::wcwidth";
/// Private include directories (`INC`).
pub const INCLUDE_DIRS: &[&str] = &["."];
/// System include directories (`INC_SYS`), exported PUBLIC to consumers.
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &["."];
/// Whether the system include directories are PUBLIC.
pub const SYSTEM_INCLUDE_DIRS_PUBLIC: bool = true;
/// Source files (`SRC`).
pub const SOURCES: &[&str] = &["wcwidth.c", "wcwidth.h"];
/// Link libraries (`LIB`): none.
pub const LINK_LIBRARIES: &[&str] = &[];

/// The whole build definition as one value, mirroring the CMake variables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WcwidthBuildDefinition {
    pub library_name: &'static str,
    pub alias: &'static str,
    pub include_dirs: &'static [&'static str],
    pub system_include_dirs: &'static [&'static str],
    pub system_include_dirs_public: bool,
    pub sources: &'static [&'static str],
    pub link_libraries: &'static [&'static str],
}

pub const BUILD_DEFINITION: WcwidthBuildDefinition = WcwidthBuildDefinition {
    library_name: LIBRARY_NAME,
    alias: LIBRARY_ALIAS,
    include_dirs: INCLUDE_DIRS,
    system_include_dirs: SYSTEM_INCLUDE_DIRS,
    system_include_dirs_public: SYSTEM_INCLUDE_DIRS_PUBLIC,
    sources: SOURCES,
    link_libraries: LINK_LIBRARIES,
};

impl WcwidthBuildDefinition {
    /// Compilation units only (`.c` files), excluding headers.
    pub fn compilation_units(&self) -> Vec<&'static str> {
        self.sources.iter().copied().filter(|s| s.ends_with(".c")).collect()
    }
    /// Header files in the source list.
    pub fn headers(&self) -> Vec<&'static str> {
        self.sources.iter().copied().filter(|s| s.ends_with(".h")).collect()
    }
    /// Include directories a consumer of the alias target inherits:
    /// the PUBLIC system includes.
    pub fn consumer_include_dirs(&self) -> &'static [&'static str] {
        if self.system_include_dirs_public { self.system_include_dirs } else { &[] }
    }
    /// Structural sanity: named target, alias namespaced under `bf::`,
    /// at least one compilation unit, no duplicate sources.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.library_name.is_empty() { return Err("empty library name"); }
        if !self.alias.starts_with("bf::extern::") { return Err("alias outside bf::extern::"); }
        if self.compilation_units().is_empty() { return Err("no compilation units"); }
        for (i, s) in self.sources.iter().enumerate() {
            if self.sources[..i].contains(s) { return Err("duplicate source"); }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definition_matches_cmake() {
        assert_eq!(LIBRARY_NAME, "extern_wcwidth");
        assert_eq!(LIBRARY_ALIAS, "bf::extern::wcwidth");
        assert_eq!(INCLUDE_DIRS, ["."]);
        assert_eq!(SYSTEM_INCLUDE_DIRS, ["."]);
        assert!(SYSTEM_INCLUDE_DIRS_PUBLIC);
        assert_eq!(SOURCES, ["wcwidth.c", "wcwidth.h"]);
        assert!(LINK_LIBRARIES.is_empty());
    }

    #[test]
    fn derived_views() {
        let def = BUILD_DEFINITION;
        assert_eq!(def.compilation_units(), ["wcwidth.c"]);
        assert_eq!(def.headers(), ["wcwidth.h"]);
        assert_eq!(def.consumer_include_dirs(), ["."]);
        assert_eq!(def.validate(), Ok(()));
    }
}
