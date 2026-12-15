//! Editors top-level build definition (mirrors `CMakeLists.txt`).
//!
//! The original declares no library of its own: under `WITH_BLENDER` it
//! optionally defines `WITH_INPUT_NDOF` and recurses into every editor
//! subdirectory; `datafiles` is added unconditionally, outside that guard.
pub const ORIGINAL_PATH: &str = "source/blender/editors/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written";

/// Subdirectories added, in original order, when `WITH_BLENDER` is on.
/// Note `screen` comes last, after `uvedit`, not in alphabetical position.
pub const BLENDER_SUBDIRECTORIES: &[&str] = &[
    "animation", "armature", "asset", "curve", "curves", "geometry",
    "gizmo_library", "gpencil_legacy", "grease_pencil", "id_management",
    "interface", "io", "lattice", "mask", "mesh", "metaball", "object",
    "physics", "pointcloud", "render", "scene", "sculpt_paint", "sound",
    "space_action", "space_api", "space_buttons", "space_clip",
    "space_console", "space_file", "space_graph", "space_image",
    "space_info", "space_nla", "space_node", "space_outliner",
    "space_project", "space_script", "space_sequencer", "space_spreadsheet",
    "space_statusbar", "space_text", "space_topbar", "space_userpref",
    "space_view3d", "transform", "undo", "util", "uvedit", "screen",
];

/// Added regardless of `WITH_BLENDER` (the call sits after the `endif()`).
pub const ALWAYS_SUBDIRECTORIES: &[&str] = &["datafiles"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EditorsBuildOptions {
    pub with_blender: bool,
    pub with_input_ndof: bool,
}

/// Resolved effect of configuring this directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorsBuildPlan {
    pub subdirectories: Vec<&'static str>,
    pub definitions: Vec<&'static str>,
}

/// `if(WITH_BLENDER) [if(WITH_INPUT_NDOF) -DWITH_INPUT_NDOF] add_subdirectory…`
/// followed by the unconditional `add_subdirectory(datafiles)`.
pub fn build_plan(options: EditorsBuildOptions) -> EditorsBuildPlan {
    let mut subdirectories = Vec::new();
    let mut definitions = Vec::new();
    if options.with_blender {
        if options.with_input_ndof {
            definitions.push("WITH_INPUT_NDOF");
        }
        subdirectories.extend_from_slice(BLENDER_SUBDIRECTORIES);
    }
    subdirectories.extend_from_slice(ALWAYS_SUBDIRECTORIES);
    EditorsBuildPlan { subdirectories, definitions }
}

pub fn is_editor_subdirectory(name: &str, options: EditorsBuildOptions) -> bool {
    build_plan(options).subdirectories.contains(&name)
}

/// Space editors are the `space_*` entries; everything else under
/// `WITH_BLENDER` is a functional editor module.
pub fn space_subdirectories() -> Vec<&'static str> {
    BLENDER_SUBDIRECTORIES
        .iter()
        .copied()
        .filter(|name| name.starts_with("space_"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blender_on_adds_everything_in_order() {
        let plan = build_plan(EditorsBuildOptions { with_blender: true, with_input_ndof: false });
        assert_eq!(plan.subdirectories.len(), BLENDER_SUBDIRECTORIES.len() + 1);
        assert_eq!(plan.subdirectories.first(), Some(&"animation"));
        // `screen` is the last guarded entry, `datafiles` trails it.
        assert_eq!(plan.subdirectories[BLENDER_SUBDIRECTORIES.len() - 1], "screen");
        assert_eq!(plan.subdirectories.last(), Some(&"datafiles"));
        assert!(plan.definitions.is_empty());
    }

    #[test]
    fn blender_off_keeps_only_datafiles_and_no_definition() {
        // The NDOF definition is nested inside WITH_BLENDER, so it must not
        // leak when Blender itself is off.
        let plan = build_plan(EditorsBuildOptions { with_blender: false, with_input_ndof: true });
        assert_eq!(plan.subdirectories, vec!["datafiles"]);
        assert!(plan.definitions.is_empty());
    }

    #[test]
    fn ndof_definition_only_with_both_flags() {
        let plan = build_plan(EditorsBuildOptions { with_blender: true, with_input_ndof: true });
        assert_eq!(plan.definitions, vec!["WITH_INPUT_NDOF"]);
    }

    #[test]
    fn spaces_are_the_space_prefixed_subset() {
        let spaces = space_subdirectories();
        assert_eq!(spaces.len(), 21);
        assert!(spaces.contains(&"space_view3d"));
        assert!(!spaces.contains(&"animation"));
        assert!(is_editor_subdirectory(
            "datafiles",
            EditorsBuildOptions::default()
        ));
        assert!(!is_editor_subdirectory(
            "animation",
            EditorsBuildOptions::default()
        ));
    }
}
