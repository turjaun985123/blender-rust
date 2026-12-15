//! Rust port of `extern/binreloc/CMakeLists.txt`.
//! Third-party license: GPL-2.0-or-later (Blender build file); library itself public domain. No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/binreloc/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written";

/// Build description mirrored as data: extern_binreloc static library.
pub const LIBRARY_NAME: &str = "extern_binreloc";
pub const ALIAS: &str = "bf::extern::binreloc";
pub const INC: &[&str] = &["include"];
pub const INC_SYS_PUBLIC: &[&str] = &["include"];
pub const SRC: &[&str] = &["binreloc.c", "include/binreloc.h"];
pub const LIB: &[&str] = &[];
pub const DEFINITIONS: &[&str] = &["ENABLE_BINRELOC"];
pub fn is_enabled(defs:&[&str])->bool{ defs.contains(&"ENABLE_BINRELOC") }
#[cfg(test)] mod tests { use super::*;
 #[test] fn build(){ assert_eq!(SRC.len(),2); assert!(is_enabled(DEFINITIONS)); assert!(!is_enabled(&[])); } }
