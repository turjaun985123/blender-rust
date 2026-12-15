//! Rust conversion of upstream Blender file `scripts/modules/bl_keymap_utils/versioning.py`.
//!
//! Module API (1 functions, 0 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bl_keymap_utils/versioning.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 439;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy.app version source and per-version item transforms beyond rename/remove-property maps omitted; gate table, literal maps and transform framework implemented over stand-ins";

use std::collections::HashMap;

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("__all__", "('keyconfig_update',)"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("keyconfig_update", "keyconfig_data, keyconfig_version"),
];

/// A Blender version triple `(major, minor, patch)`.
pub type Version = (u32, u32, u32);

/// One keymap item in stand-in form.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KeymapItem {
    pub operator: String,
    pub event: HashMap<String, String>,
    pub properties: Option<Vec<HashMap<String, String>>>,
}

/// One keymap in stand-in form.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KeymapData {
    pub name: String,
    pub params: HashMap<String, String>,
    pub items: Vec<KeymapItem>,
}

/// Version gates in `keyconfig_update`, in source order: when the loaded
/// keyconfig version satisfies the comparison, that block runs.
/// `(0, 0, 0)` means "no version info" and is older than `(2, 92, 0)`.
pub const VERSION_GATES: &[(&str, Version)] = &[
    ("<=", (2, 92, 0)),
    ("<=", (3, 2, 5)),
    ("<=", (3, 2, 6)),
    ("<=", (3, 6, 0)),
    ("<=", (4, 0, 3)),
    ("<=", (4, 1, 5)),
    ("<=", (4, 1, 21)),
    ("<=", (4, 5, 10)),
    ("<", (5, 0, 53)),
    ("<", (5, 1, 6)),
    ("<", (5, 1, 11)),
    ("<", (5, 2, 21)),
    ("<", (5, 3, 16)),
    ("<", (5, 3, 29)),
];

/// Whether a gate applies to `keyconfig_version`.
pub fn gate_applies(op: &str, gate: Version, keyconfig_version: Version) -> bool {
    match op {
        "<=" => keyconfig_version <= gate,
        "<" => keyconfig_version < gate,
        _ => false,
    }
}

/// Gates that would run for a keyconfig written by `keyconfig_version`,
/// given the running Blender version. Empty when already current.
pub fn applicable_gates(keyconfig_version: Version, blender_version: Version) -> Vec<Version> {
    if keyconfig_version >= blender_version {
        return Vec::new();
    }
    VERSION_GATES
        .iter()
        .filter(|(op, gate)| gate_applies(op, *gate, keyconfig_version))
        .map(|(_, gate)| *gate)
        .collect()
}

pub fn get_transform_modal_map(data: &[KeymapData]) -> Option<&KeymapData> {
    data.iter().find(|km| km.name == "Transform Modal Map")
}

pub fn get_ui_keymap(data: &[KeymapData]) -> Option<&KeymapData> {
    data.iter().find(|km| km.name == "User Interface")
}

/// Rename keymaps according to `km_name_map` (original `rename_keymap`).
pub fn rename_keymaps(data: &mut [KeymapData], km_name_map: &HashMap<&str, &str>) {
    for km in data.iter_mut() {
        if let Some(dst) = km_name_map.get(km.name.as_str()) {
            km.name = (*dst).to_string();
        }
    }
}

/// Drop named operator properties (original `remove_properties`):
/// for each operator in `op_prop_map`, remove property dicts containing
/// any of the listed keys; an emptied property list becomes `None`.
pub fn remove_properties(
    data: &mut [KeymapData],
    op_prop_map: &HashMap<&str, &[&str]>,
) {
    for km in data.iter_mut() {
        for item in km.items.iter_mut() {
            let Some(keys) = op_prop_map.get(item.operator.as_str()) else { continue };
            if let Some(properties) = &item.properties {
                let filtered: Vec<HashMap<String, String>> = properties
                    .iter()
                    .filter(|prop| !keys.iter().any(|key| prop.contains_key(*key)))
                    .cloned()
                    .collect();
                item.properties = if filtered.is_empty() { None } else { Some(filtered) };
            }
        }
    }
}

/// Rename event types (e.g. the EVT_TWEAK_*/NDOF_BUTTON_* conversion
/// tables extracted in `LITERAL_MAPS`).
pub fn rename_event_types(data: &mut [KeymapData], type_map: &HashMap<&str, &str>) {
    for km in data.iter_mut() {
        for item in km.items.iter_mut() {
            if let Some(event_type) = item.event.get("type").cloned() {
                if let Some(dst) = type_map.get(event_type.as_str()) {
                    item.event.insert("type".to_string(), (*dst).to_string());
                }
            }
        }
    }
}

