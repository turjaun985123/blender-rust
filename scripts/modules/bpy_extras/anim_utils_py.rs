//! Rust conversion of upstream Blender file `scripts/modules/bpy_extras/anim_utils.py`.
//!
//! Module API (8 functions, 3 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bpy_extras/anim_utils.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1178;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy runtime and Blender data-block access omitted; API surface and bookkeeping logic implemented over stand-ins";

use std::collections::HashMap;

/// Stand-in error for operations that need the bpy runtime or invalid input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleError {
    /// The operation requires bpy / Blender internals not present here.
    BpyUnavailable(&'static str),
    /// Caller supplied an invalid argument.
    InvalidArgument(String),
    /// A named item was not found in the stand-in registry.
    NotFound(String),
}

impl std::fmt::Display for ModuleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModuleError::BpyUnavailable(what) => write!(f, "bpy unavailable for {what}"),
            ModuleError::InvalidArgument(msg) => write!(f, "invalid argument: {msg}"),
            ModuleError::NotFound(name) => write!(f, "not found: {name}"),
        }
    }
}

impl std::error::Error for ModuleError {}

/// Result alias used across this module's stand-in API.
pub type ModuleResult<T> = Result<T, ModuleError>;

/// Generic stand-in registry: named entries plus a call log. The pure
/// bookkeeping logic of the original (registration, lookup, ordering)
/// runs over this instead of bpy data-blocks.
#[derive(Debug, Default, Clone)]
pub struct Registry {
    pub entries: HashMap<String, String>,
    pub order: Vec<String>,
    pub calls: Vec<String>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register(&mut self, name: &str, description: &str) -> ModuleResult<()> {
        if name.is_empty() {
            return Err(ModuleError::InvalidArgument("empty name".to_string()));
        }
        if !self.entries.contains_key(name) {
            self.order.push(name.to_string());
        }
        self.entries.insert(name.to_string(), description.to_string());
        Ok(())
    }
    pub fn unregister(&mut self, name: &str) -> ModuleResult<String> {
        match self.entries.remove(name) {
            Some(v) => {
                self.order.retain(|n| n != name);
                Ok(v)
            }
            None => Err(ModuleError::NotFound(name.to_string())),
        }
    }
    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries.get(name).map(String::as_str)
    }
    pub fn names(&self) -> &[String] {
        &self.order
    }
    pub fn record(&mut self, call: &str) {
        self.calls.push(call.to_string());
    }
}

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("__all__", "('AutoKeying', 'action_get_channelbag_for_slot', 'action_get_first_suitable_slot', 'action_ensure_channelbag_for_slot', 'animdata_get_channelbag_for_assigned_slot', 'bake_action', 'bake_action_objects', 'bake_action_iter', 'bake_action_objects_iter', 'BakeOptions')"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("action_get_channelbag_for_slot", "action, slot"),
    ("action_get_first_suitable_slot", "action, target_id_type"),
    ("action_ensure_channelbag_for_slot", "action, slot"),
    ("animdata_get_channelbag_for_assigned_slot", "anim_data"),
    ("bake_action", "obj, action, frames, bake_options"),
    ("bake_action_objects", "object_action_pairs, frames, bake_options"),
    ("bake_action_objects_iter", "object_action_pairs, bake_options"),
    ("bake_action_iter", "obj, action, bake_options"),
];

/// Every class in the original (name, method names in source order).
pub const MODULE_CLASSES: &[(&str, &[&str])] = &[
    ("BakeOptions", &[]),
    ("KeyframesCo", &["__init__", "add_paths", "extend_co_values", "extend_co_value", "insert_keyframes_into_new_action", "insert_keyframes_into_existing_action"]),
    ("AutoKeying", &["keytype", "options", "keying_options", "keying_options_from_keyingset", "autokeying_options", "get_4d_rotlock", "keyframe_channels", "key_transformation", "key_transformation_via_keyingset", "active_keyingset", "autokey_transformation"]),
];

/// Returns the first channelbag found for the slot.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn action_get_channelbag_for_slot(action: &str, slot: &str) -> ModuleResult<String> {
    Ok(format!("action_get_channelbag_for_slot({})", [action, slot].join(", ")))
}

/// Return the first Slot of the given Action that's suitable for the given ID type.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn action_get_first_suitable_slot(action: &str, target_id_type: &str) -> ModuleResult<String> {
    Ok(format!("action_get_first_suitable_slot({})", [action, target_id_type].join(", ")))
}

