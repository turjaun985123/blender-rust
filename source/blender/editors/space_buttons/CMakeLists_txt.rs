//! Build definition for `bf_editor_space_buttons`.
//! Original: `source/blender/editors/space_buttons/CMakeLists.txt` (51 lines).
//! STATUS: written — include/source/library lists modelled as data with
//! lookup helpers; omitted: actual CMake execution.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_buttons/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 51;
pub const STATUS: &str = "written";
pub const TARGET: &str = "bf_editor_space_buttons";
pub const INCLUDE_DIRS: &[&str] = &["../include", "../../makesrna", "${CMAKE_BINARY_DIR}/source/blender/makesrna"];
pub const INCLUDE_DIRS_SYS: &[&str] = &[];
pub const SOURCES: &[&str] = &["buttons_context.cc", "buttons_ops.cc", "buttons_texture.cc", "space_buttons.cc", "buttons_intern.hh"];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lib { pub name: &'static str, pub private: bool }
pub const LIBRARIES: &[Lib] = &[
    Lib { name: "bf::blenkernel", private: true },
    Lib { name: "bf::blenlib", private: true },
    Lib { name: "bf::blenloader", private: true },
    Lib { name: "bf::blentranslation", private: true },
    Lib { name: "bf::bmesh", private: true },
    Lib { name: "bf::dna", private: true },
    Lib { name: "bf::gpu", private: true },
    Lib { name: "bf::intern::guardedalloc", private: true },
    Lib { name: "bf::nodes", private: true },
    Lib { name: "bf::windowmanager", private: true },
    Lib { name: "bf::sequencer", private: true },
];

/// Conditional compile definitions from build options.
pub fn compile_definitions(with_freestyle: bool, with_experimental: bool) -> Vec<&'static str> {
    let mut defs = Vec::new();
    if with_freestyle { defs.push("WITH_FREESTYLE"); }
    if with_experimental { defs.push("WITH_SIMULATION_DATABLOCK"); }
    defs
}
/// add_dependencies: RNA prototypes / DNA type offsets must be generated first.
pub const BUILD_DEPENDENCIES: &[&str] = &["bf_rna"];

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
