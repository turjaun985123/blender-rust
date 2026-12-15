//! Rust equivalent of the XR action-map API: named maps of items,
//! each with named bindings, unique-name handling and selection
//! index maintenance on removal.

pub const ORIGINAL_PATH: &str =
    "source/blender/windowmanager/xr/intern/wm_xr_actionmap.cc";
pub const ORIGINAL_LINES: u32 = 544;
pub const STATUS: &str =
    "written-partial: operator RNA property allocation modelled as flags";

pub const XR_BOOLEAN_INPUT: i8 = 1;
pub const XR_FLOAT_INPUT: i8 = 2;
pub const XR_VECTOR2F_INPUT: i8 = 3;
pub const XR_POSE_INPUT: i8 = 4;
pub const XR_VIBRATION_OUTPUT: i8 = 100;
pub const XR_OP_PRESS: i16 = 0;
pub const MAX_NAME: usize = 64;
pub const WM_XR_ACTIONMAP_STR_DEFAULT: &str = "actionmap";
pub const WM_XR_ACTIONMAP_ITEM_STR_DEFAULT: &str = "action";
pub const WM_XR_ACTIONMAP_BINDING_STR_DEFAULT: &str = "binding";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XrComponentPath { pub path: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct XrUserPath { pub path: String }

#[derive(Clone, Debug, PartialEq)]
pub struct XrActionMapBinding {
    pub name: String,
    pub profile: String,
    pub component_paths: Vec<XrComponentPath>,
    pub float_threshold: f32,
    pub axis_flag: i16,
    pub pose_location: [f32; 3],
    pub pose_rotation: [f32; 3],
}
impl Default for XrActionMapBinding {
    fn default() -> Self {
        Self { name: String::new(), profile: String::new(),
               component_paths: Vec::new(), float_threshold: 0.0,
               axis_flag: 0, pose_location: [0.0; 3], pose_rotation: [0.0; 3] }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct XrActionMapItem {
    pub name: String,
    pub action_type: i8,
    pub user_paths: Vec<XrUserPath>,
    pub op: String,
    pub has_op_properties: bool,
    pub op_flag: i16,
    pub action_flag: i16,
    pub haptic_flag: i16,
    pub pose_flag: i16,
    pub haptic_name: String,
    pub haptic_duration: f32,
    pub haptic_frequency: f32,
    pub haptic_amplitude: f32,
    pub selbinding: i16,
    pub bindings: Vec<XrActionMapBinding>,
}
impl Default for XrActionMapItem {
    fn default() -> Self {
        Self { name: String::new(), action_type: 0, user_paths: Vec::new(),
               op: String::new(), has_op_properties: false,
               op_flag: XR_OP_PRESS, action_flag: 0, haptic_flag: 0,
               pose_flag: 0, haptic_name: String::new(), haptic_duration: 0.0,
               haptic_frequency: 0.0, haptic_amplitude: 0.0,
               selbinding: 0, bindings: Vec::new() }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XrActionMap {
    pub name: String,
    pub items: Vec<XrActionMapItem>,
    pub selitem: i16,
}

#[derive(Clone, Debug, Default)]
pub struct WmXrRuntimeData {
    pub actionmaps: Vec<XrActionMap>,
    pub actactionmap: i16,
    pub selactionmap: i16,
}

fn truncate_name(name: &str) -> String {
    // MAX_NAME includes the terminator upstream.
    name.chars().take(MAX_NAME - 1).collect()
}

/// Make `name` unique among `existing` (excluding `except_index`) by
/// appending a numeric suffix, falling back to the default base name
/// when the suffix would overflow MAX_NAME.
fn ensure_unique_name(
    existing: &[String], except_index: Option<usize>,
    name: &str, default_base: &str,
) -> String {
    let mut candidate = truncate_name(name);
    let mut base = candidate.clone();
    let mut idx = 0usize;
    let taken = |candidate: &str, existing: &[String]| {
        existing.iter().enumerate().any(|(i, other)| {
            Some(i) != except_index && other == candidate
        })
    };
    while taken(&candidate, existing) {
        idx += 1;
        let suffix = idx.to_string();
        if base.len() + suffix.len() >= MAX_NAME {
            base = default_base.into();
            idx = 0;
            candidate = base.clone();
            if !taken(&candidate, existing) { break; }
            continue;
        }
        candidate = format!("{base}{suffix}");
    }
    candidate
}

fn adjust_selection(selected: &mut i16, removed_index: usize) {
    if removed_index as i16 <= *selected {
        *selected -= 1;
        if *selected < 0 { *selected = 0; }
    }
}

// --- Bindings -------------------------------------------------------

pub fn wm_xr_actionmap_binding_find(
    item: &XrActionMapItem, name: &str) -> Option<usize> {
    item.bindings.iter().position(|b| b.name == truncate_name(name))
}

pub fn wm_xr_actionmap_binding_ensure_unique(
    item: &mut XrActionMapItem, binding_index: usize) {
    let names: Vec<String> = item.bindings.iter().map(|b| b.name.clone()).collect();
    let unique = ensure_unique_name(&names, Some(binding_index),
        &item.bindings[binding_index].name, WM_XR_ACTIONMAP_BINDING_STR_DEFAULT);
    item.bindings[binding_index].name = unique;
}

pub fn wm_xr_actionmap_binding_new(
    item: &mut XrActionMapItem, name: &str, replace_existing: bool) -> usize {
    if let Some(existing) = wm_xr_actionmap_binding_find(item, name) {
        if replace_existing { return existing; }
        let mut binding = XrActionMapBinding {
            name: truncate_name(name), float_threshold: 0.3, ..Default::default() };
        item.bindings.push(binding.clone());
        let index = item.bindings.len() - 1;
        wm_xr_actionmap_binding_ensure_unique(item, index);
        binding = item.bindings[index].clone();
        let _ = binding;
        return index;
    }
    item.bindings.push(XrActionMapBinding {
        name: truncate_name(name), float_threshold: 0.3, ..Default::default() });
    item.bindings.len() - 1
}

pub fn wm_xr_actionmap_binding_add_copy(
    item: &mut XrActionMapItem, source: &XrActionMapBinding) -> usize {
    item.bindings.push(source.clone());
    let index = item.bindings.len() - 1;
    wm_xr_actionmap_binding_ensure_unique(item, index);
    index
}

pub fn wm_xr_actionmap_binding_remove(
    item: &mut XrActionMapItem, binding_index: usize) -> bool {
    if binding_index >= item.bindings.len() { return false; }
    item.bindings.remove(binding_index);
    adjust_selection(&mut item.selbinding, binding_index);
    true
}

// --- Items ----------------------------------------------------------

fn item_properties_free(item: &mut XrActionMapItem) {
    item.has_op_properties = false;
}

/// Pose/vibration items and items without an operator carry no
/// operator properties; other items allocate them on demand.
pub fn wm_xr_actionmap_item_properties_update_ot(
    item: &mut XrActionMapItem, operator_known: bool) {
    match item.action_type {
        XR_BOOLEAN_INPUT | XR_FLOAT_INPUT | XR_VECTOR2F_INPUT => {}
        _ => {
            item_properties_free(item);
            item.op.clear();
            return;
        }
    }
    if item.op.is_empty() || !operator_known {
        item_properties_free(item);
        return;
    }
    item.has_op_properties = true;
}

pub fn wm_xr_actionmap_item_find(map: &XrActionMap, name: &str) -> Option<usize> {
    map.items.iter().position(|i| i.name == truncate_name(name))
}

pub fn wm_xr_actionmap_item_ensure_unique(map: &mut XrActionMap, item_index: usize) {
    let names: Vec<String> = map.items.iter().map(|i| i.name.clone()).collect();
    let unique = ensure_unique_name(&names, Some(item_index),
        &map.items[item_index].name, WM_XR_ACTIONMAP_ITEM_STR_DEFAULT);
    map.items[item_index].name = unique;
}

pub fn wm_xr_actionmap_item_new(
    map: &mut XrActionMap, name: &str, replace_existing: bool) -> usize {
    if let Some(existing) = wm_xr_actionmap_item_find(map, name) {
        if replace_existing {
            item_properties_free(&mut map.items[existing]);
            return existing;
        }
        map.items.push(XrActionMapItem {
            name: truncate_name(name), action_type: XR_FLOAT_INPUT,
            ..Default::default() });
        let index = map.items.len() - 1;
        wm_xr_actionmap_item_ensure_unique(map, index);
        return index;
    }
    map.items.push(XrActionMapItem {
        name: truncate_name(name), action_type: XR_FLOAT_INPUT,
        ..Default::default() });
    map.items.len() - 1
}

pub fn wm_xr_actionmap_item_add_copy(
    map: &mut XrActionMap, source: &XrActionMapItem) -> usize {
    map.items.push(source.clone());
    let index = map.items.len() - 1;
    wm_xr_actionmap_item_ensure_unique(map, index);
    index
}

fn item_clear(item: &mut XrActionMapItem) {
    item.bindings.clear();
    item.selbinding = 0;
    item_properties_free(item);
    item.user_paths.clear();
}

pub fn wm_xr_actionmap_item_remove(map: &mut XrActionMap, item_index: usize) -> bool {
    if item_index >= map.items.len() { return false; }
    let mut item = map.items.remove(item_index);
    item_clear(&mut item);
    adjust_selection(&mut map.selitem, item_index);
    true
}

// --- Maps -----------------------------------------------------------

pub fn wm_xr_actionmap_find(
    runtime: &WmXrRuntimeData, name: &str) -> Option<usize> {
    runtime.actionmaps.iter().position(|m| m.name == truncate_name(name))
}

pub fn wm_xr_actionmap_ensure_unique(
    runtime: &mut WmXrRuntimeData, map_index: usize) {
    let names: Vec<String> =
        runtime.actionmaps.iter().map(|m| m.name.clone()).collect();
    let unique = ensure_unique_name(&names, Some(map_index),
        &runtime.actionmaps[map_index].name, WM_XR_ACTIONMAP_STR_DEFAULT);
    runtime.actionmaps[map_index].name = unique;
}

pub fn wm_xr_actionmap_clear(map: &mut XrActionMap) {
    for item in &mut map.items { item_clear(item); }
    map.items.clear();
    map.selitem = 0;
}

pub fn wm_xr_actionmap_new(
    runtime: &mut WmXrRuntimeData, name: &str, replace_existing: bool) -> usize {
    if let Some(existing) = wm_xr_actionmap_find(runtime, name) {
        if replace_existing {
            wm_xr_actionmap_clear(&mut runtime.actionmaps[existing]);
            return existing;
        }
        runtime.actionmaps.push(XrActionMap {
            name: truncate_name(name), ..Default::default() });
        let index = runtime.actionmaps.len() - 1;
        wm_xr_actionmap_ensure_unique(runtime, index);
        return index;
    }
    runtime.actionmaps.push(XrActionMap {
        name: truncate_name(name), ..Default::default() });
    runtime.actionmaps.len() - 1
}

pub fn wm_xr_actionmap_add_copy(
    runtime: &mut WmXrRuntimeData, source: &XrActionMap) -> usize {
    runtime.actionmaps.push(source.clone());
    let index = runtime.actionmaps.len() - 1;
    wm_xr_actionmap_ensure_unique(runtime, index);
    index
}

pub fn wm_xr_actionmap_remove(
    runtime: &mut WmXrRuntimeData, map_index: usize) -> bool {
    if map_index >= runtime.actionmaps.len() { return false; }
    let mut map = runtime.actionmaps.remove(map_index);
    wm_xr_actionmap_clear(&mut map);
    adjust_selection(&mut runtime.actactionmap, map_index);
    adjust_selection(&mut runtime.selactionmap, map_index);
    true
}

pub fn wm_xr_actionmaps_clear(runtime: &mut WmXrRuntimeData) {
    for map in &mut runtime.actionmaps { wm_xr_actionmap_clear(map); }
    runtime.actionmaps.clear();
    runtime.actactionmap = 0;
    runtime.selactionmap = 0;
}

pub fn wm_xr_actionmaps_get(runtime: &WmXrRuntimeData) -> &[XrActionMap] {
    &runtime.actionmaps
}
pub fn wm_xr_actionmap_active_index_get(runtime: &WmXrRuntimeData) -> i16 {
    runtime.actactionmap
}
pub fn wm_xr_actionmap_active_index_set(runtime: &mut WmXrRuntimeData, index: i16) {
    runtime.actactionmap = index;
}
pub fn wm_xr_actionmap_selected_index_get(runtime: &WmXrRuntimeData) -> i16 {
    runtime.selactionmap
}
pub fn wm_xr_actionmap_selected_index_set(runtime: &mut WmXrRuntimeData, index: i16) {
    runtime.selactionmap = index;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unique_names_and_defaults() {
        let mut runtime = WmXrRuntimeData::default();
        let a = wm_xr_actionmap_new(&mut runtime, "nav", false);
        let b = wm_xr_actionmap_new(&mut runtime, "nav", false);
        assert_eq!(runtime.actionmaps[a].name, "nav");
        assert_eq!(runtime.actionmaps[b].name, "nav1");
        assert_eq!(wm_xr_actionmap_new(&mut runtime, "nav", true), a);

        let map = &mut runtime.actionmaps[a];
        let item = wm_xr_actionmap_item_new(map, "grab", false);
        assert_eq!(map.items[item].action_type, XR_FLOAT_INPUT);
        let item2 = wm_xr_actionmap_item_new(map, "grab", false);
        assert_eq!(map.items[item2].name, "grab1");
        let binding = wm_xr_actionmap_binding_new(
            &mut map.items[item], "trigger", false);
        assert_eq!(map.items[item].bindings[binding].float_threshold, 0.3);
        let binding2 = wm_xr_actionmap_binding_new(
            &mut map.items[item], "trigger", false);
        assert_eq!(map.items[item].bindings[binding2].name, "trigger1");
    }
    #[test]
    fn removal_selection_and_properties() {
        let mut runtime = WmXrRuntimeData::default();
        for name in ["a", "b", "c"] {
            wm_xr_actionmap_new(&mut runtime, name, false);
        }
        wm_xr_actionmap_active_index_set(&mut runtime, 2);
        wm_xr_actionmap_selected_index_set(&mut runtime, 2);
        assert!(wm_xr_actionmap_remove(&mut runtime, 0));
        assert_eq!(wm_xr_actionmap_active_index_get(&runtime), 1);
        assert_eq!(wm_xr_actionmap_selected_index_get(&runtime), 1);
        assert_eq!(wm_xr_actionmaps_get(&runtime).len(), 2);

        let mut item = XrActionMapItem {
            action_type: XR_POSE_INPUT, op: "WM_OT_x".into(),
            has_op_properties: true, ..Default::default() };
        wm_xr_actionmap_item_properties_update_ot(&mut item, true);
        assert!(item.op.is_empty() && !item.has_op_properties);
        item.action_type = XR_FLOAT_INPUT;
        item.op = "WM_OT_x".into();
        wm_xr_actionmap_item_properties_update_ot(&mut item, true);
        assert!(item.has_op_properties);
        wm_xr_actionmaps_clear(&mut runtime);
        assert!(runtime.actionmaps.is_empty());
    }
}