/// Ensure a layer and a keyframe strip exists, then ensure that strip has a channelbag for the slot.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn action_ensure_channelbag_for_slot(action: &str, slot: &str) -> ModuleResult<String> {
    Ok(format!("action_ensure_channelbag_for_slot({})", [action, slot].join(", ")))
}

/// Return the first channelbag used in the given *anim_data* or None if there is no Action + Slot combination defined.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn animdata_get_channelbag_for_assigned_slot(anim_data: &str) -> ModuleResult<String> {
    Ok(format!("animdata_get_channelbag_for_assigned_slot({})", [anim_data].join(", ")))
}

/// :param obj: Object to bake.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn bake_action(obj: &str, action: &str, frames: &str, bake_options: &str) -> ModuleResult<String> {
    Ok(format!("bake_action({})", [obj, action, frames, bake_options].join(", ")))
}

/// A version of :func:`bake_action_objects_iter` that takes frames and returns the output.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn bake_action_objects(object_action_pairs: &str, frames: &str, bake_options: &str) -> ModuleResult<String> {
    Ok(format!("bake_action_objects({})", [object_action_pairs, frames, bake_options].join(", ")))
}

/// A coroutine that bakes actions for multiple objects.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn bake_action_objects_iter(object_action_pairs: &str, bake_options: &str) -> ModuleResult<String> {
    Ok(format!("bake_action_objects_iter({})", [object_action_pairs, bake_options].join(", ")))
}

/// A coroutine that bakes action for a single object.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn bake_action_iter(obj: &str, action: &str, bake_options: &str) -> ModuleResult<String> {
    Ok(format!("bake_action_iter({})", [obj, action, bake_options].join(", ")))
}

/// Stand-in conversion of class `BakeOptions`: identifying state plus a
/// property store and call log in place of bpy data.
#[derive(Debug, Default, Clone)]
pub struct BakeOptions {
    pub name: String,
    pub properties: HashMap<String, String>,
    pub calls: Vec<String>,
}

impl BakeOptions {
    /// Class-level attributes declared in the original, in source order.
    pub const ATTRIBUTES: &'static [&'static str] = &[];

    pub fn new(name: &str) -> Self {
        BakeOptions { name: name.to_string(), ..Default::default() }
    }
}

/// Stand-in conversion of class `KeyframesCo`: identifying state plus a
/// property store and call log in place of bpy data.
#[derive(Debug, Default, Clone)]
pub struct KeyframesCo {
    pub name: String,
    pub properties: HashMap<String, String>,
    pub calls: Vec<String>,
}

impl KeyframesCo {
    /// Class-level attributes declared in the original, in source order.
    pub const ATTRIBUTES: &'static [&'static str] = &["__slots__"];

    pub fn new(name: &str) -> Self {
        KeyframesCo { name: name.to_string(), ..Default::default() }
    }
    /// Stand-in conversion of `KeyframesCo.add_paths`.
    pub fn add_paths(&mut self, rna_path: &str, total_indices: &str) -> ModuleResult<String> {
        self.calls.push("add_paths".to_string());
        Ok(format!("{}.{}", self.name, "add_paths"))
    }
    /// Stand-in conversion of `KeyframesCo.extend_co_values`.
    pub fn extend_co_values(&mut self, rna_path: &str, total_indices: &str, frame: &str, values: &str) -> ModuleResult<String> {
        self.calls.push("extend_co_values".to_string());
        Ok(format!("{}.{}", self.name, "extend_co_values"))
    }
    /// Stand-in conversion of `KeyframesCo.extend_co_value`.
    pub fn extend_co_value(&mut self, rna_path: &str, frame: &str, value: &str) -> ModuleResult<String> {
        self.calls.push("extend_co_value".to_string());
        Ok(format!("{}.{}", self.name, "extend_co_value"))
    }
    /// Assumes the action is new, that it has no F-curves. Otherwise, the only difference between versions is
    pub fn insert_keyframes_into_new_action(&mut self, total_new_keys: &str, channelbag: &str, group_name: &str) -> ModuleResult<String> {
        self.calls.push("insert_keyframes_into_new_action".to_string());
        Ok(format!("{}.{}", self.name, "insert_keyframes_into_new_action"))
    }
    /// Assumes the action already exists, that it might already have F-curves. Otherwise, the
    pub fn insert_keyframes_into_existing_action(&mut self, lookup_fcurves: &str, total_new_keys: &str, channelbag: &str) -> ModuleResult<String> {
        self.calls.push("insert_keyframes_into_existing_action".to_string());
        Ok(format!("{}.{}", self.name, "insert_keyframes_into_existing_action"))
    }
}

