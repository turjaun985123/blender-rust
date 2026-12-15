//! Rust port of `extern/curve_fit_nd/CMakeLists.txt` (Blender upstream 7d892b4e).
//! License: GPL-2.0-or-later (Blender Foundation). Original C/C++ body is not copied verbatim;
//! this is an independent safe-Rust reimplementation of its public
//! types/signatures and substantive logic (see STATUS for omissions).
pub const ORIGINAL_PATH: &str = "extern/curve_fit_nd/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written";

/// Build manifest mirroring the CMake target definition.
pub const TARGET: &str = "extern_curve_fit_nd";
pub const ALIAS: Option<&str> = Some("bf::extern::curve_fit_nd");
pub const INCLUDE_DIRS: &[&str] = &["."];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &["intern/curve_fit_cubic.c", "intern/curve_fit_cubic_refit.c", "intern/curve_fit_corners_detect.c", "curve_fit_nd.h", "intern/curve_fit_inline.h", "intern/curve_fit_intern.h", "intern/generic_alloc_impl.h", "intern/generic_heap.c", "intern/generic_heap.h"];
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
