//! Rust equivalent of Blender `space_graph/CMakeLists.txt`: build
//! description of the Graph Editor library, as data.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_graph/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_editor_space_graph";
pub const INCLUDE_DIRS: &[&str] = &["../include", "../../makesrna"];
pub const SOURCES: &[&str] = &[
    "graph_buttons.cc",
    "graph_draw.cc",
    "graph_edit.cc",
    "graph_ops.cc",
    "graph_query.cc",
    "graph_select.cc",
    "graph_slider_ops.cc",
    "graph_utils.cc",
    "graph_view.cc",
    "space_graph.cc",
    "graph_intern.hh",
];
pub const LINK_LIBRARIES: &[&str] = &[
    "bf::blenkernel",
    "bf::blenlib",
    "bf::blenfont",
    "bf::blenloader",
    "bf::blentranslation",
    "bf::depsgraph",
    "bf::dna",
    "bf::gpu",
    "bf::intern::guardedalloc",
    "bf::animrig",
    "bf::windowmanager",
    "bf::dependencies::optional::audaspace",
];
/// RNA prototypes must be generated before this library builds.
pub const DEPENDS_ON: &[&str] = &["bf_rna"];

pub fn is_source(file: &str) -> bool {
    SOURCES.contains(&file)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manifest() {
        assert_eq!(SOURCES.len(), 11);
        assert!(is_source("graph_draw.cc"));
        assert!(!is_source("graph_draw.rs"));
        assert!(LINK_LIBRARIES.contains(&"bf::animrig"));
        assert_eq!(DEPENDS_ON, ["bf_rna"]);
    }
}
