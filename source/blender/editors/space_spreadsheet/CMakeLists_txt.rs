//! Rust mirror of the spreadsheet editor build description.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 62;
pub const STATUS: &str = "written";
pub const LIBRARY_NAME: &str = "bf_editor_space_spreadsheet";
pub const INCLUDE_DIRS: &[&str] = &["../include", "../../makesrna", "${CMAKE_BINARY_DIR}/source/blender/makesrna"];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &[
    "space_spreadsheet.cc", "spreadsheet_column.cc", "spreadsheet_data_source.cc",
    "spreadsheet_data_source_geometry.cc", "spreadsheet_dataset_draw.cc", "spreadsheet_draw.cc",
    "spreadsheet_layout.cc", "spreadsheet_ops.cc", "spreadsheet_panels.cc",
    "spreadsheet_row_filter.cc", "spreadsheet_row_filter_ui.cc", "spreadsheet_table.cc",
    "spreadsheet_column.hh", "spreadsheet_column_values.hh", "spreadsheet_data_source.hh",
    "spreadsheet_data_source_geometry.hh", "spreadsheet_dataset_draw.hh", "spreadsheet_draw.hh",
    "spreadsheet_intern.hh", "spreadsheet_layout.hh", "spreadsheet_row_filter.hh",
    "spreadsheet_row_filter_ui.hh", "spreadsheet_table.hh",
];
pub const LINK_LIBRARIES: &[&str] = &[
    "bf::blenfont", "bf::blenkernel", "bf::blenlib", "bf::blenloader", "bf::blentranslation",
    "bf::bmesh", "bf::depsgraph", "bf::dna", "bf::functions", "bf::gpu",
    "bf::intern::guardedalloc", "bf::nodes", "bf::windowmanager",
];
pub const DEPENDENCIES: &[&str] = &["bf_rna"];
pub fn is_source(name: &str) -> bool { SOURCES.contains(&name) }
pub fn is_header(name: &str) -> bool { name.ends_with(".hh") && is_source(name) }
#[cfg(test)]
mod tests { use super::*; #[test] fn counts() { assert_eq!(SOURCES.len(), 23); assert_eq!(LINK_LIBRARIES.len(), 13); assert!(is_header("spreadsheet_column.hh")); } }
