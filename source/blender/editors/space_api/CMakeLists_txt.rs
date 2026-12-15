//! Build definition for `bf_editor_space_api`.
//! Original: `source/blender/editors/space_api/CMakeLists.txt` (50 lines).
//! STATUS: written — include/source/library lists modelled as data with
//! lookup helpers; omitted: actual CMake execution.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_api/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written";
pub const TARGET: &str = "bf_editor_space_api";
pub const INCLUDE_DIRS: &[&str] = &["../include", "../io", "../../makesrna"];
pub const INCLUDE_DIRS_SYS: &[&str] = &[];
pub const SOURCES: &[&str] = &["spacetypes.cc"];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lib { pub name: &'static str, pub private: bool }
pub const LIBRARIES: &[Lib] = &[
    Lib { name: "bf::asset_system", private: true },
    Lib { name: "bf::blenkernel", private: true },
    Lib { name: "bf::blenlib", private: true },
    Lib { name: "bf::dna", private: true },
    Lib { name: "bf_editor_geometry", private: false },
    Lib { name: "bf_editor_space_action", private: false },
    Lib { name: "bf_editor_space_buttons", private: false },
    Lib { name: "bf_editor_space_clip", private: false },
    Lib { name: "bf_editor_space_console", private: false },
    Lib { name: "bf_editor_space_file", private: false },
    Lib { name: "bf_editor_space_graph", private: false },
    Lib { name: "bf_editor_space_image", private: false },
    Lib { name: "bf_editor_space_info", private: false },
    Lib { name: "bf_editor_space_nla", private: false },
    Lib { name: "bf_editor_space_node", private: false },
    Lib { name: "bf_editor_space_outliner", private: false },
    Lib { name: "bf_editor_space_project", private: false },
    Lib { name: "bf_editor_space_script", private: false },
    Lib { name: "bf_editor_space_sequencer", private: false },
    Lib { name: "bf_editor_space_spreadsheet", private: false },
    Lib { name: "bf_editor_space_statusbar", private: false },
    Lib { name: "bf_editor_space_text", private: false },
    Lib { name: "bf_editor_space_topbar", private: false },
    Lib { name: "bf_editor_space_userpref", private: false },
    Lib { name: "bf_editor_space_view3d", private: false },
    Lib { name: "bf::gpu", private: true },
    Lib { name: "bf::intern::guardedalloc", private: true },
    Lib { name: "bf::nodes", private: true },
    Lib { name: "bf::windowmanager", private: true },
];

/// Editor space libraries linked publicly (one per space type).
pub fn space_libraries() -> Vec<&'static str> {
    LIBRARIES.iter().map(|l| l.name)
        .filter(|n| n.starts_with("bf_editor_space_")).collect()
}

pub fn has_source(name: &str) -> bool { SOURCES.contains(&name) }
pub fn library(name: &str) -> Option<&'static Lib> { LIBRARIES.iter().find(|l| l.name == name) }
pub fn private_libraries() -> Vec<&'static str> {
    LIBRARIES.iter().filter(|l| l.private).map(|l| l.name).collect()
}
pub fn public_libraries() -> Vec<&'static str> {
    LIBRARIES.iter().filter(|l| !l.private).map(|l| l.name).collect()
}
/// blender_add_lib argument summary.
pub fn add_lib_summary() -> String {
    format!("{}: {} sources, {} include dirs, {} libraries",
            TARGET, SOURCES.len(), INCLUDE_DIRS.len(), LIBRARIES.len())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lists_consistent() {
        assert!(!SOURCES.is_empty());
        let mut names: Vec<_> = LIBRARIES.iter().map(|l| l.name).collect();
        names.sort_unstable(); names.dedup();
        assert_eq!(names.len(), LIBRARIES.len());
        assert_eq!(private_libraries().len() + public_libraries().len(), LIBRARIES.len());
        assert!(add_lib_summary().starts_with(TARGET));
    }
}
