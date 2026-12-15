//! Package marker. Original is only a docstring (no code).
pub const ORIGINAL_PATH: &str = "scripts/modules/_bl_i18n_utils/__init__.py";
pub const ORIGINAL_LINES: u32 = 5;
pub const STATUS: &str = "written";
pub const DOC: &str = "Package for translation (i18n) tools.";
/// Submodules of this package in the upstream tree.
pub const SUBMODULES: &[&str] = &["bl_extract_messages", "merge_po", "settings", "settings_user", "utils", "utils_cli", "utils_format", "utils_languages_menu", "utils_rtl", "utils_spell_check"];
pub fn is_package() -> bool { true }
#[cfg(test)] mod tests { use super::*;
    #[test] fn marker() { assert!(is_package()); assert!(!DOC.is_empty() || SUBMODULES.is_empty()); } }