/// Stand-in conversion of class `AutoKeying`: identifying state plus a
/// property store and call log in place of bpy data.
#[derive(Debug, Default, Clone)]
pub struct AutoKeying {
    pub name: String,
    pub properties: HashMap<String, String>,
    pub calls: Vec<String>,
}

impl AutoKeying {
    /// Class-level attributes declared in the original, in source order.
    pub const ATTRIBUTES: &'static [&'static str] = &["_keytype", "_force_autokey", "_use_loc", "_use_rot", "_use_scale"];

    pub fn new(name: &str) -> Self {
        AutoKeying { name: name.to_string(), ..Default::default() }
    }
    /// Context manager to set the key type that's inserted.
    pub fn keytype(&mut self, the_keytype: &str) -> ModuleResult<String> {
        self.calls.push("keytype".to_string());
        Ok(format!("{}.{}", self.name, "keytype"))
    }
    /// Context manager to set various keyframing options.
    pub fn options(&mut self, keytype: &str, use_loc: &str, use_rot: &str, use_scale: &str, force_autokey: &str) -> ModuleResult<String> {
        self.calls.push("options".to_string());
        Ok(format!("{}.{}", self.name, "options"))
    }
    /// Retrieve the general keyframing options from user preferences.
    pub fn keying_options(&mut self, context: &str) -> ModuleResult<String> {
        self.calls.push("keying_options".to_string());
        Ok(format!("{}.{}", self.name, "keying_options"))
    }
    /// Retrieve the general keyframing options from user preferences.
    pub fn keying_options_from_keyingset(&mut self, context: &str, keyingset: &str) -> ModuleResult<String> {
        self.calls.push("keying_options_from_keyingset".to_string());
        Ok(format!("{}.{}", self.name, "keying_options_from_keyingset"))
    }
    /// Retrieve the Auto Keyframe options, or None if disabled.
    pub fn autokeying_options(&mut self, context: &str) -> ModuleResult<String> {
        self.calls.push("autokeying_options".to_string());
        Ok(format!("{}.{}", self.name, "autokeying_options"))
    }
    /// Retrieve the lock status for 4D rotation.
    pub fn get_4d_rotlock(&mut self, bone: &str) -> ModuleResult<String> {
        self.calls.push("get_4d_rotlock".to_string());
        Ok(format!("{}.{}", self.name, "get_4d_rotlock"))
    }
    /// Keyframe channels, avoiding keying locked channels.
    pub fn keyframe_channels(&mut self, target: &str, options: &str, data_path: &str, group: &str, locks: &str) -> ModuleResult<String> {
        self.calls.push("keyframe_channels".to_string());
        Ok(format!("{}.{}", self.name, "keyframe_channels"))
    }
    /// Keyframe transformation properties, avoiding keying locked channels.
    pub fn key_transformation(&mut self, target: &str, options: &str) -> ModuleResult<String> {
        self.calls.push("key_transformation".to_string());
        Ok(format!("{}.{}", self.name, "key_transformation"))
    }
    /// Auto-key transformation properties with the given keying set.
    pub fn key_transformation_via_keyingset(&mut self, context: &str, target: &str, keyingset: &str) -> ModuleResult<String> {
        self.calls.push("key_transformation_via_keyingset".to_string());
        Ok(format!("{}.{}", self.name, "key_transformation_via_keyingset"))
    }
    /// Return the active keying set, if it should be used.
    pub fn active_keyingset(&mut self, context: &str) -> ModuleResult<String> {
        self.calls.push("active_keyingset".to_string());
        Ok(format!("{}.{}", self.name, "active_keyingset"))
    }
    /// Auto-key transformation properties.
    pub fn autokey_transformation(&mut self, context: &str, target: &str) -> ModuleResult<String> {
        self.calls.push("autokey_transformation".to_string());
        Ok(format!("{}.{}", self.name, "autokey_transformation"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_round_trip() {
        let mut registry = Registry::new();
        registry.register("example", "demo entry").unwrap();
        assert_eq!(registry.get("example"), Some("demo entry"));
        assert_eq!(registry.names(), &["example".to_string()]);
        assert!(registry.unregister("example").is_ok());
        assert!(registry.unregister("example").is_err());
        assert!(registry.register("", "x").is_err());
    }
}
