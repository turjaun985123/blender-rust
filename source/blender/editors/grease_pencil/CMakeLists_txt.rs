//! Build definition for `bf_editor_grease_pencil`: include dirs,
//! source list, link libraries, the `bf_rna` dependency (for
//! RNA_prototypes.hh) and the optional gtest suite. Tables plus the
//! test-suite gating logic are real; CMake execution is out of scope.

pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 81;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_editor_grease_pencil";
pub const TEST_SUITE_NAME: &str = "editor_grease_pencil";
/// `add_dependencies(bf_editor_grease_pencil bf_rna)`.
pub const DEPENDS_ON: &[&str] = &["bf_rna"];

pub const INC: &[&str] = &[
    "../include",
    "../../makesrna",
    "../curves",
    "../../../../extern/curve_fit_nd",
    "../sculpt_paint",
    "../../modifiers/intern/lineart",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];

pub const INC_SYS: &[&str] = &[];

pub const SRC: &[&str] = &[
    "intern/grease_pencil_add.cc",
    "intern/grease_pencil_bake_animation.cc",
    "intern/grease_pencil_boolean.cc",
    "intern/grease_pencil_carver.cc",
    "intern/grease_pencil_edit.cc",
    "intern/grease_pencil_frames.cc",
    "intern/grease_pencil_geom.cc",
    "intern/grease_pencil_image_render.cc",
    "intern/grease_pencil_join_selection.cc",
    "intern/grease_pencil_layers.cc",
    "intern/grease_pencil_lineart.cc",
    "intern/grease_pencil_material.cc",
    "intern/grease_pencil_merge.cc",
    "intern/grease_pencil_modes.cc",
    "intern/grease_pencil_ops.cc",
    "intern/grease_pencil_pen.cc",
    "intern/grease_pencil_primitive.cc",
    "intern/grease_pencil_randomize.cc",
    "intern/grease_pencil_segments_geom.cc",
    "intern/grease_pencil_select.cc",
    "intern/grease_pencil_trim.cc",
    "intern/grease_pencil_undo.cc",
    "intern/grease_pencil_utils.cc",
    "intern/grease_pencil_vertex_paint.cc",
    "intern/grease_pencil_weight_paint.cc",
    "intern/grease_pencil_segments_intern.hh",
];

pub const LIB: &[&str] = &[
    "PRIVATE bf::blenkernel",
    "PRIVATE bf::animrig",
    "PRIVATE bf::blenlib",
    "PRIVATE bf::blentranslation",
    "PRIVATE bf::bmesh",
    "PRIVATE bf::depsgraph",
    "PRIVATE bf::dna",
    "PRIVATE bf::functions",
    "PRIVATE bf::geometry",
    "PRIVATE bf::gpu",
    "PRIVATE bf::imbuf",
    "PRIVATE bf::intern::guardedalloc",
    "PRIVATE bf::intern::clog",
    "PRIVATE bf::windowmanager",
    "PRIVATE bf::extern::curve_fit_nd",
];

pub const TEST_SRC: &[&str] = &[
    "tests/grease_pencil_merge_test.cc",
    "tests/grease_pencil_trim_test.cc",
    "tests/grease_pencil_boolean_test.cc",
];
pub const TEST_INC: &[&str] = &[];
pub const TEST_LIB: &[&str] = &[];

/// Build options the file reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub with_gtests: bool,
}

/// What the file declares for a given option set, in declaration order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Declaration {
    AddLibrary { name: &'static str, sources: usize },
    AddDependency { target: &'static str, depends_on: &'static str },
    AddTestSuite { name: &'static str, sources: usize },
}

pub fn declarations(options: BuildOptions) -> Vec<Declaration> {
    let mut out = vec![
        Declaration::AddLibrary {
            name: LIBRARY_NAME,
            sources: SRC.len(),
        },
        Declaration::AddDependency {
            target: LIBRARY_NAME,
            depends_on: "bf_rna",
        },
    ];
    if options.with_gtests {
        out.push(Declaration::AddTestSuite {
            name: TEST_SUITE_NAME,
            sources: TEST_SRC.len(),
        });
    }
    out
}

/// Include dirs for the test suite: `${INC};${TEST_INC}`.
pub fn test_include_dirs() -> Vec<&'static str> {
    INC.iter().chain(TEST_INC.iter()).copied().collect()
}

/// Link libraries for the test suite: `${LIB};${TEST_LIB}`.
pub fn test_link_libraries() -> Vec<&'static str> {
    LIB.iter().chain(TEST_LIB.iter()).copied().collect()
}

pub fn is_source(path: &str) -> bool {
    SRC.contains(&path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_and_gating() {
        assert_eq!(SRC.len(), 26);
        assert_eq!(LIB.len(), 15);
        assert_eq!(INC.len(), 7);
        assert!(is_source("intern/grease_pencil_edit.cc"));
        assert!(!is_source("intern/grease_pencil_edit.hh"));
        assert_eq!(declarations(BuildOptions { with_gtests: false }).len(), 2);
        let with_tests = declarations(BuildOptions { with_gtests: true });
        assert_eq!(with_tests.len(), 3);
        assert_eq!(
            with_tests[2],
            Declaration::AddTestSuite { name: "editor_grease_pencil", sources: 3 }
        );
        assert_eq!(test_include_dirs().len(), INC.len());
        assert_eq!(test_link_libraries().len(), LIB.len());
    }
}
