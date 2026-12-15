//! Configuration for the mypy runner: paths to type-check with per-path args/env, and exclusions.
//!
//! Converted from upstream Blender `tools/check_source/check_mypy_config.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_source/check_mypy_config.py";
pub const ORIGINAL_LINES: u32 = 106;
pub const STATUS: &str = "written";

/// `(path, extra args, extra env)` entries, source-relative; the
/// runner joins them onto the source dir. Most `tests/python` scripts
/// use `bpy` heavily, so checked scripts are listed explicitly.
pub const PATHS: &[(&str, &[&str], &[(&str, &str)])] = &[
    ("build_files/cmake/", &[], &[("MYPYPATH", "modules")]),
    ("build_files/utils/", &[], &[("MYPYPATH", "modules")]),
    ("doc/manpage/blender.1.py", &[], &[]),
    ("release/datafiles/", &[], &[]),
    ("release/release_notes/", &[], &[]),
    ("scripts/modules/_bpy_internal/extensions/junction_module.py", &[], &[]),
    ("scripts/modules/_bpy_internal/extensions/wheel_manager.py", &[], &[]),
    ("scripts/modules/_bpy_internal/platform/freedesktop.py", &[], &[]),
    ("source/blender/nodes/intern/discover_nodes.py", &[], &[]),
    ("tests/python/bl_keymap_validate.py", &[], &[]),
    ("tests/python/bl_pyapi_bpy_app_tempdir.py", &[], &[]),
    ("tests/utils/blender_headless.py", &[], &[]),
    ("tools/check_blender_release/", &[], &[]),
    ("tools/check_docs/", &[], &[]),
    ("tools/check_source/", &[], &[("MYPYPATH", "modules")]),
    ("tools/check_source/check_unused_defines.py", &[], &[("MYPYPATH", "../utils_maintenance/modules")]),
    ("tools/check_source/static_check_size_comments.py", &[], &[("MYPYPATH", "../utils_maintenance/modules")]),
    ("tools/config/", &[], &[]),
    ("tools/triage/", &[], &[]),
    ("tools/utils/", &[], &[]),
    ("tools/utils_api/", &[], &[]),
    ("tools/utils_build/", &[], &[]),
    ("tools/utils_doc/", &[], &[]),
    ("tools/utils_ide/", &[], &[]),
    ("tools/utils_maintenance/", &[], &[("MYPYPATH", "modules")]),
];

/// Files excluded even when a listed directory contains them, source-relative.
pub const PATHS_EXCLUDE: &[&str] = &[
    "doc/manpage/blender.1.py",
    "scripts/modules/_bpy_internal/extensions/junction_module.py",
    "scripts/modules/_bpy_internal/extensions/wheel_manager.py",
    "scripts/modules/_bpy_internal/platform/freedesktop.py",
    "source/blender/nodes/intern/discover_nodes.py",
    "tests/python/bl_keymap_validate.py",
    "tests/python/bl_pyapi_bpy_app_tempdir.py",
    "tests/utils/blender_headless.py",
    "tools/check_source/check_unused_defines.py",
    "tools/check_source/static_check_size_comments.py",
    "release/datafiles/blender_icons_geom.py",
    "tests/utils/bl_run_operators.py",
    "tests/utils/bl_run_operators_event_simulate.py",
    "tools/check_blender_release/check_module_enabled.py",
    "tools/check_blender_release/check_module_numpy.py",
    "tools/check_blender_release/check_module_requests.py",
    "tools/check_blender_release/check_release.py",
    "tools/check_blender_release/check_static_binaries.py",
    "tools/check_blender_release/check_utils.py",
    "tools/check_blender_release/scripts/modules_enabled.py",
    "tools/check_blender_release/scripts/requests_basic_access.py",
    "tools/check_blender_release/scripts/requests_import.py",
    "tools/check_source/check_descriptions.py",
    "tools/check_source/clang_array_check.py",
    "tools/utils/blend2json.py",
    "tools/utils/blender_keyconfig_export_permutations.py",
    "tools/utils/blender_merge_format_changes.py",
    "tools/utils/blender_theme_as_c.py",
    "tools/utils/cycles_timeit.py",
    "tools/utils/gdb_struct_repr_c99.py",
    "tools/utils/git_log_review_commits.py",
    "tools/utils/git_log_review_commits_advanced.py",
    "tools/utils/make_cursor_gui.py",
    "tools/utils/make_gl_stipple_from_xpm.py",
    "tools/utils/make_shape_2d_from_blend.py",
    "tools/utils_api/bpy_introspect_ui.py",
    "tools/utils_doc/code_layout_diagram.py",
    "tools/utils_doc/rna_manual_reference_updater.py",
    "tools/utils_ide/qtcreator/externaltools/qtc_assembler_preview.py",
    "tools/utils_ide/qtcreator/externaltools/qtc_blender_diffusion.py",
    "tools/utils_ide/qtcreator/externaltools/qtc_cpp_to_c_comments.py",
    "tools/utils_ide/qtcreator/externaltools/qtc_doxy_file.py",
    "tools/utils_ide/qtcreator/externaltools/qtc_project_update.py",
    "tools/utils_ide/qtcreator/externaltools/qtc_sort_paths.py",
    "tools/utils_maintenance/blender_menu_search_coverage.py",
    "tools/utils_maintenance/blender_update_themes.py",
];

pub const SOURCE_DIR_REL: &str = "../..";

pub fn is_excluded(source_relative: &str) -> bool {
    PATHS_EXCLUDE.contains(&source_relative)
}

pub fn explicitly_listed(source_relative: &str) -> bool {
    PATHS.iter().any(|(p, _, _)| *p == source_relative)
}

/// Validation upstream runs at import: every listed/excluded path must
/// exist under the source dir. Returns the missing ones with the
/// upstream message prefix.
pub fn validate(exists: impl Fn(&str) -> bool) -> Vec<String> {
    let mut problems = Vec::new();
    for (p, _, _) in PATHS {
        if !exists(p) {
            problems.push(format!("PATH: {p} doesn't exist"));
        }
    }
    for p in PATHS_EXCLUDE {
        if !exists(p) {
            problems.push(format!("PATHS_EXCLUDE: {p} doesn't exist"));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables() {
        assert!(explicitly_listed("tools/check_source/"));
        assert!(is_excluded("tools/check_source/check_descriptions.py"));
        assert!(validate(|_| true).is_empty());
        assert_eq!(validate(|_| false).len(), PATHS.len() + PATHS_EXCLUDE.len());
    }
}
