//! Rust equivalent of upstream `source/blender/editors/uvedit/CMakeLists.txt`:
//! the bf_editor_uvedit library manifest as data.

pub const ORIGINAL_PATH: &str = "source/blender/editors/uvedit/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_editor_uvedit";
pub const INCLUDE_DIRS: &[&str] = &[
    "../include", "../../makesrna", "../../../../intern/eigen",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];
pub const SOURCES: &[&str] = &[
    "uvedit_buttons.cc", "uvedit_clipboard.cc", "uvedit_clipboard_graph_iso.cc",
    "uvedit_draw.cc", "uvedit_islands.cc", "uvedit_ops.cc", "uvedit_path.cc",
    "uvedit_rip.cc", "uvedit_select.cc", "uvedit_smart_stitch.cc",
    "uvedit_unwrap_ops.cc", "uvedit_clipboard_graph_iso.hh", "uvedit_intern.hh",
];
pub const LIBRARIES: &[&str] = &[
    "bf::blenkernel", "bf::blenlib", "bf::blentranslation", "bf::bmesh",
    "bf::depsgraph", "bf::dna", "bf::geometry", "bf::gpu", "bf::imbuf",
    "bf::intern::guardedalloc", "bf::nodes", "bf::windowmanager",
];
pub const OPTIONAL_LIBRARIES: &[(&str, &str, &str)] =
    &[("WITH_UV_SLIM", "bf_intern_slim", "WITH_UV_SLIM")];
pub const DEPENDENCIES: &[&str] = &["bf_rna"];

pub fn sources_with_slim(with_uv_slim: bool) -> Vec<&'static str> {
    let mut libs: Vec<&str> = LIBRARIES.to_vec();
    if with_uv_slim { libs.push("bf_intern_slim"); }
    libs
}
pub fn defines(with_uv_slim: bool) -> Vec<&'static str> {
    if with_uv_slim { vec!["WITH_UV_SLIM"] } else { Vec::new() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn manifest() {
        assert_eq!(SOURCES.len(), 13);
        assert!(SOURCES.contains(&"uvedit_ops.cc"));
        assert_eq!(sources_with_slim(false).len(), 12);
        assert_eq!(sources_with_slim(true).len(), 13);
        assert!(defines(true).contains(&"WITH_UV_SLIM"));
    }
}
