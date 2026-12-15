//! Rust mirror of `extern/fast_float/CMakeLists.txt`.
//! Upstream: fast_float 8.3.2, MIT License (LICENSE-MIT; Blender's
//! CMake file itself is GPL-2.0-or-later). Header-only INTERFACE library.
pub const ORIGINAL_PATH: &str = "extern/fast_float/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 7;
pub const STATUS: &str = "written";
pub const LIBRARY_NAME: &str = "extern_fast_float";
pub const LIBRARY_ALIAS: &str = "bf::extern::fast_float";
pub const LIBRARY_KIND: &str = "INTERFACE";
pub const INCLUDE_DIRS_SYSTEM: &[&str] = &["."];
pub const SOURCES: &[&str] = &[];
pub const UPSTREAM_VERSION: &str = "8.3.2";
pub const UPSTREAM_LICENSE: &str = "MIT";
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterfaceLibrary { pub name: &'static str, pub alias: &'static str,
    pub system_include_dirs: &'static [&'static str], pub sources: &'static [&'static str] }
pub const fn library() -> InterfaceLibrary { InterfaceLibrary {
    name: LIBRARY_NAME, alias: LIBRARY_ALIAS,
    system_include_dirs: INCLUDE_DIRS_SYSTEM, sources: SOURCES } }
impl InterfaceLibrary {
    pub fn is_header_only(&self) -> bool { self.sources.is_empty() }
    pub fn cmake_snippet(&self) -> String { format!(
        "add_library({} INTERFACE)\ntarget_include_directories({} SYSTEM INTERFACE \".\")\nadd_library({} ALIAS {})\n",
        self.name, self.name, self.alias, self.name) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn header_only() { assert!(library().is_header_only());
        assert!(library().cmake_snippet().contains("bf::extern::fast_float")); } }
