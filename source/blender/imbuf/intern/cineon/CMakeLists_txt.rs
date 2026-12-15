//! Rust equivalent of upstream `source/blender/imbuf/intern/cineon/CMakeLists.txt` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/cineon/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written";

//! Build description of the cineon library, as data.

pub const LIBRARY_NAME: &str = "bf_imbuf_cineon";
pub const INCLUDE_DIRS: &[&str] = &[".", "..", "../.."];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &[
    "cineonlib.h", "logImageCore.h", "logmemfile.h",
    "cineon_dpx.cc", "cineonlib.cc", "logImageCore.cc", "logmemfile.cc",
];
pub const LIBRARIES: &[&str] = &[
    "bf::blenkernel", "bf::blenlib", "bf::dna", "bf::intern::guardedalloc",
];
/// Compile definition added when WITH_IMAGE_CINEON is enabled.
pub const CINEON_DEFINE: &str = "WITH_IMAGE_CINEON";

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sources() { assert_eq!(SOURCES.len(), 7); assert_eq!(LIBRARIES.len(), 4); }
}
