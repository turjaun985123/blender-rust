//! Overlay modes test entry: build object-mode permutations and run them.
pub const ORIGINAL_PATH: &str = "tests/python/overlay/modes-gen.py";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written-partial: bpy workspace/object/space lookup modelled as named records";
#[derive(Clone, Debug, PartialEq)]
pub struct Entry { pub workspace: &'static str, pub screen: &'static str,
    pub area_index: usize, pub space_index: usize }
pub fn entry() -> Entry {
    // bpy.context.window.workspace = bpy.data.workspaces['Test']
    // ob = active object; space = screens["Default"].areas[0].spaces[0]
    Entry { workspace: "Test", screen: "Default", area_index: 0, space_index: 0 }
}
/// permutations = overlay_common.ob_modes_permutations(ob, space);
/// overlay_common.run_test(permutations)
pub fn permutation_keys() -> Vec<String> {
    // Mirrors overlay_common::ob_modes_permutations key shape.
    let mut keys = Vec::new();
    for mode in ["sculpt_overlays-off", "sculpt_overlays-on"] {
        keys.push(mode.to_string());
    }
    for mode in ["vertex-paint", "weight-paint", "texture-paint"] {
        for overlay in ["overlays-off", "overlays-on-face", "overlays-on-vertex"] {
            keys.push(format!("{mode}_{overlay}"));
        }
    }
    keys
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn entry_points_at_test_workspace() {
        let e = entry();
        assert_eq!(e.workspace, "Test");
        assert_eq!(e.screen, "Default");
        assert!(permutation_keys().contains(&"sculpt_overlays-on".to_string()));
    }
}
