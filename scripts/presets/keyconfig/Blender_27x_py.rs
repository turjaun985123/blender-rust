//! Rust conversion of upstream Blender file `scripts/presets/keyconfig/Blender_27x.py`.
//!
//! Keyconfig preset `Blender_27x`: preference properties extracted in full; load sequence modelled over stand-ins.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/presets/keyconfig/Blender_27x.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 106;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy keyconfig creation and keymap_data generation/exec omitted; preference definitions extracted in full with load-plan logic over stand-ins";

/// Keyconfig identifier (original file stem, as `IDNAME` in the preset).
pub const IDNAME: &str = "Blender_27x";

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
    KeyconfigPreference { id: "select_mouse", property_type: "EnumProperty", label: "Select Mouse", items: &[&["LEFT", "Left", "Use left mouse button for selection. The standard behavior that works well for mouse, trackpad and tablet devices"], &["RIGHT", "Right", "Use right mouse button for selection, and left mouse button for actions. This works well primarily for keyboard and mouse devices"]], default: "RIGHT" },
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
