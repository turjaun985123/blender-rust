//! Rust conversion of upstream Blender file `scripts/modules/bl_keymap_utils/platform_helpers.py`.
//!
//! Module API (2 functions, 0 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bl_keymap_utils/platform_helpers.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 55;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::HashMap;

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("__all__", "('keyconfig_data_oskey_from_ctrl', 'keyconfig_data_oskey_from_ctrl_for_macos')"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("keyconfig_data_oskey_from_ctrl", "keyconfig_data_src, filter_fn"),
    ("keyconfig_data_oskey_from_ctrl_for_macos", "keyconfig_data_src"),
];

/// One keymap item: operator idname, event properties, operator properties.
/// Event/property values are kept as rendered strings in this stand-in.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KeymapItem {
    pub operator: String,
    pub event: HashMap<String, String>,
    pub properties: Option<HashMap<String, String>>,
}

/// One keymap: name, parameters, and its items.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KeymapData {
    pub name: String,
    pub params: HashMap<String, String>,
    pub items: Vec<KeymapItem>,
}

fn truthy(v: Option<&String>) -> bool {
    matches!(v.map(String::as_str), Some("True") | Some("true") | Some("1"))
}

/// Duplicate every Ctrl binding as an OS-key (Cmd) binding, dropping the
/// Ctrl modifier from the duplicate, optionally filtered by `filter_fn`
/// over the event map. The original item is always kept as well.
pub fn keyconfig_data_oskey_from_ctrl(
    keyconfig_data_src: &[KeymapData],
    filter_fn: Option<&dyn Fn(&HashMap<String, String>) -> bool>,
) -> Vec<KeymapData> {
    let mut dst = Vec::with_capacity(keyconfig_data_src.len());
    for km in keyconfig_data_src {
        let mut items_dst: Vec<KeymapItem> = Vec::new();
        for item_src in &km.items {
            if item_src.event.contains_key("ctrl")
                && item_src.event.get("ctrl") != item_src.event.get("oskey")
                && filter_fn.map_or(true, |f| f(&item_src.event))
            {
                let mut event = item_src.event.clone();
                let ctrl = event.remove("ctrl").unwrap_or_default();
                event.insert("oskey".to_string(), ctrl);
                items_dst.push(KeymapItem {
                    operator: item_src.operator.clone(),
                    event,
                    properties: item_src.properties.clone(),
                });
            }
            items_dst.push(item_src.clone());
        }
        dst.push(KeymapData { name: km.name.clone(), params: km.params.clone(), items: items_dst });
    }
    dst
}

/// macOS variant: Cmd replaces Ctrl except for a small set of system
/// shortcuts (Ctrl-H/M/Space/W/`, Ctrl-Alt-Q, ...) that must stay Ctrl.
pub fn keyconfig_data_oskey_from_ctrl_for_macos(
    keyconfig_data_src: &[KeymapData],
) -> Vec<KeymapData> {
    let filter = |event: &HashMap<String, String>| -> bool {
        if truthy(event.get("ctrl")) {
            let event_type = event.get("type").map(String::as_str).unwrap_or("");
            // Ctrl-{Key} system shortcuts.
            if matches!(event_type, "H" | "M" | "SPACE" | "W" | "ACCENT_GRAVE" | "PERIOD" | "TAB")
                && !truthy(event.get("alt"))
                && !truthy(event.get("shift"))
            {
                return false;
            }
            // Ctrl-Alt-{Key} system shortcut.
            if event_type == "Q" && truthy(event.get("alt")) && !truthy(event.get("shift")) {
                return false;
            }
        }
        true
    };
    keyconfig_data_oskey_from_ctrl(keyconfig_data_src, Some(&filter))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(op: &str, pairs: &[(&str, &str)]) -> KeymapItem {
        KeymapItem {
            operator: op.to_string(),
            event: pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
            properties: None,
        }
    }

    #[test]
    fn ctrl_binding_is_duplicated_as_oskey() {
        let data = vec![KeymapData {
            name: "Window".to_string(),
            params: HashMap::new(),
            items: vec![item("wm.save", &[("type", "S"), ("ctrl", "True")])],
        }];
        let out = keyconfig_data_oskey_from_ctrl_for_macos(&data);
        assert_eq!(out[0].items.len(), 2);
        assert_eq!(out[0].items[0].event.get("oskey").map(String::as_str), Some("True"));
        assert!(!out[0].items[0].event.contains_key("ctrl"));
        assert_eq!(out[0].items[1].event.get("ctrl").map(String::as_str), Some("True"));
    }

    #[test]
    fn macos_system_shortcut_stays_ctrl() {
        let data = vec![KeymapData {
            name: "Window".to_string(),
            params: HashMap::new(),
            items: vec![item("wm.hide", &[("type", "H"), ("ctrl", "True")])],
        }];
        let out = keyconfig_data_oskey_from_ctrl_for_macos(&data);
        assert_eq!(out[0].items.len(), 1);
    }
}
