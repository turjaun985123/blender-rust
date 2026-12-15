//! Animation editor build definition (mirrors `CMakeLists.txt`).
pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 96;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_editor_animation";
pub const INCLUDE_DIRS: &[&str] = &[
    "../asset",
    "../include",
    "../space_graph",
    "../../asset_system",
    "../../makesrna",
    // RNA_prototypes.hh is generated into the build tree.
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &[
    "anim_asset_ops.cc",
    "anim_channels_defines.cc",
    "anim_channels_edit.cc",
    "anim_convert.cc",
    "anim_deps.cc",
    "anim_draw.cc",
    "anim_filter.cc",
    "anim_filter_channel.cc",
    "anim_filter_collect.cc",
    "anim_filter_debug.cc",
    "anim_filter_draw.cc",
    "anim_filter_fake_context.cc",
    "anim_filter_grouping.cc",
    "anim_filter_iter.cc",
    "anim_filter_read_write.cc",
    "anim_filter_space_runtime.cc",
    "anim_filter_tree_view.cc",
    "anim_ipo_utils.cc",
    "anim_markers.cc",
    "anim_motion_paths.cc",
    "anim_ops.cc",
    "drivers.cc",
    "fmodifier_ui.cc",
    "keyframes_draw.cc",
    "keyframes_edit.cc",
    "keyframes_general.cc",
    "keyframes_keylist.cc",
    "keyframing.cc",
    "keyingsets.cc",
    "time_scrub_ui.cc",
    "transformable.cc",
    "world_space_copy.cc",
    "anim_filter_collect_intern.hh",
    "anim_intern.hh",
    "keyframes_general_intern.hh",
];
/// All linked PRIVATE.
pub const LIBRARIES: &[&str] = &[
    "bf::blenkernel",
    "bf::animrig",
    "bf::blenlib",
    "bf::blenloader",
    "bf::blentranslation",
    "bf::depsgraph",
    "bf::dna",
    "bf::extern::xxhash",
    "bf::gpu",
    "bf::intern::clog",
    "bf::intern::guardedalloc",
    "bf::nodes",
    "bf::sequencer",
    "bf::windowmanager",
];
/// `add_dependencies(bf_editor_animation bf_rna)` for RNA_prototypes.hh.
pub const DEPENDENCIES: &[&str] = &["bf_rna"];

pub const TEST_SUITE_NAME: &str = "editor_animation";
pub const TEST_SOURCES: &[&str] = &[
    "anim_draw_test.cc",
    "anim_filter_test.cc",
    "keyframes_general_test.cc",
    "keyframes_keylist_test.cc",
    "transformable_test.cc",
];
pub const TEST_INCLUDE_DIRS: &[&str] = &[];
pub const TEST_LIBRARIES: &[&str] = &[];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnimationBuildOptions {
    pub with_python: bool,
    pub with_gtests: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildDefinition {
    pub library: &'static str,
    pub sources: &'static [&'static str],
    pub include_dirs: &'static [&'static str],
    pub system_include_dirs: &'static [&'static str],
    pub libraries: &'static [&'static str],
    pub dependencies: &'static [&'static str],
    pub definitions: Vec<&'static str>,
}

/// The `blender_add_lib(bf_editor_animation …)` call, with the
/// `if(WITH_PYTHON) add_definitions(-DWITH_PYTHON)` guard resolved.
pub fn build_definition(options: AnimationBuildOptions) -> BuildDefinition {
    BuildDefinition {
        library: LIBRARY_NAME,
        sources: SOURCES,
        include_dirs: INCLUDE_DIRS,
        system_include_dirs: SYSTEM_INCLUDE_DIRS,
        libraries: LIBRARIES,
        dependencies: DEPENDENCIES,
        definitions: if options.with_python { vec!["WITH_PYTHON"] } else { Vec::new() },
    }
}

/// The `blender_add_test_suite_lib(editor_animation …)` call, present only
/// under `WITH_GTESTS`; its include/library lists extend the main ones
/// (`"${INC};${TEST_INC}"`, `"${LIB};${TEST_LIB}"`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestSuiteDefinition {
    pub suite: &'static str,
    pub sources: &'static [&'static str],
    pub include_dirs: Vec<&'static str>,
    pub system_include_dirs: &'static [&'static str],
    pub libraries: Vec<&'static str>,
}

pub fn test_suite_definition(options: AnimationBuildOptions) -> Option<TestSuiteDefinition> {
    if !options.with_gtests {
        return None;
    }
    let mut include_dirs = INCLUDE_DIRS.to_vec();
    include_dirs.extend_from_slice(TEST_INCLUDE_DIRS);
    let mut libraries = LIBRARIES.to_vec();
    libraries.extend_from_slice(TEST_LIBRARIES);
    Some(TestSuiteDefinition {
        suite: TEST_SUITE_NAME,
        sources: TEST_SOURCES,
        include_dirs,
        system_include_dirs: SYSTEM_INCLUDE_DIRS,
        libraries,
    })
}

pub fn source_is_compiled(path: &str) -> bool {
    SOURCES.contains(&path)
}
pub fn links_library(name: &str) -> bool {
    LIBRARIES.contains(&name)
}
/// Compiled translation units only (excludes the three internal headers).
pub fn translation_units() -> Vec<&'static str> {
    SOURCES.iter().copied().filter(|s| s.ends_with(".cc")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definition_matches_original() {
        assert_eq!(SOURCES.len(), 35);
        assert_eq!(translation_units().len(), 32);
        assert_eq!(LIBRARIES.len(), 14);
        assert_eq!(INCLUDE_DIRS.len(), 6);
        assert!(source_is_compiled("anim_asset_ops.cc"));
        assert!(source_is_compiled("anim_intern.hh"));
        assert!(!source_is_compiled("anim_draw_test.cc"));
        assert!(links_library("bf::animrig"));
        assert!(!links_library("bf::python"));
    }

    #[test]
    fn python_definition_is_conditional() {
        let off = build_definition(AnimationBuildOptions::default());
        assert!(off.definitions.is_empty());
        assert_eq!(off.dependencies, &["bf_rna"]);
        let on = build_definition(AnimationBuildOptions { with_python: true, with_gtests: false });
        assert_eq!(on.definitions, vec!["WITH_PYTHON"]);
    }

    #[test]
    fn test_suite_only_with_gtests_and_extends_lists() {
        assert!(test_suite_definition(AnimationBuildOptions::default()).is_none());
        let suite = test_suite_definition(AnimationBuildOptions {
            with_python: false,
            with_gtests: true,
        })
        .expect("suite under WITH_GTESTS");
        assert_eq!(suite.sources.len(), 5);
        assert_eq!(suite.include_dirs.len(), INCLUDE_DIRS.len());
        assert_eq!(suite.libraries.len(), LIBRARIES.len());
    }
}
