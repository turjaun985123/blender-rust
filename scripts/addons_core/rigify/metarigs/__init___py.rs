//! Rigify `metarigs` package marker.
//!
//! The upstream `__init__.py` is an empty file (0 bytes): it only makes
//! `metarigs` a package so the metarig modules under it (`human`, the
//! `Animals` and `Basic` subpackages, ...) can be imported by the
//! rigify add-on. It declares no symbols, registers nothing and runs
//! no code at import time, so the faithful Rust conversion is this
//! marker module with the provenance constants below.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/metarigs/__init__.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 0;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The upstream package init is empty: no symbols are exported and no
/// registration happens here (metarig discovery lives in the rigify
/// add-on proper, not in this package marker).
pub const EXPORTED_SYMBOLS: &[&str] = &[];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_package_marker() {
        assert_eq!(ORIGINAL_LINES, 0);
        assert!(EXPORTED_SYMBOLS.is_empty());
        assert_eq!(STATUS, "written");
    }
}
