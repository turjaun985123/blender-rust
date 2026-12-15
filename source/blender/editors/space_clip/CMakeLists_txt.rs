//! Build manifest for the clip editor library.
//! Original: `source/blender/editors/space_clip/CMakeLists.txt` (59 lines).
//! STATUS: written — manifest as data; no build is performed.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written";
pub const LIBRARY_NAME: &str = "bf_editor_space_clip";
pub const INCLUDE_DIRS: &[&str] = &["../include", "../../makesrna", "${CMAKE_BINARY_DIR}/source/blender/makesrna"];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &[
    "clip_buttons.cc", "clip_dopesheet_draw.cc", "clip_dopesheet_ops.cc",
    "clip_draw.cc", "clip_editor.cc", "clip_graph_draw.cc", "clip_graph_ops.cc",
    "clip_ops.cc", "clip_utils.cc", "space_clip.cc", "tracking_ops.cc",
    "tracking_ops_detect.cc", "tracking_ops_orient.cc", "tracking_ops_plane.cc",
    "tracking_ops_solve.cc", "tracking_ops_stabilize.cc", "tracking_ops_track.cc",
    "tracking_ops_utils.cc", "tracking_select.cc",
    "clip_intern.hh", "tracking_ops_intern.hh",
];
pub const LIBRARIES: &[&str] = &[
    "bf::blenfont", "bf::blenkernel", "bf::blenlib", "bf::blenloader",
    "bf::blentranslation", "bf::depsgraph", "bf::dna", "bf::gpu", "bf::imbuf",
    "bf::imbuf::movie", "bf::intern::guardedalloc", "bf::windowmanager",
];
pub const DEPENDENCIES: &[&str] = &["bf_rna"]; // RNA_prototypes.hh
pub fn source_count() -> usize { SOURCES.len() }
pub fn has_source(name: &str) -> bool { SOURCES.contains(&name) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn manifest() {
        assert_eq!(source_count(), 21);
        assert!(has_source("clip_draw.cc"));
        assert!(LIBRARIES.contains(&"bf::gpu"));
    }
}
