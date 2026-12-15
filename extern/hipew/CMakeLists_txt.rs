//! Rust representation of `extern/hipew/CMakeLists.txt`.
//! Third-party/build-file license: GPL-2.0-or-later (2021 Blender Foundation).
//! The CMake `blender_add_lib(extern_hipew ...)` declaration as data.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "extern/hipew/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 23;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "extern_hipew";
pub const INCLUDE_DIRS: &[&str] = &[".", "include"];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &["src/hipew.c", "include/hipew.h", "src/util.h"];
pub const LIBRARIES: &[&str] = &[];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BlenderLibrary {
    pub name: &'static str,
    pub sources: &'static [&'static str],
    pub include_dirs: &'static [&'static str],
    pub system_include_dirs: &'static [&'static str],
    pub libraries: &'static [&'static str],
}
pub const LIBRARY: BlenderLibrary = BlenderLibrary {
    name: LIBRARY_NAME,
    sources: SOURCES,
    include_dirs: INCLUDE_DIRS,
    system_include_dirs: SYSTEM_INCLUDE_DIRS,
    libraries: LIBRARIES,
};
impl BlenderLibrary {
    /// The `blender_add_lib(...)` call this file makes, reconstructed.
    pub fn cmake_call(&self) -> String {
        format!(
            "blender_add_lib({} \"${{SRC}}\" \"${{INC}}\" \"${{INC_SYS}}\" \"${{LIB}}\")",
            self.name
        )
    }
    pub fn has_source(&self, path: &str) -> bool { self.sources.contains(&path) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decl() {
        assert_eq!(LIBRARY.name, "extern_hipew");
        assert!(LIBRARY.has_source("src/hipew.c"));
        assert!(LIBRARY.libraries.is_empty());
        assert!(LIBRARY.cmake_call().starts_with("blender_add_lib(extern_hipew"));
    }
}
