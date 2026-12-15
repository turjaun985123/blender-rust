//! Rust mirror of `extern/gflags/CMakeLists.txt`.
//! Upstream: gflags 2.2.1, BSD-3-Clause (Google Inc.); Blender CMake
//! file GPL-2.0-or-later. Lib `extern_gflags`; GNU gets
//! `-Wno-cast-function-type`; Windows adds windows_port sources.
pub const ORIGINAL_PATH: &str = "extern/gflags/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written";
pub const LIBRARY_NAME: &str = "extern_gflags";
pub const INCLUDE_DIRS: &[&str] = &["src", "src/gflags"];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const LINK_LIBRARIES: &[&str] = &[];
pub const SOURCES: &[&str] = &[
    "src/gflags.cc", "src/gflags_completions.cc", "src/gflags_reporting.cc",
    "src/gflags/config.h", "src/gflags/gflags_completions.h",
    "src/gflags/gflags_declare.h", "src/gflags/gflags_gflags.h",
    "src/gflags/gflags.h", "src/mutex.h", "src/util.h"];
pub const WINDOWS_SOURCES: &[&str] = &["src/windows_port.cc", "src/windows_port.h"];
pub const GNU_FLAGS: &[&str] = &["-Wno-cast-function-type"];
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildSpec { pub sources: Vec<&'static str>, pub include_dirs: &'static [&'static str],
    pub compile_flags: Vec<&'static str>, pub definitions_from: &'static str }
pub fn build_spec(is_windows: bool, is_gnu: bool) -> BuildSpec {
    let mut sources = SOURCES.to_vec();
    if is_windows { sources.extend_from_slice(WINDOWS_SOURCES); }
    BuildSpec { sources, include_dirs: INCLUDE_DIRS,
        compile_flags: if is_gnu { GNU_FLAGS.to_vec() } else { Vec::new() },
        definitions_from: "GFLAGS_DEFINES" }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn windows_adds_port() {
        assert_eq!(build_spec(true, true).sources.len(), SOURCES.len() + 2);
        assert!(build_spec(false, false).compile_flags.is_empty()); } }
