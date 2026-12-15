//! Build definition of the bf_editor_asset library as data tables.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/CMakeLists.txt` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 85;

/// Conversion status of this file.
pub const STATUS: &str = "written";
pub const LIBRARY_NAME: &str = "bf_editor_asset";
pub const INCLUDE_DIRS: [&str; 7] = [".", "../include", "../../gpu", "../../imbuf",
    "../../makesrna", "${CMAKE_CURRENT_BINARY_DIR}/../../makesdna/intern",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna"];
pub const INCLUDE_DIRS_SYS: [&str; 0] = [];
pub const SOURCES: [&str; 23] = [
 "intern/asset_catalog.cc","intern/asset_filter.cc","intern/asset_import.cc",
 "intern/asset_indexer.cc","intern/asset_indexer_remote_file_status.cc",
 "intern/asset_indexer_remote_listing.cc","intern/asset_indexer_remote_listing_v1.cc",
 "intern/asset_library_reference_enum.cc","intern/asset_library_utils.cc",
 "intern/asset_list.cc","intern/asset_mark_clear.cc","intern/asset_menu_utils.cc",
 "intern/asset_ops.cc","intern/asset_shelf.cc","intern/asset_shelf_asset_view.cc",
 "intern/asset_shelf_catalog_selector.cc","intern/asset_shelf_popover.cc",
 "intern/asset_shelf_regiondata.cc","intern/asset_shelf_settings.cc",
 "intern/asset_temp_id_consumer.cc","intern/asset_type.cc","intern/asset_ui_utils.cc",
 "intern/custom_asset_library_list_ui.cc"];
pub const HEADERS: [&str; 16] = [
 "ED_asset_catalog.hh","ED_asset_filter.hh","ED_asset_import.hh","ED_asset_indexer.hh",
 "ED_asset_library.hh","ED_asset_library_ui.hh","ED_asset_list.hh","ED_asset_mark_clear.hh",
 "ED_asset_shelf.hh","ED_asset_temp_id_consumer.hh","ED_asset_type.hh",
 "intern/asset_index.hh","intern/asset_indexer_remote_file_status.hh",
 "intern/asset_indexer_remote_listing.hh","intern/asset_library_reference.hh",
 "intern/asset_shelf.hh"];
pub const LIBRARIES: [&str; 9] = ["bf::asset_system","bf::blenkernel","bf::blenlib",
 "bf::blenloader","bf::blentranslation","bf::dna","bf::intern::clog",
 "bf::intern::guardedalloc","bf::windowmanager"];
pub const PYTHON_INCLUDE: &str = "../../python";
pub const PYTHON_DEFINE: &str = "WITH_PYTHON";
pub const DEPENDENCIES: [&str; 1] = ["bf_rna"];
#[derive(Clone, Debug, PartialEq)]
pub struct BuildDef { pub name: &'static str, pub sources: Vec<&'static str>,
    pub includes: Vec<&'static str>, pub libraries: Vec<&'static str>,
    pub defines: Vec<&'static str>, pub dependencies: Vec<&'static str> }
pub fn build_def(with_python: bool) -> BuildDef {
    let mut includes: Vec<_> = INCLUDE_DIRS.to_vec();
    let mut defines = Vec::new();
    if with_python { includes.push(PYTHON_INCLUDE); defines.push(PYTHON_DEFINE); }
    let mut sources: Vec<_> = SOURCES.to_vec();
    sources.extend(HEADERS);
    BuildDef { name: LIBRARY_NAME, sources, includes,
               libraries: LIBRARIES.to_vec(), defines, dependencies: DEPENDENCIES.to_vec() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn python_toggle() {
        assert!(build_def(true).defines.contains(&"WITH_PYTHON"));
        assert!(build_def(false).defines.is_empty());
        assert_eq!(build_def(false).sources.len(), 39);
    }
}
