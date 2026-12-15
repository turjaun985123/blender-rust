//! Rust conversion of upstream Blender tool `tools/utils_maintenance/blender_update_themes.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_maintenance/blender_update_themes.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 59;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy preset paths and _rna_xml theme read/write recorded as actions, not executed";

pub const PRESET_XML_MAP: &[(&str, &str)] = &[("preferences.themes[0]", "Theme")];
pub const DEFAULT_THEME_XML: &str = "<bpy>\n  <Theme>\n  </Theme>\n</bpy>\n";
pub const DEFAULT_THEME_FILE: &str = "Blender_Dark.xml";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// `rna_xml.xml_file_run` then `xml_file_write` for this theme file.
    UpdateTheme { filepath: String },
    WriteFile { path: String, contents: String },
    Print(String),
}

pub fn update(filepath: &str) -> Vec<Action> {
    vec![
        Action::Print(format!("Updating theme: {filepath:?}")),
        Action::UpdateTheme { filepath: filepath.to_string() },
    ]
}

pub fn update_default(filepath: &str) -> Action {
    Action::WriteFile { path: filepath.to_string(), contents: DEFAULT_THEME_XML.to_string() }
}

/// Plan over the `interface_theme` preset directories' listings.
pub fn plan(preset_dirs: &[(String, Vec<String>)]) -> Vec<Action> {
    let mut actions = Vec::new();
    for (dir, files) in preset_dirs {
        for file in files {
            if !file.ends_with(".xml") { continue; }
            let full = format!("{dir}/{file}");
            if file == DEFAULT_THEME_FILE { actions.push(update_default(&full)); }
            else { actions.extend(update(&full)); }
        }
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn plans() {
        let dirs = vec![("/presets".to_string(),
                         vec!["Blender_Dark.xml".into(), "Other.xml".into(), "readme.txt".into()])];
        let actions = plan(&dirs);
        assert_eq!(actions.len(), 3);
        assert!(matches!(&actions[0], Action::WriteFile { .. }));
    }
}
