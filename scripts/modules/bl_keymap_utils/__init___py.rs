//! Rust conversion of upstream Blender file `scripts/modules/bl_keymap_utils/__init__.py`.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bl_keymap_utils/__init__.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 9;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Submodules exported by the package (`__all__`).
pub const ALL: &[&str] = &["io", "keymap_from_toolbar", "keymap_hierarchy"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exports() {
        assert_eq!(ALL, ["io", "keymap_from_toolbar", "keymap_hierarchy"]);
    }
}