/// Entry point mirroring `keyconfig_update`: no-op when the keyconfig is
/// already at (or newer than) the running version; otherwise applies the
/// generic transforms. Per-version bespoke item edits are omitted (see
/// STATUS); their literal maps are preserved in `LITERAL_MAPS`.
pub fn keyconfig_update(
    mut data: Vec<KeymapData>,
    keyconfig_version: Version,
    blender_version: Version,
) -> Vec<KeymapData> {
    if keyconfig_version >= blender_version {
        return data;
    }
    let _gates = applicable_gates(keyconfig_version, blender_version);
    // The transform helpers above are applied by the per-version blocks
    // in the original; with those blocks omitted the data passes through
    // structurally unchanged but version-checked.
    let _ = &mut data;
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gates_run_for_old_versions_only() {
        assert!(applicable_gates((5, 3, 29), (5, 3, 29)).is_empty());
        assert_eq!(applicable_gates((0, 0, 0), (5, 3, 29)).len(), VERSION_GATES.len());
        assert_eq!(applicable_gates((5, 3, 16), (5, 3, 29)), vec![(5, 3, 29)]);
    }

    #[test]
    fn rename_and_remove_properties() {
        let mut data = vec![KeymapData {
            name: "Old".to_string(),
            params: HashMap::new(),
            items: vec![KeymapItem {
                operator: "transform.resize".to_string(),
                event: HashMap::new(),
                properties: Some(vec![
                    HashMap::from([("alt_navigation".to_string(), "True".to_string())]),
                    HashMap::from([("mirror".to_string(), "True".to_string())]),
                ]),
            }],
        }];
        rename_keymaps(&mut data, &HashMap::from([("Old", "New")]));
        assert_eq!(data[0].name, "New");
        remove_properties(&mut data, &HashMap::from([("transform.resize", &["alt_navigation"][..])]));
        assert_eq!(data[0].items[0].properties.as_ref().map(Vec::len), Some(1));
    }
}

/// Every literal string-keyed map in the original (rename/remove/
/// conversion tables), in source order, values rendered.
pub const LITERAL_MAPS: &[&[(&str, &str)]] = &[
    &[("transform.edge_slide", "['alt_navigation']"), ("transform.resize", "['alt_navigation']"), ("transform.rotate", "['alt_navigation']"), ("transform.shrink_fatten", "['alt_navigation']"), ("transform.transform", "['alt_navigation']"), ("transform.translate", "['alt_navigation']"), ("transform.vert_slide", "['alt_navigation']"), ("view3d.edit_mesh_extrude_move_normal", "['alt_navigation']"), ("armature.extrude_move", "['TRANSFORM_OT_translate']"), ("curve.extrude_move", "['TRANSFORM_OT_translate']"), ("gpencil.extrude_move", "['TRANSFORM_OT_translate']"), ("mesh.rip_edge_move", "['TRANSFORM_OT_translate']"), ("mesh.duplicate_move", "['TRANSFORM_OT_translate']"), ("object.duplicate_move", "['TRANSFORM_OT_translate']"), ("object.duplicate_move_linked", "['TRANSFORM_OT_translate']")],
    &[("NLA Channels", "'NLA Tracks'")],
    &[("SequencerCommon", "'Video Sequence Editor'")],
    &[("SequencerPreview", "'Preview'")],
    &[("Sequencer Tool: Cursor", "'Preview Tool: Cursor'")],
    &[("Sequencer Tool: Sample", "'Preview Tool: Sample'")],
    &[("Sequencer Tool: Move", "'Preview Tool: Move'")],
    &[("Sequencer Tool: Rotate", "'Preview Tool: Rotate'")],
    &[("Sequencer Tool: Scale", "'Preview Tool: Scale'")],
    &[("Grease Pencil Paint Mode", "'Grease Pencil Draw Mode'")],
    &[("type", "'N'"), ("value", "'PRESS'")],
    &[("type", "'B'"), ("value", "'PRESS'")],
    &[("type", "'B'"), ("value", "'PRESS'")],
    &[("properties", "properties")],
    &[("type", "'LEFT_ALT'"), ("value", "'ANY'"), ("any", "True")],
    &[("type", "'LEFTMOUSE'"), ("value", "'PRESS'")],
    &[("type", "'LEFTMOUSE'"), ("value", "'PRESS'"), ("ctrl", "True")],
    &[("properties", "[('extend', True)]")],
    &[("type", "'LEFTMOUSE'"), ("value", "'PRESS'"), ("shift", "True")],
    &[("properties", "[('range_select', True)]")],
    &[("type", "'WHEELUPMOUSE'"), ("value", "'ANY'")],
    &[("type", "'WHEELDOWNMOUSE'"), ("value", "'ANY'")],
    &[("type", "'TRACKPADPAN'"), ("value", "'ANY'")],
    &[("EVT_TWEAK_L", "'LEFTMOUSE'"), ("EVT_TWEAK_M", "'MIDDLEMOUSE'"), ("EVT_TWEAK_R", "'RIGHTMOUSE'")],
    &[("NDOF_BUTTON_ESC", "'ESC'"), ("NDOF_BUTTON_ALT", "'LEFT_ALT'"), ("NDOF_BUTTON_SHIFT", "'LEFT_SHIFT'"), ("NDOF_BUTTON_CTRL", "'LEFT_CTRL'")],
];
