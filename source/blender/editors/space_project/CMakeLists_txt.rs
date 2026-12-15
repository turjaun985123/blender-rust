//! Build definition for bf_editor_space_project: include dirs, sources and libraries.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_project/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written";

/// CMake library target defined by this file.
pub const TARGET: &str = "bf_editor_space_project";
pub const INCLUDE_DIRS: &[&str] = &["../include", "../../makesrna", "../asset", "${CMAKE_BINARY_DIR}/source/blender/makesrna"];
pub const INCLUDE_SYSTEM_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &["project_ops.cc", "project_splash_ops.cc", "space_project.cc", "project_intern.hh"];
pub const LIBRARIES: &[&str] = &["bf::blenkernel", "bf::blenlib", "bf::blenloader", "bf::blentranslation", "bf::dna", "bf::imbuf", "bf::intern::guardedalloc", "bf::windowmanager"];
/// Dependency on the generated RNA prototypes, where declared.
pub const DEPENDS_ON_RNA: bool = True;
pub const RNA_DEPENDENCY: &str = "bf_rna";
#[cfg(test)] mod tests { use super::*;
 #[test] fn target_and_sources(){ assert!(!TARGET.is_empty()); assert!(!SOURCES.is_empty());
   assert!(SOURCES.iter().all(|s| s.ends_with(".cc") || s.ends_with(".hh"))); }
}
