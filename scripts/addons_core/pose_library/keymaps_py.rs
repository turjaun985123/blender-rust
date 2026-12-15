//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy registration, context
//! access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/pose_library/keymaps.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 29;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy registration/context/datablock mutation omitted (descriptors, poll and logic modelled over plain data)";

pub const KEYMAP_NAME: &str = "Asset Browser Main";
pub const KEYMAP_SPACE_TYPE: &str = "FILE_BROWSER";
/// The single keymap item: double-click applies the pose.
pub const KEYMAP_ITEMS: &[(&str, &str, &str)] = &[
    ("poselib.apply_pose_asset", "LEFTMOUSE", "DOUBLE_CLICK"),
];

/// Register plan; empty when the addon keyconfig is missing (Blender
/// running in the background).
pub fn register_steps(has_addon_keyconfig: bool) -> Vec<String> {
    if !has_addon_keyconfig { return Vec::new(); }
    let mut steps = vec![format!("keymaps.new(name='{}', space_type='{}')",
        KEYMAP_NAME, KEYMAP_SPACE_TYPE)];
    steps.extend(KEYMAP_ITEMS.iter().map(|(op, key, action)|
        format!("keymap_items.new('{}', '{}', '{}')", op, key, action)));
    steps
}

/// Unregister removes every registered item, then clears the list.
pub fn unregister_steps(registered_items: usize) -> Vec<String> {
    let mut steps: Vec<String> = (0..registered_items)
        .map(|_| "keymap_items.remove(kmi)".to_string()).collect();
    steps.push("addon_keymaps.clear()".into());
    steps
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn background_registers_nothing() {
        assert!(register_steps(false).is_empty());
        assert_eq!(register_steps(true).len(), 2);
    }
}
