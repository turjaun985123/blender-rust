//! Rust mirror of upstream Blender `source/blender/io/CMakeLists.txt`.
//!
//! The original is a pure CMake subdirectory list: `common` and `csv` are
//! always added, every other format subdirectory is gated on a `WITH_*`
//! build option. This module encodes that table as data plus the selection
//! logic, so the gating can be exercised without CMake.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/io/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 43;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// One `add_subdirectory` entry of the original, in original order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Subdirectory {
    /// Directory name passed to `add_subdirectory`.
    pub name: &'static str,
    /// CMake option guarding the entry, or `None` when unconditional.
    pub option: Option<&'static str>,
}

const fn always(name: &'static str) -> Subdirectory {
    Subdirectory { name, option: None }
}

const fn gated(name: &'static str, option: &'static str) -> Subdirectory {
    Subdirectory {
        name,
        option: Some(option),
    }
}

/// All subdirectory entries, in the exact order of the original file.
pub const SUBDIRECTORIES: &[Subdirectory] = &[
    always("common"),
    always("csv"),
    gated("wavefront_obj", "WITH_IO_WAVEFRONT_OBJ"),
    gated("ply", "WITH_IO_PLY"),
    gated("spz", "WITH_IO_SPZ"),
    gated("stl", "WITH_IO_STL"),
    gated("grease_pencil", "WITH_IO_GREASE_PENCIL"),
    gated("fbx", "WITH_IO_FBX"),
    gated("alembic", "WITH_ALEMBIC"),
    gated("usd", "WITH_USD"),
    gated("otio", "WITH_OPENTIMELINEIO"),
];

/// Build options consulted by this file, in order of first appearance.
pub fn option_names() -> Vec<&'static str> {
    SUBDIRECTORIES.iter().filter_map(|s| s.option).collect()
}

/// Subdirectories CMake would add for the given option predicate
/// (`is_enabled` stands in for CMake's `if(WITH_...)` evaluation).
pub fn selected_subdirectories<F: Fn(&str) -> bool>(is_enabled: F) -> Vec<&'static str> {
    SUBDIRECTORIES
        .iter()
        .filter(|s| s.option.map_or(true, &is_enabled))
        .map(|s| s.name)
        .collect()
}

/// Whether `name` is a subdirectory declared by this file at all.
pub fn is_declared(name: &str) -> bool {
    SUBDIRECTORIES.iter().any(|s| s.name == name)
}

/// The option gating `name`: outer `None` if undeclared, inner `None` if
/// the subdirectory is added unconditionally.
pub fn gating_option(name: &str) -> Option<Option<&'static str>> {
    SUBDIRECTORIES.iter().find(|s| s.name == name).map(|s| s.option)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_matches_original() {
        assert_eq!(SUBDIRECTORIES.len(), 11);
        assert_eq!(option_names().len(), 9);
        assert_eq!(SUBDIRECTORIES[0].name, "common");
        assert_eq!(SUBDIRECTORIES[1].name, "csv");
        assert_eq!(gating_option("alembic"), Some(Some("WITH_ALEMBIC")));
        assert_eq!(gating_option("common"), Some(None));
        assert_eq!(gating_option("nope"), None);
        assert!(is_declared("usd"));
        assert!(!is_declared("obj"));
    }

    #[test]
    fn selection_follows_options() {
        // Everything off: only the two unconditional directories.
        assert_eq!(selected_subdirectories(|_| false), vec!["common", "csv"]);
        // Everything on: the full list, original order preserved.
        let all = selected_subdirectories(|_| true);
        assert_eq!(all.len(), 11);
        assert_eq!(all[2], "wavefront_obj");
        assert_eq!(all[10], "otio");
        // A single option enables exactly its directory.
        assert_eq!(
            selected_subdirectories(|o| o == "WITH_IO_STL"),
            vec!["common", "csv", "stl"]
        );
    }
}
