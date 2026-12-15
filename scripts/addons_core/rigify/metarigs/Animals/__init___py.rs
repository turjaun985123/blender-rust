//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Empty package marker upstream; nothing to convert beyond
//! recording that fact.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/metarigs/Animals/__init__.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 0;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The upstream package marker is empty: it only makes `Animals` a
/// package so the metarig menu can discover the animal metarigs
/// (bird, cat, horse, shark, wolf) inside it.
pub const PACKAGE_MARKER_ONLY: bool = true;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_package() {
        assert!(PACKAGE_MARKER_ONLY);
        assert_eq!(ORIGINAL_LINES, 0);
    }
}
