//! Rust port of `source/blender/editors/space_file/CMakeLists.txt` (write-only program; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 118;
pub const STATUS: &str = "written";

pub const LIB_NAME: &str = "bf_editor_space_file";
pub const INC: &[&str] = &["../asset", "../include", "../../makesrna"];
pub const SRC: &[&str] = &["asset_catalog_tree_view.cc", "file_banner.cc", "file_banner_remote_assets.cc", "file_context.cc", "file_draw.cc", "file_indexer.cc", "file_ops.cc", "file_panels.cc", "file_utils.cc", "filelist/filelist.cc", "filelist/filelist_filter.cc", "filelist/filelist_readjob.cc", "filelist/filelist_readjob_asset_library_all.cc", "filelist/filelist_readjob_asset_library_current_file.cc", "filelist/filelist_readjob_asset_library_essentials.cc", "filelist/filelist_readjob_asset_library_on_disk.cc", "filelist/filelist_readjob_asset_library_remote.cc", "filelist/filelist_readjob_common.cc", "filelist/filelist_readjob_directories.cc", "filelist/filelist_readjob_library.cc", "filelist/filelist_sort.cc", "filesel.cc", "folder_history.cc", "fsmenu.cc", "space_file.cc", "file_banner.hh", "file_indexer.hh", "file_intern.hh", "filelist.hh", "filelist/filelist_intern.hh", "filelist/filelist_readjob.hh", "fsmenu.hh"];
pub const LIB: &[&str] = &["bf::asset_system", "bf::blenfont", "bf::blenkernel", "bf::blenlib", "bf::blenloader", "bf::blentranslation", "bf::dna", "bf::gpu", "bf::imbuf", "bf::imbuf::movie", "bf::intern::clog", "bf::intern::guardedalloc", "bf::render", "bf::windowmanager"];
/// Conditional defines/libs: (option, define-or-lib, is_define).
pub const CONDITIONALS: &[(&str, &str, bool)] = &[("WIN32", "fsmenu_system_win32.cc", false), ("APPLE", "fsmenu_system_macos.mm", false), ("UNIX", "fsmenu_system_unix.cc", false), ("WIN32", "bf::intern::utfconv", false), ("WITH_HEADLESS", "WITH_HEADLESS", true), ("WITH_IMAGE_OPENJPEG", "WITH_IMAGE_OPENJPEG", true), ("WITH_IMAGE_CINEON", "WITH_IMAGE_CINEON", true), ("WITH_IMAGE_WEBP", "WITH_IMAGE_WEBP", true), ("WITH_FREESTYLE", "WITH_FREESTYLE", true)];
pub fn active_conditionals(enabled: &[&str]) -> Vec<&'static str> {
    CONDITIONALS.iter().filter(|(opt, _, _)| enabled.contains(opt)).map(|(_, v, _)| *v).collect() }
pub fn source_count() -> usize { SRC.len() }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn tables() { assert!(!SRC.is_empty()); assert!(LIB_NAME.starts_with("bf_editor_")); } }
