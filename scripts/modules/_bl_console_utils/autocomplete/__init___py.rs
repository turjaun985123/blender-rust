//! Package marker. Original is only a docstring (no code).
pub const ORIGINAL_PATH: &str = "scripts/modules/_bl_console_utils/autocomplete/__init__.py";
pub const ORIGINAL_LINES: u32 = 7;
pub const STATUS: &str = "written";
pub const DOC: &str = "Package for console specific modules.";
/// Submodules of this package in the upstream tree.
pub const SUBMODULES: &[&str] = &["complete_calltip", "complete_import", "complete_namespace", "intellisense"];
pub fn is_package() -> bool { true }
#[cfg(test)] mod tests { use super::*;
    #[test] fn marker() { assert!(is_package()); assert!(!DOC.is_empty() || SUBMODULES.is_empty()); } }
