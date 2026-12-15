//! Rust conversion of upstream Blender file `scripts/modules/gpu_extras/__init__.py`.
//!
//! Module API (0 functions, 0 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/gpu_extras/__init__.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 8;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("__all__", "('batch', 'presets')"),
];

/// Submodules re-exported by the original package (`__all__`), in order.
pub const ALL: &[&str] = &["batch", "presets"];

/// Whether `name` is one of the package's public submodules.
pub fn is_public_submodule(name: &str) -> bool {
    ALL.contains(&name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_submodules_are_listed() {
        assert!(is_public_submodule("batch"));
        assert!(is_public_submodule("presets"));
        assert!(!is_public_submodule("shader"));
    }
}
