//! Rust port of `source/blender/editors/space_console/CMakeLists.txt` (write-only program; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_console/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";

pub const LIB_NAME: &str = "bf_editor_space_console";
pub const INC: &[&str] = &["../include", "../../makesrna"];
pub const SRC: &[&str] = &["console_draw.cc", "console_ops.cc", "space_console.cc", "console_intern.hh"];
pub const LIB: &[&str] = &["bf::blenfont", "bf::blenkernel", "bf::blenlib", "bf::blenloader", "bf::dna", "bf::gpu", "bf::intern::guardedalloc", "bf::windowmanager"];
/// Conditional defines/libs: (option, define-or-lib, is_define).
pub const CONDITIONALS: &[(&str, &str, bool)] = &[("WITH_INPUT_IME", "WITH_INPUT_IME", true), ("WITH_PYTHON", "WITH_PYTHON", true)];
pub fn active_conditionals(enabled: &[&str]) -> Vec<&'static str> {
    CONDITIONALS.iter().filter(|(opt, _, _)| enabled.contains(opt)).map(|(_, v, _)| *v).collect() }
pub fn source_count() -> usize { SRC.len() }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn tables() { assert!(!SRC.is_empty()); assert!(LIB_NAME.starts_with("bf_editor_")); } }
