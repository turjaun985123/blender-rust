//! Rust conversion of upstream Blender file `scripts/modules/bl_keymap_utils/keymap_from_toolbar.py`.
//! Dynamically create the popup-toolbar keymap for accelerator access.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bl_keymap_utils/keymap_from_toolbar.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 408;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy context/window-manager keyconfigs and bl_ui ToolSelectPanelHelper omitted (tools and find_item_from_operator are caller stand-ins); toolbar keymap generation passes implemented";

pub const ALL: &[&str] = &["generate"];

use std::collections::{HashMap, HashSet};

pub const WM_TOOL_SET_BY_ID: &str = "wm.tool_set_by_id";
pub const WM_TOOL_SET_BY_ID_HOLD: &str = "wm.tool_set_by_id_hold";
pub const TAP_RESET_TOOL: &str = "builtin.cursor";
pub const KM_NAME_DEFAULT: &str = "Toolbar Popup";

/// Modifier keywords of a keymap item (non-default only).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct ModifierKeywords {
    pub any: bool, pub shift: bool, pub ctrl: bool, pub alt: bool,
    pub oskey: bool, pub hyper: bool, pub key_modifier: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FoundItem {
    pub idname: String,
    pub type_: String,
    pub modifiers: ModifierKeywords,
    pub key_modifier: String,
}

pub fn modifier_keywords_from_item(kmi: &FoundItem) -> Vec<(&'static str, String)> {
    let m = &kmi.modifiers;
    let mut kw = Vec::new();
    for (attr, val) in [("any", m.any), ("shift", m.shift), ("ctrl", m.ctrl),
                        ("alt", m.alt), ("oskey", m.oskey), ("hyper", m.hyper)] {
        if val { kw.push((attr, "True".to_string())); }
    }
    if !m.key_modifier.is_empty() && m.key_modifier != "NONE" {
        kw.push(("key_modifier", m.key_modifier.clone()));
    }
    kw
}

/// `dict_as_tuple`: sorted key/value pairs as a hashable tuple stand-in.
pub fn dict_as_tuple(d: &HashMap<String, String>) -> Vec<(String, String)> {
    let mut items: Vec<_> = d.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    items.sort();
    items
}

fn args_tuple(type_: &str, kw: &[(&str, String)]) -> Vec<(String, String)> {
    let mut d: HashMap<String, String> = kw.iter()
        .map(|(k, v)| (k.to_string(), v.clone())).collect();
    d.insert("type".into(), type_.into());
    dict_as_tuple(&d)
}

/// Tool stand-in (`ToolSelectPanelHelper` flattened tool item).
#[derive(Debug, Clone, Default)]
pub struct ToolItem {
    pub idname: String,
    pub label: String,
    pub operator: Option<String>,
    pub keymap: Option<(String, Option<FoundItem>)>, // (km name, first item)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedItem {
    pub idname: String,
    pub type_: String,
    pub value: String,
    pub modifiers: Vec<(String, String)>,
    pub tool_name: Option<String>,
    pub skip_depressed: bool,
}

#[derive(Debug, Clone, Default)]
pub struct GeneratedKeyMap {
    pub name: String,
    pub space_type: String,
    pub region_type: String,
    pub items: Vec<GeneratedItem>,
}

/// Inputs standing in for context/keyconfigs.
pub struct ToolbarInputs {
    pub tools: Vec<Option<ToolItem>>,
    /// Existing "Toolbar Popup" user items: `(idname, tool name, item)`.
    pub existing_popup_items: Vec<(String, Option<String>, FoundItem)>,
    pub toolbar_item: Option<FoundItem>, // wm.toolbar binding
    pub use_fallback_keys: bool,
    pub use_reset: bool,
    pub log: Vec<String>,
}

/// `find_item_from_operator` stand-in:
/// `(idname, properties_name, include_keyboard) -> Option<FoundItem>`.
pub type FindItem<'a> = &'a mut dyn FnMut(&str, Option<&str>, bool) -> Option<FoundItem>;

struct ItemContainer {
    tool: ToolItem,
    found: Option<FoundItem>,
    generated: Option<usize>, // index into keymap items
}

