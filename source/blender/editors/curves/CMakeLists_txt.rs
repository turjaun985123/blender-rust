//! Curves editor build definition (mirrors `CMakeLists.txt`).
pub const ORIGINAL_PATH: &str = "source/blender/editors/curves/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 62;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_editor_curves";
pub const INCLUDE_DIRS: &[&str] = &["../include", "../../makesrna", "${CMAKE_BINARY_DIR}/source/blender/makesrna"];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &[
    "intern/curves_add.cc", "intern/curves_attribute_set.cc", "intern/curves_data.cc",
    "intern/curves_draw.cc", "intern/curves_edit.cc", "intern/curves_extrude.cc",
    "intern/curves_masks.cc", "intern/curves_ops.cc", "intern/curves_pen.cc",
    "intern/curves_selection.cc", "intern/curves_undo.cc", "intern/join.cc",
    "intern/select_linked_pick.cc", "intern/separate.cc",
];
/// All linked PRIVATE.
pub const LIBRARIES: &[&str] = &[
    "bf::blenkernel", "bf::blenlib", "bf::blentranslation", "bf::bmesh",
    "bf::depsgraph", "bf::dna", "bf::extern::curve_fit_nd", "bf::functions",
    "bf::geometry", "bf::gpu", "bf::intern::clog", "bf::intern::guardedalloc",
    "bf::nodes", "bf::windowmanager",
];
pub const DEPENDENCIES: &[&str] = &["bf_rna"];
pub const TEST_SUITE: &str = "editor_curves";
pub const TEST_SOURCES: &[&str] = &["tests/curves_edit_test.cc"];
pub const TEST_INCLUDE_DIRS: &[&str] = &[];
pub const TEST_LIBRARIES: &[&str] = &[];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuildDefinition {
    pub library: &'static str,
    pub sources: &'static [&'static str],
    pub include_dirs: &'static [&'static str],
    pub system_include_dirs: &'static [&'static str],
    pub libraries: &'static [&'static str],
    pub dependencies: &'static [&'static str],
    pub test_suite: Option<&'static str>,
}
pub const fn build_definition(with_gtests: bool) -> BuildDefinition {
    BuildDefinition {
        library: LIBRARY_NAME, sources: SOURCES, include_dirs: INCLUDE_DIRS,
        system_include_dirs: SYSTEM_INCLUDE_DIRS, libraries: LIBRARIES,
        dependencies: DEPENDENCIES,
        test_suite: if with_gtests { Some(TEST_SUITE) } else { None },
    }
}
pub fn source_is_compiled(path: &str) -> bool { SOURCES.contains(&path) }
pub fn links_library(name: &str) -> bool { LIBRARIES.contains(&name) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn definition_matches_original() {
        assert_eq!(SOURCES.len(), 14);
        assert_eq!(LIBRARIES.len(), 14);
        assert!(source_is_compiled("intern/curves_draw.cc"));
        assert!(!source_is_compiled("intern/curves_pen.cc ") );
        assert!(links_library("bf::extern::curve_fit_nd"));
        assert_eq!(build_definition(true).test_suite, Some("editor_curves"));
        assert_eq!(build_definition(false).test_suite, None);
        assert!(SYSTEM_INCLUDE_DIRS.is_empty() && TEST_LIBRARIES.is_empty());
    }
}
