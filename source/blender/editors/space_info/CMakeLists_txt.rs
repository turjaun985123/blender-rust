//! Rust equivalent of `source/blender/editors/space_info/CMakeLists.txt` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_info/CMakeLists.txt";

pub const ORIGINAL_LINES: u32 = 48;

pub const STATUS: &str = "written";

pub const LIBRARY: &str = "bf_editor_space_info";

pub const INCLUDE_DIRS: &[&str] = &["../include", "../../makesrna", "${CMAKE_BINARY_DIR}/source/blender/makesrna"];

pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];

pub const SOURCES: &[&str] = &["info_draw.cc", "info_ops.cc", "info_report.cc", "info_stats.cc", "space_info.cc", "textview.cc", "info_intern.hh", "textview.hh"];

pub const LIBRARIES: &[&str] = &["bf::blenfont", "bf::blenkernel", "bf::blenlib", "bf::blenloader", "bf::blentranslation", "bf::bmesh", "bf::depsgraph", "bf::dna", "bf::gpu", "bf::imbuf", "bf::intern::guardedalloc", "bf::sequencer", "bf::windowmanager"];

pub const DEPENDENCIES: &[&str] = &["bf_rna"];

pub fn is_source(name: &str) -> bool {
SOURCES.contains(&name)
}

pub fn links(lib: &str) -> bool {
LIBRARIES.contains(&lib)
}

#[cfg(test)] mod tests {
use super::*;
#[test] fn manifest() {
assert!(!SOURCES.is_empty());
assert!(links("bf::dna"));
assert_eq!(DEPENDENCIES,&["bf_rna"]);

}

}
