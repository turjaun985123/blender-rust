//! Rust conversion of upstream Blender file `scripts/presets/keyconfig/Blender.py`.
//!
//! Keyconfig preset `Blender`: preference properties extracted in full; load sequence modelled over stand-ins.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/presets/keyconfig/Blender.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 384;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy keyconfig creation and keymap_data generation/exec omitted; preference definitions extracted in full with load-plan logic over stand-ins";

/// Keyconfig identifier (original file stem, as `IDNAME` in the preset).
pub const IDNAME: &str = "Blender";

/// Keymap-data module the preset loads its bindings from.
pub const KEYMAP_DATA_FILE: &str = "blender_default_data.py";

/// One preference property of the keyconfig (enum/bool/etc.), with its
/// full item list as declared in the original.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyconfigPreference {
    pub id: &'static str,
    pub property_type: &'static str,
    pub label: &'static str,
    /// Enum items: each is (identifier, label, description[, number]).
    pub items: &'static [&'static [&'static str]],
    pub default: &'static str,
}

/// Every preference property declared by the preset, in source order.
pub const PREFERENCES: &[KeyconfigPreference] = &[
    KeyconfigPreference { id: "select_mouse", property_type: "EnumProperty", label: "Select Mouse", items: &[&["LEFT", "Left", "Use left mouse button for selection. The standard behavior that works well for mouse, trackpad and tablet devices"], &["RIGHT", "Right", "Use right mouse button for selection, and left mouse button for actions. This works well primarily for keyboard and mouse devices"]], default: "" },
    KeyconfigPreference { id: "spacebar_action", property_type: "EnumProperty", label: "Spacebar Action", items: &[&["PLAY", "Play", "Toggle animation playback ('Shift-Space' for Tools or brush asset popup)", "1"], &["TOOL", "Tools", "Open the popup tool-bar or brush asset popup\nWhen holding 'Space' for the tool-bar popup:\n• Pressing the a tool shortcut switches to it immediately.\n• Dragging the cursor over a tool and releasing activates it (like a pie menu).\nFor Play use 'Shift-Space'", "0"], &["SEARCH", "Search", "Open the operator search popup", "2"]], default: "PLAY" },
    KeyconfigPreference { id: "tool_key_mode", property_type: "EnumProperty", label: "Tool Keys", items: &[&["IMMEDIATE", "Immediate", "Activate actions immediately"], &["TOOL", "Active Tool", "Activate the tool for editors that support tools"]], default: "IMMEDIATE" },
    KeyconfigPreference { id: "rmb_action", property_type: "EnumProperty", label: "Right Mouse Select Action", items: &[&["TWEAK", "Select & Tweak", "Right mouse always tweaks"], &["FALLBACK_TOOL", "Selection Tool", "Right mouse uses the selection tool"]], default: "" },
    KeyconfigPreference { id: "use_region_toggle_pie", property_type: "BoolProperty", label: "Region Toggle Pie", items: &[], default: "False" },
    KeyconfigPreference { id: "use_alt_click_leader", property_type: "BoolProperty", label: "Alt Click Tool Prompt", items: &[], default: "False" },
    KeyconfigPreference { id: "use_alt_tool", property_type: "BoolProperty", label: "Alt Tool Access", items: &[], default: "False" },
    KeyconfigPreference { id: "use_alt_cursor", property_type: "BoolProperty", label: "Alt Cursor Access", items: &[], default: "False" },
    KeyconfigPreference { id: "use_select_all_toggle", property_type: "BoolProperty", label: "Select All Toggles", items: &[], default: "False" },
    KeyconfigPreference { id: "gizmo_action", property_type: "EnumProperty", label: "Activate Gizmo", items: &[&["PRESS", "Press", "Press causes immediate activation, preventing click being passed to the tool"], &["DRAG", "Drag", "Drag allows click events to pass through to the tool, adding a small delay"]], default: "DRAG" },
    KeyconfigPreference { id: "use_v3d_tab_menu", property_type: "BoolProperty", label: "Tab for Pie Menu", items: &[], default: "False" },
    KeyconfigPreference { id: "use_v3d_shade_ex_pie", property_type: "BoolProperty", label: "Extra Shading Pie Menu Items", items: &[], default: "False" },
    KeyconfigPreference { id: "v3d_tilde_action", property_type: "EnumProperty", label: "Tilde Action", items: &[&["VIEW", "Navigate", "View operations (useful for keyboards without a numpad)", "0"], &["GIZMO", "Gizmos", "Control transform gizmos", "1"]], default: "VIEW" },
    KeyconfigPreference { id: "v3d_mmb_action", property_type: "EnumProperty", label: "MMB Action", items: &[&["ORBIT", "Orbit", "", "0"], &["PAN", "Pan", "", "1"]], default: "" },
    KeyconfigPreference { id: "v3d_alt_mmb_drag_action", property_type: "EnumProperty", label: "Alt-MMB Drag Action", items: &[&["RELATIVE", "Relative", "Set the view axis where each mouse direction maps to an axis relative to the current orientation", "0"], &["ABSOLUTE", "Absolute", "Set the view axis where each mouse direction always maps to the same axis", "1"]], default: "" },
    KeyconfigPreference { id: "use_pie_click_drag", property_type: "BoolProperty", label: "Pie Menu on Drag", items: &[], default: "False" },
    KeyconfigPreference { id: "use_file_single_click", property_type: "BoolProperty", label: "Open Folders on Single Click", items: &[], default: "False" },
    KeyconfigPreference { id: "use_alt_navigation", property_type: "BoolProperty", label: "Transform Navigation with Alt", items: &[], default: "True" },
];

