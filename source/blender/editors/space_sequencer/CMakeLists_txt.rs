//! Build definition for bf_editor_space_sequencer: include dirs, sources and libraries.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 82;
pub const STATUS: &str = "written";

/// CMake library target defined by this file.
pub const TARGET: &str = "bf_editor_space_sequencer";
pub const INCLUDE_DIRS: &[&str] = &["../include", "../../makesrna", "${CMAKE_BINARY_DIR}/source/blender/makesrna"];
pub const INCLUDE_SYSTEM_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &["sequencer_add.cc", "sequencer_add_menu_scene.cc", "sequencer_add_modifier_assets.cc", "sequencer_buttons.cc", "sequencer_channels_draw.cc", "sequencer_channels_edit.cc", "sequencer_clipboard.cc", "sequencer_drag_drop.cc", "sequencer_edit.cc", "sequencer_modifier.cc", "sequencer_ops.cc", "sequencer_preview.cc", "sequencer_preview_draw.cc", "sequencer_proxy.cc", "sequencer_quads_batch.cc", "sequencer_retiming.cc", "sequencer_retiming_draw.cc", "sequencer_scopes.cc", "sequencer_select.cc", "sequencer_strips_batch.cc", "sequencer_text_edit.cc", "sequencer_thumbnails.cc", "sequencer_timeline_draw.cc", "sequencer_view.cc", "space_sequencer.cc", "sequencer_intern.hh", "sequencer_quads_batch.hh", "sequencer_scopes.hh", "sequencer_strips_batch.hh"];
pub const LIBRARIES: &[&str] = &["bf::asset_system", "bf::blenfont", "bf::blenkernel", "bf::blenlib", "bf::blenloader", "bf::blentranslation", "bf::depsgraph", "bf::dna", "bf::draw", "bf_editor_interface", "bf_editor_util", "bf::gpu", "bf::imbuf", "bf::imbuf::movie", "bf::imbuf::opencolorio", "bf::intern::guardedalloc", "bf::intern::profile", "bf::animrig", "bf::nodes", "bf::sequencer", "bf::windowmanager", "bf::dependencies::optional::audaspace", "bf::intern::clog"];
/// Dependency on the generated RNA prototypes, where declared.
pub const DEPENDS_ON_RNA: bool = True;
pub const RNA_DEPENDENCY: &str = "bf_rna";
/// With IME input enabled, WITH_INPUT_IME is defined.
pub const WITH_INPUT_IME_DEFINE: &str = "WITH_INPUT_IME";
#[cfg(test)] mod tests { use super::*;
 #[test] fn target_and_sources(){ assert!(!TARGET.is_empty()); assert!(!SOURCES.is_empty());
   assert!(SOURCES.iter().all(|s| s.ends_with(".cc") || s.ends_with(".hh"))); }
}
