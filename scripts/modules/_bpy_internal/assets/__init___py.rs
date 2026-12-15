//! Package marker. Original is only a docstring (no code).
pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/assets/__init__.py";
pub const ORIGINAL_LINES: u32 = 3;
pub const STATUS: &str = "written";
pub const DOC: &str = "";
/// Submodules of this package in the upstream tree.
pub const SUBMODULES: &[&str] = &["remote_library"];
pub fn is_package() -> bool { true }
#[cfg(test)] mod tests { use super::*;
    #[test] fn marker() { assert!(is_package()); assert!(!DOC.is_empty() || SUBMODULES.is_empty()); } }
