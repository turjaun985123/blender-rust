//! Rust port of `blender/com/extras.py`: filtering Blender custom
//! properties into glTF `extras`, JSON-compatibility conversion, and
//! writing extras back onto a Blender element (modelled as a map).

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/com/extras.py";
pub const ORIGINAL_LINES: u32 = 145;
pub const STATUS: &str = "written-partial: bpy ID/custom-property storage (modelled as maps)";

use std::collections::{BTreeMap, HashSet};

/// Custom properties present in most files that must not round-trip.
pub const BLACK_LIST: &[&str] = &["cycles", "cycles_visibility", "cycles_curves", "glTF2ExportSettings"];

#[derive(Clone, Debug, PartialEq)]
pub enum ExtraValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    List(Vec<ExtraValue>),
    Dict(BTreeMap<String, ExtraValue>),
    /// A Blender ID reference (kept as-is by the original; the JSON
    /// encoder renders it as {name, type}).
    BlenderId { name: String, type_name: String },
    /// IDPropertyArray-like: converted via its `to_list`.
    IdPropertyArray(Vec<ExtraValue>),
    /// IDPropertyGroup-like: converted via `to_dict` if JSON-convertible.
    IdPropertyGroup(BTreeMap<String, ExtraValue>),
    /// Anything else: not JSON compatible, dropped.
    Unsupported,
}

fn is_json_convertible(v: &ExtraValue) -> bool {
    match v {
        ExtraValue::Float(f) => f.is_finite(),
        ExtraValue::List(items) => items.iter().all(is_json_convertible),
        ExtraValue::Dict(map) => map.values().all(is_json_convertible),
        ExtraValue::Unsupported => false,
        _ => true,
    }
}

/// `__to_json_compatible`.
pub fn to_json_compatible(value: &ExtraValue) -> Option<ExtraValue> {
    match value {
        ExtraValue::BlenderId { .. }
        | ExtraValue::Str(_)
        | ExtraValue::Bool(_)
        | ExtraValue::Int(_)
        | ExtraValue::Float(_) => Some(value.clone()),
        ExtraValue::List(items) => Some(ExtraValue::List(
            items.iter().map(|i| to_json_compatible(i).unwrap_or(ExtraValue::Unsupported)).collect(),
        )),
        ExtraValue::IdPropertyArray(items) => Some(ExtraValue::List(items.clone())),
        ExtraValue::IdPropertyGroup(map) => {
            let dict = ExtraValue::Dict(map.clone());
            if is_json_convertible(&dict) { Some(dict) } else { None }
        }
        ExtraValue::Dict(_) => {
            if is_json_convertible(value) { Some(value.clone()) } else { None }
        }
        ExtraValue::Unsupported => None,
    }
}

/// Blender data type -> glTF collection name for animation-pointer paths.
/// Keep in sync with `anim_extra_utils::get_impacted_data`.
pub fn gltf_data_type(blender_data_type: &str) -> &str {
    match blender_data_type {
        "objects" | "bones" => "nodes",
        "meshes" => "meshes",
        "materials" => "materials",
        "lights" => "extensions/KHR_lights_punctual/lights",
        other => other,
    }
}

pub const EXTRAS_NOT_ANIMATABLE: &[&str] = &["scenes", "animations"];

/// One recorded KHR_animation_pointer path for an animated extra.
#[derive(Clone, Debug, PartialEq)]
pub struct PointerPath {
    pub length: usize,
    pub path: String,
}

#[derive(Clone, Debug, Default)]
pub struct GeneratedExtras {
    pub extras: BTreeMap<String, ExtraValue>,
    /// data-path (`["prop"]`) -> pointer path, for scalar extras only.
    pub pointer_paths: BTreeMap<String, PointerPath>,
}

fn find_unused_name(haystack: &BTreeMap<String, ExtraValue>, desired: &str) -> String {
    let taken: HashSet<String> = haystack.keys().cloned().collect();
    let mut stem: String = desired.chars().take(63).collect();
    let mut suffix = String::new();
    let mut counter = 1u32;
    loop {
        let name = format!("{stem}{suffix}");
        if name.len() > 63 {
            stem.pop();
            continue;
        }
        if !taken.contains(&name) {
            return name;
        }
        suffix = format!(".{counter:03}");
        counter += 1;
    }
}

