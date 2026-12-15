//! View-layer CTest registration table ported from the CMake list.
//! Each enabled name becomes test `view_layer_<name>` running Blender in
//! background mode against `test_<name>.py` with the layers test directory.
pub const ORIGINAL_PATH: &str = "tests/python/view_layer/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 168;
pub const STATUS: &str = "written";

pub const TEST_SRC_DIR: &str = "${CMAKE_SOURCE_DIR}/tests/files";
pub const TEST_OUT_DIR: &str = "${CMAKE_BINARY_DIR}/tests";
/// Blender invocation shared by every view-layer test.
pub const TEST_BLENDER_ARGS: &[&str] = &[
    "--background", "--console-crash-handler", "--factory-startup",
    "--debug-memory", "--debug-exit-on-error",
    "--env-system-scripts", "${CMAKE_SOURCE_DIR}/scripts",
];
pub const ENABLED_TESTS: &[&str] = &[
    "active_collection",
    "background_set",
    "collection_new_sync",
    "collection_rename_a",
    "collection_rename_b",
    "evaluation_visibility_a",
    "evaluation_visibility_b",
    "evaluation_visibility_c",
    "evaluation_visibility_d",
    "evaluation_visibility_e",
    "evaluation_visibility_f",
    "evaluation_visibility_g",
    "evaluation_visibility_h",
    "evaluation_visibility_i",
    "evaluation_visibility_j",
    "evaluation_selectability_a",
    "evaluation_selectability_b",
    "evaluation_selectability_c",
    "evaluation_selectability_d",
    "evaluation_selectability_e",
    "evaluation_selectability_f",
    "group_a",
    "group_b",
    "group_c",
    "group_d",
    "group_e",
    "object_add_cylinder",
    "object_add_empty",
    "object_add_torus",
    "object_add_no_collection_cylinder",
    "object_add_no_collection_empty",
    "object_add_no_collection_torus",
    "object_copy",
    "object_delete_a",
    "object_delete_b",
    "object_link_a",
    "object_link_b",
    "object_link_c",
    "operator_context",
    "make_single_user",
    "move_above_below_scene_collection_a",
    "move_above_below_scene_collection_b",
    "move_above_below_scene_collection_c",
    "move_above_below_scene_collection_d",
    "move_above_below_scene_collection_e",
    "move_above_below_scene_collection_f",
    "move_above_below_scene_collection_g",
    "move_above_below_scene_collection_h",
    "move_above_below_scene_collection_i",
    "move_above_below_scene_collection_sync_a",
    "move_above_below_scene_collection_sync_b",
    "move_above_below_scene_collection_sync_c",
    "move_above_below_scene_collection_sync_d",
    "move_above_below_scene_collection_sync_e",
    "move_above_below_scene_collection_sync_f",
    "move_above_below_scene_collection_sync_g",
    "move_above_below_scene_collection_sync_h",
    "move_above_below_scene_collection_sync_i",
    "move_into_scene_collection_a",
    "move_into_scene_collection_b",
    "move_into_scene_collection_c",
    "move_into_scene_collection_d",
    "move_into_scene_collection_e",
    "move_into_scene_collection_f",
    "move_into_scene_collection_g",
    "move_into_scene_collection_h",
    "move_into_scene_collection_i",
    "move_into_scene_collection_j",
    "move_into_scene_collection_k",
    "move_into_scene_collection_l",
    "move_into_scene_collection_sync_a",
    "move_into_scene_collection_sync_b",
    "move_into_scene_collection_sync_c",
    "move_into_scene_collection_sync_d",
    "move_into_scene_collection_sync_e",
    "move_into_scene_collection_sync_f",
    "move_into_scene_collection_sync_g",
    "move_into_scene_collection_sync_h",
    "move_into_scene_collection_sync_i",
    "move_into_scene_collection_sync_j",
    "move_into_scene_collection_sync_k",
    "move_into_scene_collection_sync_l",
    "move_above_below_layer_collection_a",
    "move_above_below_layer_collection_b",
    "move_above_below_layer_collection_c",
    "move_above_below_layer_collection_d",
    "move_above_below_layer_collection_e",
    "move_above_below_layer_collection_f",
    "move_above_below_layer_collection_g",
    "move_above_below_layer_collection_h",
    "move_above_below_layer_collection_i",
    "move_above_below_layer_collection_j",
    "move_above_below_layer_collection_k",
    "move_above_below_layer_collection_l",
    "move_into_layer_collection_a",
    "move_into_layer_collection_b",
    "move_into_layer_collection_c",
    "move_into_layer_collection_d",
    "move_into_layer_collection_e",
    "move_into_layer_collection_f",
    "move_into_layer_collection_g",
    "move_into_layer_collection_h",
    "move_into_layer_collection_i",
    "move_into_layer_collection_j",
    "layer_linking",
    "layer_syncing",
    "scene_collection_delete",
    "scene_copy_a",
    "scene_copy_b",
    "scene_copy_c",
    "scene_copy_d",
    "scene_copy_e",
    "scene_copy_f",
    "scene_delete",
    "scene_objects",
    "scene_write_read",
    "view_layer_rename",
];

/// Commented out upstream (clay render-settings cases).
pub const DISABLED_TESTS: &[&str] = &[
    "evaluation_render_settings_a",
    "evaluation_render_settings_b",
    "evaluation_render_settings_c",
    "evaluation_render_settings_d",
    "evaluation_render_settings_e",
    "evaluation_render_settings_f",
    "evaluation_render_settings_g",
    "evaluation_render_settings_h",
    "evaluation_render_settings_i",
];

pub fn ctest_name(test_name: &str) -> String { format!("view_layer_{test_name}") }
pub fn test_command(test_name: &str, list_dir: &str, source_dir: &str) -> Vec<String> {
    let mut cmd: Vec<String> = TEST_BLENDER_ARGS.iter().map(|s| s.to_string()).collect();
    cmd.push("--python-expr".into());
    cmd.push(format!("import sys; sys.path.append('{list_dir}')"));
    cmd.push("--python-exit-code".into()); cmd.push("1".into());
    cmd.push("--python".into()); cmd.push(format!("{list_dir}/test_{test_name}.py"));
    cmd.push("--".into()); cmd.push(format!("--testdir=\"{source_dir}/tests/files/layers\""));
    cmd
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn registration_counts() {
        assert_eq!(ENABLED_TESTS.len(), 117);
        assert_eq!(DISABLED_TESTS.len(), 9);
        assert!(DISABLED_TESTS.iter().all(|n| n.starts_with("evaluation_render_settings_")));
        assert!(!ENABLED_TESTS.iter().any(|n| DISABLED_TESTS.contains(n)));
    }
    #[test] fn command_shape() {
        let cmd = test_command("active_collection", "/src/tests/python/view_layer", "/src");
        assert_eq!(ctest_name("active_collection"), "view_layer_active_collection");
        assert!(cmd.iter().any(|a| a.ends_with("test_active_collection.py")));
        assert!(cmd.iter().any(|a| a.contains("--testdir=") && a.contains("tests/files/layers")));
        assert!(cmd.windows(2).any(|w| w[0]=="--python-exit-code" && w[1]=="1"));
    }
    #[test] fn no_duplicate_tests() {
        let mut v = ENABLED_TESTS.to_vec(); v.sort(); v.dedup();
        assert_eq!(v.len(), ENABLED_TESTS.len());
    }
}
