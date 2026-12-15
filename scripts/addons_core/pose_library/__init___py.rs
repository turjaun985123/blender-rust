//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy registration, context
//! access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/pose_library/__init__.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 56;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy registration/context/datablock mutation omitted (descriptors, poll and logic modelled over plain data)";

/// `bl_info` table.
pub const BL_INFO: &[(&str, &str)] = &[
    ("name", "Pose Library"),
    ("description", "Pose Library based on the asset system."),
    ("author", "Blender Foundation"),
    ("version", "(2, 0)"),
    ("blender", "(3, 0, 0)"),
    ("location", "Asset Browser -> Animations, and 3D Viewport -> Animation panel"),
    ("doc_url", "{BLENDER_MANUAL_URL}/animation/armatures/posing/editing/pose_library.html"),
    ("support", "OFFICIAL"),
    ("category", "Animation"),
];
/// Submodules imported (and reloaded when already loaded).
pub const SUBMODULES: &[&str] = &["gui", "keymaps", "operators"];
/// WindowManager pointer property added on register.
pub const PREVIOUS_ACTION_PROPERTY: &str = "poselib_previous_action";
pub const PREVIOUS_ACTION_TYPE: &str = "Action";

/// Register order: property, then operators, keymaps, gui.
pub fn register_steps() -> Vec<String> {
    let mut steps = vec![format!("WindowManager.{} = PointerProperty(type={})",
        PREVIOUS_ACTION_PROPERTY, PREVIOUS_ACTION_TYPE)];
    // operators, keymaps, gui — order of the upstream calls.
    steps.extend(["operators", "keymaps", "gui"].into_iter()
        .map(|m| format!("{}.register()", m)));
    steps
}

/// Unregister order: gui, keymaps, operators, then delete the
/// WindowManager property (missing attribute tolerated).
pub fn unregister_steps() -> Vec<String> {
    vec!["gui.unregister()".into(), "keymaps.unregister()".into(),
         "operators.unregister()".into(),
         format!("del WindowManager.{} (ignore AttributeError)",
            PREVIOUS_ACTION_PROPERTY)]
}

/// Reload decision: submodules reload when `operators` was already in
/// the module namespace at import time.
pub fn needs_reload(operators_already_loaded: bool) -> bool { operators_already_loaded }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn register_unregister_order() {
        assert_eq!(register_steps()[1], "operators.register()");
        assert_eq!(unregister_steps()[0], "gui.unregister()");
        assert_eq!(BL_INFO[0].1, "Pose Library");
    }
}
