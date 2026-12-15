//! Build definition for bf_editor_space_script: include dirs, sources and libraries.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_script/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written";

/// CMake library target defined by this file.
pub const TARGET: &str = "bf_editor_space_script";
pub const INCLUDE_DIRS: &[&str] = &["../include", "../../makesrna"];
pub const INCLUDE_SYSTEM_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &["script_edit.cc", "script_ops.cc", "space_script.cc", "script_intern.hh"];
pub const LIBRARIES: &[&str] = &["bf::blenkernel", "bf::blenlib", "bf::blenloader", "bf::blentranslation", "bf::dna", "bf::gpu", "bf::intern::guardedalloc", "bf::windowmanager"];
/// Dependency on the generated RNA prototypes, where declared.
pub const DEPENDS_ON_RNA: bool = False;
/// With Python enabled, the python include dir and WITH_PYTHON define are added.
pub const WITH_PYTHON_INCLUDE: &str = "../../python";
pub const WITH_PYTHON_DEFINE: &str = "WITH_PYTHON";
#[cfg(test)] mod tests { use super::*;
 #[test] fn target_and_sources(){ assert!(!TARGET.is_empty()); assert!(!SOURCES.is_empty());
   assert!(SOURCES.iter().all(|s| s.ends_with(".cc") || s.ends_with(".hh"))); }
}
