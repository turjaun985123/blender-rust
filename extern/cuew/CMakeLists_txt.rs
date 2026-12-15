//! Rust port of `extern/cuew/CMakeLists.txt` (Blender upstream 7d892b4e).
//! License: GPL-2.0-or-later (Blender Foundation). Original C/C++ body is not copied verbatim;
//! this is an independent safe-Rust reimplementation of its public
//! types/signatures and substantive logic (see STATUS for omissions).
pub const ORIGINAL_PATH: &str = "extern/cuew/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 23;
pub const STATUS: &str = "written";

/// Build manifest mirroring the CMake target definition.
pub const TARGET: &str = "extern_cuew";
pub const ALIAS: Option<&str> = None;
pub const INCLUDE_DIRS: &[&str] = &[".", "include"];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &["src/cuew.c", "include/cuew.h"];
pub const LIBRARIES: &[&str] = &[];
pub fn is_header(p: &str) -> bool { p.ends_with(".h") }
pub fn is_source(p: &str) -> bool { p.ends_with(".c") || p.ends_with(".cpp") }
pub fn headers() -> Vec<&"static str> { SOURCES.iter().copied().filter(|p| is_header(p)).collect() }
pub fn translation_units() -> Vec<&"static str> {
    SOURCES.iter().copied().filter(|p| is_source(p)).collect() }
pub fn validate() -> Result<(), &"static str> {
    if TARGET.is_empty() { return Err("empty target"); }
    if translation_units().is_empty() { return Err("no translation units"); }
    for p in SOURCES { if p.starts_with("/") { return Err("absolute path in manifest"); } }
    Ok(())
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn manifest_valid() { assert!(validate().is_ok());
        assert_eq!(headers().len() + translation_units().len(), SOURCES.len()); } }
