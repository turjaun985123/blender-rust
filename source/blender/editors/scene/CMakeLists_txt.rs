//! Build manifest for the scene editor library.
//!
//! Original: `source/blender/editors/scene/CMakeLists.txt` (40 lines, upstream commit 7d892b4e).
//! Self-contained Rust re-implementation over stand-in types; no upstream
//! code copied. Host integration (DNA/RNA/window-manager/GPU) is modelled
//! by the plain data types below so the logic is testable in isolation.

pub const ORIGINAL_PATH: &str = "source/blender/editors/scene/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written";

/// Build manifest mirroring the CMakeLists: include dirs, sources, libs.
pub const TARGET: &str = "bf_editor_scene";
pub const INCLUDE_DIRS: &[&str] = &["../asset", "../include", "../../makesrna", "${CMAKE_BINARY_DIR}/source/blender/makesrna"];
pub const SOURCES: &[&str] = &["scene_compositor.cc", "scene_edit.cc", "scene_fps.cc"];
pub const LIBRARIES: &[&str] = &["PRIVATE bf::asset_system", "PRIVATE bf::blenkernel", "PRIVATE bf::blenlib", "PRIVATE bf::blentranslation", "PRIVATE bf::depsgraph", "PRIVATE bf::dna", "PRIVATE bf::intern::guardedalloc", "PRIVATE bf::nodes", "PRIVATE bf::sequencer", "PRIVATE bf::windowmanager"];
pub const DEPENDENCIES: &[(&str, &str)] = &[("bf_editor_scene", "bf_rna")];
pub const CONDITIONAL_DEFINES: &[(&str, &str)] = &[];

pub fn source_files() -> Vec<&'static str> {
    SOURCES.iter().copied().filter(|s| s.ends_with(".cc")).collect()
}
pub fn header_files() -> Vec<&'static str> {
    SOURCES.iter().copied().filter(|s| s.ends_with(".hh") || s.ends_with(".h")).collect()
}
pub fn private_libraries() -> Vec<&'static str> {
    LIBRARIES.iter().filter_map(|l| l.strip_prefix("PRIVATE ")).collect()
}
/// Defines active for a set of enabled CMake options.
pub fn active_defines(enabled_options: &[&str]) -> Vec<&'static str> {
    CONDITIONAL_DEFINES.iter()
        .filter(|(opt, _)| enabled_options.contains(opt)).map(|(_, d)| *d).collect()
}
pub fn manifest_is_consistent() -> bool {
    !TARGET.is_empty() && !SOURCES.is_empty()
        && SOURCES.iter().all(|s| !s.contains(' '))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn manifest() {
        assert!(manifest_is_consistent());
        assert!(!source_files().is_empty());
        assert!(private_libraries().iter().all(|l| !l.starts_with("PRIVATE")));
    }
}
