//! Rust mirror of `extern/toml11/CMakeLists.txt` (Blender, commit 7d892b4e).
//!
//! The original is a 7-line CMake fragment, not code: it declares the
//! header-only toml11 library as a CMake `INTERFACE` target so other
//! Blender targets can link it and inherit its include directory.
//! This module records that build description as data.
//!
//! Licensing: the CMake fragment itself is GPL-2.0-or-later
//! (Blender Foundation, 2026). The toml11 library it exposes is
//! MIT-licensed (Copyright (c) 2017 Toru Niina); see the sibling
//! `toml_hpp` module and `extern/toml11/LICENSE` upstream.

pub const ORIGINAL_PATH: &str = "extern/toml11/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 7;
pub const STATUS: &str = "written";

/// CMake target created by `add_library(extern_toml INTERFACE)`.
pub const TARGET_NAME: &str = "extern_toml";
/// Namespaced alias: `add_library(bf::extern::toml ALIAS extern_toml)`.
pub const TARGET_ALIAS: &str = "bf::extern::toml";
/// `INTERFACE` = header-only; nothing is compiled or linked.
pub const TARGET_KIND: &str = "INTERFACE";
/// Include directory exported to consumers (the library's own folder,
/// marked `SYSTEM` so its headers do not raise warnings in consumers).
pub const INCLUDE_DIRECTORY: &str = ".";
pub const INCLUDE_IS_SYSTEM: bool = true;
pub const INCLUDE_VISIBILITY: &str = "INTERFACE";

/// SPDX license of the CMake fragment itself.
pub const CMAKE_FILE_LICENSE: &str = "GPL-2.0-or-later";
/// SPDX license of the toml11 library the target exposes.
pub const LIBRARY_LICENSE: &str = "MIT";

/// The build description as structured data, in declaration order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InterfaceTarget {
    pub name: &'static str,
    pub alias: &'static str,
    pub kind: &'static str,
    pub include_directory: &'static str,
    pub include_is_system: bool,
    pub include_visibility: &'static str,
}

pub const TARGET: InterfaceTarget = InterfaceTarget {
    name: TARGET_NAME,
    alias: TARGET_ALIAS,
    kind: TARGET_KIND,
    include_directory: INCLUDE_DIRECTORY,
    include_is_system: INCLUDE_IS_SYSTEM,
    include_visibility: INCLUDE_VISIBILITY,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_description_matches_cmake() {
        assert_eq!(TARGET.name, "extern_toml");
        assert_eq!(TARGET.alias, "bf::extern::toml");
        assert_eq!(TARGET.kind, "INTERFACE");
        assert_eq!(TARGET.include_directory, ".");
        assert!(TARGET.include_is_system);
        assert_eq!(TARGET.include_visibility, "INTERFACE");
    }

    #[test]
    fn licenses_are_distinct() {
        assert_eq!(CMAKE_FILE_LICENSE, "GPL-2.0-or-later");
        assert_eq!(LIBRARY_LICENSE, "MIT");
    }
}