pub fn generate(inputs: &mut ToolbarInputs, find_item: FindItem) -> GeneratedKeyMap {
    let mut keymap = GeneratedKeyMap {
        name: format!("{KM_NAME_DEFAULT} <temp>"),
        space_type: "EMPTY".into(), region_type: "TEMPORARY".into(), items: Vec::new(),
    };
    let mut items_all: Vec<ItemContainer> = inputs.tools.iter().flatten()
        .map(|t| ItemContainer { tool: t.clone(), found: None, generated: None }).collect();
    let items_all_id: HashSet<String> =
        items_all.iter().map(|c| c.tool.idname.clone()).collect();

    let mut use_tap_reset = inputs.use_reset;
    if !items_all_id.contains(TAP_RESET_TOOL) { use_tap_reset = false; }
    let use_release_confirm = inputs.use_reset;
    let use_auto_keymap_alpha = false;
    let use_auto_keymap_num = inputs.use_fallback_keys;

    // Copy existing popup items, skipping tools not shown; hold -> set.
    for (idname, tool_name, item) in &inputs.existing_popup_items {
        if (idname == WM_TOOL_SET_BY_ID || idname == WM_TOOL_SET_BY_ID_HOLD)
            && !tool_name.as_ref().map(|n| items_all_id.contains(n)).unwrap_or(false) {
            continue;
        }
        let mut gen = GeneratedItem {
            idname: idname.clone(), type_: item.type_.clone(), value: "PRESS".into(),
            modifiers: modifier_keywords_from_item(item).into_iter()
                .map(|(k, v)| (k.to_string(), v)).collect(),
            tool_name: tool_name.clone(), skip_depressed: false,
        };
        if idname == WM_TOOL_SET_BY_ID_HOLD {
            gen.idname = WM_TOOL_SET_BY_ID.into();
        }
        keymap.items.push(gen);
    }

    let mut kmi_unique_args: HashSet<Vec<(String, String)>> = HashSet::new();
    let mut kmi_unique_or_pass = |args: Vec<(String, String)>,
                                  set: &mut HashSet<Vec<(String, String)>>| -> bool {
        let before = set.len();
        set.insert(args);
        before != set.len()
    };

    // Tap-reset / release-confirm toolbar binding.
    let mut kmi_toolbar_type: Option<String> = None;
    let mut kmi_toolbar_args: Vec<(String, String)> = Vec::new();
    let mut kmi_toolbar_args_type_only: Vec<(String, String)> = Vec::new();
    if use_release_confirm || use_tap_reset {
        if let Some(toolbar) = &inputs.toolbar_item {
            kmi_toolbar_type = Some(toolbar.type_.clone());
            if use_tap_reset {
                kmi_toolbar_args_type_only =
                    vec![("type".into(), toolbar.type_.clone())];
                kmi_toolbar_args = args_tuple(&toolbar.type_,
                    &modifier_keywords_from_item(toolbar));
            }
        } else {
            use_tap_reset = false;
        }
    }
    if use_tap_reset {
        if find_item(WM_TOOL_SET_BY_ID, Some(TAP_RESET_TOOL), true).is_some() {
            use_tap_reset = false;
        }
    }
    if use_tap_reset {
        use_tap_reset = kmi_unique_or_pass(kmi_toolbar_args.clone(), &mut kmi_unique_args);
    }
    if use_tap_reset {
        items_all.retain(|c| c.tool.idname != TAP_RESET_TOOL);
    }

    // Direct tool assignment & brushes.
    for container in &mut items_all {
        let mut found = None;
        for idname in [WM_TOOL_SET_BY_ID, WM_TOOL_SET_BY_ID_HOLD] {
            found = find_item(idname, Some(&container.tool.idname), true);
            if found.is_some() { break; }
        }
        if found.is_none() {
            if let Some(operator) = &container.tool.operator {
                found = find_item(operator, None, true);
            } else if let Some((km_name, first)) = &container.tool.keymap {
                match first {
                    None => {
                        inputs.log.push(format!("Keymap {km_name:?} not found for tool {}",
                            container.tool.idname));
                    }
                    Some(first) => {
                        found = find_item(&first.idname, None, true);
                        if found.is_none() {
                            found = find_item(&first.idname, None, false);
                            if let Some(f) = &found {
                                if f.key_modifier == "NONE" { found = None; }
                            }
                        }
                    }
                }
            }
        }
        container.found = found;
    }

    let mut add_tool_item = |keymap: &mut GeneratedKeyMap, type_: &str,
                             kw: &[(&str, String)], tool: &str| -> usize {
        keymap.items.push(GeneratedItem {
            idname: WM_TOOL_SET_BY_ID.into(), type_: type_.into(), value: "PRESS".into(),
            modifiers: kw.iter().map(|(k, v)| (k.to_string(), v.clone())).collect(),
            tool_name: Some(tool.into()), skip_depressed: false,
        });
        keymap.items.len() - 1
    };

    // Single key access.
    for container in &mut items_all {
        let Some(found) = &container.found else { continue };
        if found.type_.len() == 1
            || found.idname == WM_TOOL_SET_BY_ID || found.idname == WM_TOOL_SET_BY_ID_HOLD {
            let kw = modifier_keywords_from_item(found);
            if kmi_unique_or_pass(args_tuple(&found.type_, &kw), &mut kmi_unique_args) {
                let idx = add_tool_item(&mut keymap, &found.type_.clone(), &kw,
                    &container.tool.idname.clone());
                container.generated = Some(idx);
            }
        }
    }

    // Single key modifier (mouse buttons with alpha key_modifier).
    const MOUSE_TYPES: &[&str] = &["LEFTMOUSE", "RIGHTMOUSE", "MIDDLEMOUSE",
        "BUTTON4MOUSE", "BUTTON5MOUSE", "BUTTON6MOUSE", "BUTTON7MOUSE"];
    for container in &mut items_all {
        if container.generated.is_some() { continue; }
        let Some(found) = &container.found else { continue };
        if MOUSE_TYPES.contains(&found.type_.as_str()) && found.key_modifier.len() == 1 {
            let kw: Vec<_> = modifier_keywords_from_item(found).into_iter()
                .filter(|(k, _)| *k != "key_modifier").collect();
            if kmi_unique_or_pass(args_tuple(&found.key_modifier, &kw), &mut kmi_unique_args) {
                let idx = add_tool_item(&mut keymap, &found.key_modifier.clone(), &kw,
                    &container.tool.idname.clone());
                container.generated = Some(idx);
            }
        }
    }

    // Assign A-Z (disabled upstream: use_auto_keymap_alpha = False).
    if use_auto_keymap_alpha {
        for container in &mut items_all {
            if container.generated.is_some() { continue; }
            let Some(first) = container.tool.label.chars().next() else { continue };
            let key = first.to_ascii_uppercase().to_string();
            if ('A'..='Z').contains(&first.to_ascii_uppercase())
                && kmi_unique_or_pass(args_tuple(&key, &[]), &mut kmi_unique_args) {
                let idx = add_tool_item(&mut keymap, &key, &[], &container.tool.idname.clone());
                container.generated = Some(idx);
            }
        }
    }

    // Assign numbers to keys (with numpad duplicates).
    if use_auto_keymap_num {
        const AUTO: &[&str] = &["ONE", "TWO", "THREE", "FOUR", "FIVE",
            "SIX", "SEVEN", "EIGHT", "NINE", "ZERO"];
        let dupe = |k: &str| match k {
            "ONE" => "NUMPAD_1", "TWO" => "NUMPAD_2", "THREE" => "NUMPAD_3",
            "FOUR" => "NUMPAD_4", "FIVE" => "NUMPAD_5", "SIX" => "NUMPAD_6",
            "SEVEN" => "NUMPAD_7", "EIGHT" => "NUMPAD_8", "NINE" => "NUMPAD_9",
            _ => "NUMPAD_0",
        };
        let mods: Vec<Vec<(&str, String)>> = vec![
            vec![], vec![("shift", "True".into())],
            vec![("ctrl", "True".into())], vec![("alt", "True".into())],
        ];
        let mut events: Vec<(&str, Vec<(&str, String)>)> = Vec::new();
        for m in &mods { for e in AUTO { events.push((e, m.clone())); } }
        let mut iter_events = events.into_iter();
        for container in &mut items_all {
            if container.generated.is_some() { continue; }
            let mut chosen = None;
            for (key, m) in iter_events.by_ref() {
                let tuple = args_tuple(key, &m);
                if !kmi_unique_args.contains(&tuple) {
                    chosen = Some((key, m, tuple));
                    break;
                }
            }
            if let Some((key, m, tuple)) = chosen {
                let idx = add_tool_item(&mut keymap, key, &m, &container.tool.idname.clone());
                container.generated = Some(idx);
                kmi_unique_args.insert(tuple);
                let dup = dupe(key);
                let dup_tuple = args_tuple(dup, &m);
                if !kmi_unique_args.contains(&dup_tuple) {
                    add_tool_item(&mut keymap, dup, &m, &container.tool.idname.clone());
                    kmi_unique_args.insert(dup_tuple);
                }
            }
        }
    }

    // Tap reset (double-click toolbar key) last.
    if use_tap_reset {
        let available = if kmi_toolbar_args_type_only.len() == kmi_toolbar_args.len() {
            kmi_toolbar_args.clone()
        } else if !kmi_unique_args.contains(&kmi_toolbar_args_type_only) {
            kmi_unique_args.insert(kmi_toolbar_args_type_only.clone());
            kmi_toolbar_args_type_only.clone()
        } else {
            kmi_toolbar_args.clone()
        };
        let type_ = available.iter().find(|(k, _)| k == "type")
            .map(|(_, v)| v.clone()).unwrap_or_default();
        keymap.items.push(GeneratedItem {
            idname: WM_TOOL_SET_BY_ID.into(), type_, value: "DOUBLE_CLICK".into(),
            modifiers: available.into_iter().filter(|(k, _)| k != "type").collect(),
            tool_name: Some(TAP_RESET_TOOL.into()), skip_depressed: false,
        });
    }

    if use_release_confirm {
        if let Some(type_) = &kmi_toolbar_type {
            keymap.items.push(GeneratedItem {
                idname: "ui.button_execute".into(), type_: type_.clone(),
                value: "RELEASE".into(),
                modifiers: vec![("any".into(), "True".into())],
                tool_name: None, skip_depressed: true,
            });
        }
    }

    keymap
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tool(id: &str) -> Option<ToolItem> {
        Some(ToolItem { idname: id.into(), label: id.into(), ..Default::default() })
    }
    #[test]
    fn fallback_numbers_and_reset() {
        let mut inputs = ToolbarInputs {
            tools: vec![tool(TAP_RESET_TOOL), tool("builtin.select_box"), None, tool("builtin.move")],
            existing_popup_items: Vec::new(),
            toolbar_item: Some(FoundItem { idname: "wm.toolbar".into(), type_: "SPACE".into(),
                ..Default::default() }),
            use_fallback_keys: true, use_reset: true, log: Vec::new(),
        };
        let mut find = |_: &str, _: Option<&str>, _: bool| None;
        let km = generate(&mut inputs, &mut find);
        // select_box ONE+NUMPAD_1, move TWO+NUMPAD_2, tap-reset, release-confirm.
        assert_eq!(km.items.len(), 6);
        assert_eq!(km.items[0].type_, "ONE");
        assert_eq!(km.items[4].value, "DOUBLE_CLICK");
        assert_eq!(km.items[4].tool_name.as_deref(), Some(TAP_RESET_TOOL));
        assert_eq!(km.items[5].idname, "ui.button_execute");
        assert!(km.items[5].skip_depressed);
    }
    #[test]
    fn direct_single_key() {
        let mut inputs = ToolbarInputs {
            tools: vec![tool("builtin.annotate")],
            existing_popup_items: Vec::new(), toolbar_item: None,
            use_fallback_keys: false, use_reset: false, log: Vec::new(),
        };
        let mut find = |idname: &str, _: Option<&str>, _: bool| {
            if idname == WM_TOOL_SET_BY_ID {
                Some(FoundItem { idname: idname.into(), type_: "D".into(), ..Default::default() })
            } else { None }
        };
        let km = generate(&mut inputs, &mut find);
        assert_eq!(km.items.len(), 1);
        assert_eq!(km.items[0].type_, "D");
    }
}
