//! Curve editor build definition (mirrors `CMakeLists.txt`).
pub const ORIGINAL_PATH: &str = "source/blender/editors/curve/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 51;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_editor_curve";
pub const INCLUDE_DIRS: &[&str] = &[
    "../include",
    "../../makesrna",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna", // RNA_prototypes.hh
];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &[
    "curve_ops.cc", "editcurve.cc", "editcurve_add.cc", "editcurve_paint.cc",
    "editcurve_pen.cc", "editcurve_query.cc", "editcurve_select.cc",
    "editcurve_undo.cc", "editfont.cc", "editfont_undo.cc", "curve_intern.hh",
];
/// All linked PRIVATE.
pub const LIBRARIES: &[&str] = &[
    "bf::blenkernel", "bf::animrig", "bf::blenlib", "bf::blentranslation",
    "bf::depsgraph", "bf::dna", "bf::extern::curve_fit_nd", "bf::gpu",
    "bf::intern::clog", "bf::intern::guardedalloc", "bf::windowmanager",
];
/// `add_dependencies(bf_editor_curve bf_rna)` for RNA_prototypes.hh.
pub const DEPENDENCIES: &[&str] = &["bf_rna"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuildDefinition {
    pub library: &'static str,
    pub sources: &'static [&'static str],
    pub include_dirs: &'static [&'static str],
    pub system_include_dirs: &'static [&'static str],
    pub libraries: &'static [&'static str],
    pub dependencies: &'static [&'static str],
    pub definitions: &'static [&'static str],
}
const NO_DEFINITIONS: &[&str] = &[];
const IME_DEFINITIONS: &[&str] = &["WITH_INPUT_IME"];

/// `if(WITH_INPUT_IME) add_definitions(-DWITH_INPUT_IME) endif()`.
pub const fn build_definition(with_input_ime: bool) -> BuildDefinition {
    BuildDefinition {
        library: LIBRARY_NAME, sources: SOURCES, include_dirs: INCLUDE_DIRS,
        system_include_dirs: SYSTEM_INCLUDE_DIRS, libraries: LIBRARIES,
        dependencies: DEPENDENCIES,
        definitions: if with_input_ime { IME_DEFINITIONS } else { NO_DEFINITIONS },
    }
}
pub fn source_is_compiled(path: &str) -> bool { SOURCES.contains(&path) }
pub fn links_library(name: &str) -> bool { LIBRARIES.contains(&name) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn definition_matches_original() {
        assert_eq!(SOURCES.len(), 11);
        assert_eq!(LIBRARIES.len(), 11);
        assert!(source_is_compiled("curve_intern.hh"));
        assert!(!source_is_compiled("editcurve_pen.hh"));
        assert!(links_library("bf::extern::curve_fit_nd"));
        assert_eq!(build_definition(false).definitions.len(), 0);
        assert_eq!(build_definition(true).definitions, &["WITH_INPUT_IME"]);
        assert_eq!(build_definition(true).dependencies, &["bf_rna"]);
    }
}