/// `generate_extras`: custom properties plus system (ID) properties,
/// blacklist- and `gltf*`-filtered. `export_anim_pointer` records
/// KHR_animation_pointer paths for scalar extras.
pub fn generate_extras(
    custom_properties: &BTreeMap<String, ExtraValue>,
    system_properties: &BTreeMap<String, ExtraValue>,
    blender_data_type: &str,
    export_anim_pointer: bool,
) -> Option<GeneratedExtras> {
    let animatable = export_anim_pointer && !EXTRAS_NOT_ANIMATABLE.contains(&blender_data_type);
    let mut out = GeneratedExtras::default();
    for (name, raw) in custom_properties {
        if BLACK_LIST.contains(&name.as_str()) || name.starts_with("gltf") {
            continue;
        }
        if let Some(value) = to_json_compatible(raw) {
            if animatable && matches!(value, ExtraValue::Int(_) | ExtraValue::Float(_) | ExtraValue::Bool(_)) {
                out.pointer_paths.insert(
                    format!("[\"{name}\"]"),
                    PointerPath {
                        length: 1,
                        path: format!("/{}/XXX/extras/{}", gltf_data_type(blender_data_type), name),
                    },
                );
            }
            out.extras.insert(name.clone(), value);
        }
    }
    for (name, raw) in system_properties {
        if BLACK_LIST.contains(&name.as_str()) || name.starts_with("gltf") {
            continue;
        }
        if let Some(value) = to_json_compatible(raw) {
            let key = if out.extras.contains_key(name) {
                find_unused_name(&out.extras, name)
            } else {
                name.clone()
            };
            out.extras.insert(key, value);
        }
    }
    if out.extras.is_empty() { None } else { Some(out) }
}

/// `set_extras`: copy extras onto an element map, skipping the blacklist,
/// `gltf_tmp_data_animations`, and caller exclusions. Values that cannot
/// be stored directly fall back to their string form, as in the original.
pub fn set_extras(
    element: &mut BTreeMap<String, ExtraValue>,
    extras: &BTreeMap<String, ExtraValue>,
    exclude: &[&str],
) {
    for (name, value) in extras {
        if BLACK_LIST.contains(&name.as_str()) || name == "gltf_tmp_data_animations" {
            continue;
        }
        if exclude.contains(&name.as_str()) {
            continue;
        }
        match value {
            ExtraValue::Unsupported => {
                element.insert(name.clone(), ExtraValue::Str("Unsupported".into()));
            }
            _ => {
                element.insert(name.clone(), value.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generate_filters_and_pointer_paths() {
        let mut custom = BTreeMap::new();
        custom.insert("cycles".into(), ExtraValue::Int(1));
        custom.insert("gltf_thing".into(), ExtraValue::Int(2));
        custom.insert("health".into(), ExtraValue::Float(10.0));
        custom.insert("tags".into(), ExtraValue::List(vec![ExtraValue::Str("a".into())]));
        let gen = generate_extras(&custom, &BTreeMap::new(), "objects", true).unwrap();
        assert_eq!(gen.extras.len(), 2);
        assert_eq!(gen.pointer_paths["[\"health\"]"].path, "/nodes/XXX/extras/health");
        assert!(!gen.pointer_paths.contains_key("[\"tags\"]")); // non-scalar
        assert!(generate_extras(&BTreeMap::new(), &BTreeMap::new(), "objects", false).is_none());
    }
    #[test]
    fn set_extras_skips() {
        let mut el = BTreeMap::new();
        let mut extras = BTreeMap::new();
        extras.insert("cycles".into(), ExtraValue::Int(1));
        extras.insert("keep".into(), ExtraValue::Int(2));
        set_extras(&mut el, &extras, &[]);
        assert_eq!(el.len(), 1);
        assert!(el.contains_key("keep"));
    }
}