/// Chosen preference values (stand-in for the bpy preferences object).
#[derive(Debug, Clone, PartialEq)]
pub struct KeyconfigParams {
    pub values: std::collections::HashMap<String, String>,
    pub use_mouse_emulate_3_button: bool,
    pub platform: String,
}

impl Default for KeyconfigParams {
    fn default() -> Self {
        let mut values = std::collections::HashMap::new();
        for pref in PREFERENCES {
            if !pref.default.is_empty() {
                values.insert(pref.id.to_string(), pref.default.to_string());
            } else if let Some(first) = pref.items.first() {
                if let Some(id) = first.first() {
                    values.insert(pref.id.to_string(), (*id).to_string());
                }
            }
        }
        KeyconfigParams { values, use_mouse_emulate_3_button: false, platform: String::new() }
    }
}

impl KeyconfigParams {
    /// Set a preference, validating enum choices against the item list.
    pub fn set(&mut self, id: &str, value: &str) -> Result<(), String> {
        match PREFERENCES.iter().find(|p| p.id == id) {
            Some(pref) if !pref.items.is_empty() => {
                if pref.items.iter().any(|item| item.first() == Some(&value)) {
                    self.values.insert(id.to_string(), value.to_string());
                    Ok(())
                } else {
                    Err(format!("invalid value {value} for preference {id}"))
                }
            }
            Some(_) => {
                self.values.insert(id.to_string(), value.to_string());
                Ok(())
            }
            None => Err(format!("unknown preference {id}")),
        }
    }
    pub fn get(&self, id: &str) -> Option<&str> {
        self.values.get(id).map(String::as_str)
    }
}

/// One step of the preset's `load()` sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadStep {
    CreateKeyconfig(&'static str),
    GenerateKeymaps(&'static str),
    /// macOS only: remap Ctrl bindings to the OS key.
    OskeyFromCtrlForMacos,
    InitFromData,
}

/// The `load()` sequence as data: create the keyconfig, generate its
/// keymaps from the data module (with the macOS Ctrl->Cmd remap on
/// darwin), then initialise the keyconfig from that data.
pub fn load_plan(platform: &str) -> Vec<LoadStep> {
    let mut steps = vec![
        LoadStep::CreateKeyconfig(IDNAME),
        LoadStep::GenerateKeymaps(KEYMAP_DATA_FILE),
    ];
    if platform == "darwin" {
        steps.push(LoadStep::OskeyFromCtrlForMacos);
    }
    steps.push(LoadStep::InitFromData);
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_plan_includes_macos_remap_only_on_darwin() {
        assert!(load_plan("darwin").contains(&LoadStep::OskeyFromCtrlForMacos));
        assert!(!load_plan("linux").contains(&LoadStep::OskeyFromCtrlForMacos));
        assert_eq!(load_plan("linux").first(), Some(&LoadStep::CreateKeyconfig(IDNAME)));
    }

    #[test]
    fn preference_defaults_and_validation() {
        let mut params = KeyconfigParams::default();
        for pref in PREFERENCES {
            if !pref.default.is_empty() {
                assert_eq!(params.get(pref.id), Some(pref.default));
            }
        }
        assert!(params.set("no_such_pref", "x").is_err());
    }
}
