//! Build description as data: sources, includes, link libraries, conditionals.
pub const ORIGINAL_PATH: &str = "source/blender/editors/pointcloud/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written";
pub const LIBRARY: &str = "bf_editor_pointcloud";
pub const SOURCES: &[&str] = &[
    "intern/attribute_set.cc",
    "intern/duplicate.cc",
    "intern/edit.cc",
    "intern/join.cc",
    "intern/operators.cc",
    "intern/selection.cc",
    "intern/separate.cc",
    "intern/undo.cc",
];
pub const INCLUDE_DIRS: &[&str] = &[
    "../include",
    "../../makesrna",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const LINK_LIBRARIES: &[&str] = &[
    "bf::blenkernel",
    "bf::blenlib",
    "bf::depsgraph",
    "bf::dna",
    "bf::geometry",
    "bf::functions",
    "bf::intern::clog",
    "bf::intern::guardedalloc",
    "bf::windowmanager",
];
pub const DEPENDS_ON: &[&str] = &["bf_rna"]; // for RNA_prototypes.hh
pub const ALL_PRIVATE: bool = true;

pub fn source_count() -> usize { SOURCES.len() }
pub fn links(lib: &str) -> bool { LINK_LIBRARIES.contains(&lib) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn sane() { assert!(!SOURCES.is_empty()); assert!(links("bf::dna")); } }
