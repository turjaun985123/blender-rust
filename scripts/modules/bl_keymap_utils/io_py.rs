//! Rust conversion of upstream Blender file `scripts/modules/bl_keymap_utils/io.py`.
//! Keyconfig export as Python data / import from data, over stand-ins.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bl_keymap_utils/io.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 308;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy window-manager/keyconfigs, OperatorProperties RNA and versioning update omitted (stand-in keymaps/items/properties); export formatting, import and merge logic implemented";

pub const ALL: &[&str] = &[
    "_init_properties_from_data", "keyconfig_export_as_data", "keyconfig_import_from_data",
    "keyconfig_init_from_data", "keyconfig_merge", "keymap_init_from_data",
];

use std::collections::HashMap;

pub fn indent(levels: usize) -> String { " ".repeat(levels) }

pub fn round_float_32(f: f64) -> f64 { f as f32 as f64 }

/// Shortest decimal that round-trips through f32 (upstream `repr_f32`).
pub fn repr_f32(f: f64) -> String {
    let f_round = round_float_32(f);
    let f_str = format!("{f:?}");
    let frac = f_str.split_once('.').map(|(_, b)| b).unwrap_or("");
    if frac.is_empty() { return f_str; }
    for i in 1..frac.len() {
        let scale = 10f64.powi(i as i32);
        let f_test = (f * scale).round() / scale;
        if round_float_32(f_test) == f_round {
            return format!("{f_test:.i$}");
        }
    }
    f_str
}

/// Property value stand-in.
#[derive(Debug, Clone, PartialEq)]
pub enum PropValue {
    Str(String), Bool(bool), Int(i64), Float(f64),
    Set(Vec<String>), Tuple(Vec<PropValue>),
    /// Nested OperatorProperties: ordered `(name, value, is_set)` triples.
    Nested(Vec<(String, PropValue, bool)>),
}

fn string_value(value: &PropValue) -> Result<String, String> {
    Ok(match value {
        PropValue::Str(s) => format!("{s:?}"),
        PropValue::Bool(b) => if *b { "True".into() } else { "False".into() },
        PropValue::Int(i) => i.to_string(),
        PropValue::Float(f) => repr_f32(*f),
        PropValue::Set(items) => {
            let inner: Vec<String> = items.iter().map(|s| format!("{s:?}")).collect();
            format!("{{{}}}", inner.join(", "))
        }
        PropValue::Tuple(items) => {
            let inner: Vec<String> = items.iter().map(string_value).collect::<Result<_, _>>()?;
            if inner.len() == 1 { format!("({},)", inner[0]) }
            else { format!("({})", inner.join(", ")) }
        }
        PropValue::Nested(_) => return Err(format!("Export key configuration: cannot write {value:?}")),
    })
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeyMapItem {
    pub idname: String,
    pub propvalue: String,
    pub type_: String,
    pub value: String,
    pub any: bool,
    /// -1, 0 (unset) or 1 for shift/ctrl/alt/oskey/hyper.
    pub shift: i32, pub ctrl: i32, pub alt: i32, pub oskey: i32, pub hyper: i32,
    pub key_modifier: String,
    pub direction: String,
    pub repeat: bool,
    pub map_type: String,
    pub active: bool,
    pub properties: Option<Vec<(String, PropValue, bool)>>,
}

impl KeyMapItem {
    pub fn new(idname: &str, type_: &str, value: &str) -> Self {
        KeyMapItem { idname: idname.into(), type_: type_.into(), value: value.into(),
            key_modifier: "NONE".into(), direction: "ANY".into(),
            map_type: "KEYBOARD".into(), active: true, ..Default::default() }
    }
}

pub fn kmi_args_as_data(kmi: &KeyMapItem) -> String {
    let mut s = vec![
        format!("\"type\": '{}'", kmi.type_),
        format!("\"value\": '{}'", kmi.value),
    ];
    if kmi.any {
        s.push("\"any\": True".into());
    } else {
        for (attr, modifier) in [("shift", kmi.shift), ("ctrl", kmi.ctrl), ("alt", kmi.alt),
                                 ("oskey", kmi.oskey), ("hyper", kmi.hyper)] {
            if modifier != 0 {
                s.push(format!("\"{attr}\": {}", if modifier == -1 { "-1" } else { "True" }));
            }
        }
    }
    if !kmi.key_modifier.is_empty() && kmi.key_modifier != "NONE" {
        s.push(format!("\"key_modifier\": '{}'", kmi.key_modifier));
    }
    if !kmi.direction.is_empty() && kmi.direction != "ANY" {
        s.push(format!("\"direction\": '{}'", kmi.direction));
    }
    if kmi.repeat
        && ((kmi.map_type == "KEYBOARD" && matches!(kmi.value.as_str(), "PRESS" | "ANY"))
            || kmi.map_type == "TEXTINPUT") {
        s.push("\"repeat\": True".into());
    }
    format!("{{{}}}", s.join(", "))
}

fn kmi_properties_to_lines_recursive(
    level: usize,
    properties: &[(String, PropValue, bool)],
    lines: &mut Vec<String>,
) -> Result<(), String> {
    for (pname, value, is_set) in properties {
        if pname == "rna_type" { continue; }
        if let PropValue::Nested(nested) = value {
            let mut lines_test = Vec::new();
            kmi_properties_to_lines_recursive(level + 2, nested, &mut lines_test)?;
            if !lines_test.is_empty() {
                lines.push("(".into());
                lines.push(format!("\"{pname}\",\n"));
                lines.push(format!("{}[", indent(level + 3)));
                lines.extend(lines_test);
                lines.push("],\n".into());
                lines.push(format!("{}),\n{}", indent(level + 3), indent(level + 2)));
            }
        } else if *is_set {
            lines.push(format!("(\"{pname}\", {}),\n{}", string_value(value)?, indent(level + 2)));
        }
    }
    Ok(())
}

fn kmi_properties_to_lines(level: usize, props: &Option<Vec<(String, PropValue, bool)>>,
    lines: &mut Vec<String>) -> Result<(), String> {
    let Some(props) = props else { return Ok(()) };
    let mut lines_test = vec![format!("\"properties\":\n{}[", indent(level + 1))];
    kmi_properties_to_lines_recursive(level, props, &mut lines_test)?;
    if lines_test.len() > 1 {
        lines_test.push("],\n".into());
        lines.extend(lines_test);
    }
    Ok(())
}

fn kmi_attrs_or_none(level: usize, kmi: &KeyMapItem) -> Result<Option<String>, String> {
    let mut lines = Vec::new();
    kmi_properties_to_lines(level + 1, &kmi.properties, &mut lines)?;
    if !kmi.active {
        lines.push(format!("{}\"active\":False,\n", indent(level)));
    }
    if lines.is_empty() { Ok(None) } else { Ok(Some(lines.concat())) }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeyMap {
    pub name: String,
    pub space_type: String,
    pub region_type: String,
    pub is_modal: bool,
    pub is_user_modified: bool,
    pub keymap_items: Vec<KeyMapItem>,
}

#[derive(Debug, Clone, Default)]
pub struct KeyConfig {
    pub name: String,
    pub keymaps: Vec<KeyMap>,
}

/// `keyconfig_merge`: kc1 takes priority; returns `(keymap, source_index)`
/// where source 0 = kc1, 1 = kc2.
pub fn keyconfig_merge<'a>(kc1: &'a KeyConfig, kc2: &'a KeyConfig, same: bool)
    -> Vec<(&'a KeyMap, usize)> {
    let kc1_names: Vec<&str> = kc1.keymaps.iter().map(|km| km.name.as_str()).collect();
    let mut merged: Vec<(&KeyMap, usize)> = kc1.keymaps.iter().map(|km| (km, 0)).collect();
    if !same {
        merged.extend(kc2.keymaps.iter()
            .filter(|km| !kc1_names.contains(&km.name.as_str()))
            .map(|km| (km, 1)));
    }
    merged
}

/// `keyconfig_export_as_data`: renders the exported Python file text.
/// `user`/`kc`/`default_is_kc` stand in for wm.keyconfigs; `version_file`
/// for `bpy.app.version_file`.
pub fn keyconfig_export_as_data(
    user: &KeyConfig,
    kc: &KeyConfig,
    default_is_kc: bool,
    version_file: (u32, u32, u32),
    all_keymaps: bool,
) -> Result<String, String> {
    let edited = KeyConfig {
        name: String::new(),
        keymaps: user.keymaps.iter()
            .filter(|km| all_keymaps || km.is_user_modified).cloned().collect(),
    };
    let mut export_keymaps: Vec<KeyMap> = if default_is_kc {
        keyconfig_merge(&edited, &edited, true).into_iter().map(|(km, _)| km.clone()).collect()
    } else {
        keyconfig_merge(&edited, kc, false).into_iter().map(|(km, _)| km.clone()).collect()
    };
    export_keymaps.sort_by(|a, b| a.name.cmp(&b.name));

    let mut fw = String::new();
    fw.push_str(&format!("keyconfig_version = {version_file:?}\n"));
    fw.push_str("keyconfig_data = \\\n[");
    for km in &export_keymaps {
        fw.push('(');
        fw.push_str(&format!("\"{}\",\n", km.name));
        fw.push_str(&format!("{}{{", indent(2)));
        fw.push_str(&format!("\"space_type\": '{}'", km.space_type));
        fw.push_str(&format!(", \"region_type\": '{}'", km.region_type));
        if km.is_modal { fw.push_str(", \"modal\": True"); }
        fw.push_str("},\n");
        fw.push_str(&format!("{}{{", indent(2)));
        fw.push_str("\"items\":\n");
        fw.push_str(&format!("{}[", indent(3)));
        for kmi in &km.keymap_items {
            let kmi_id = if km.is_modal { &kmi.propvalue } else { &kmi.idname };
            fw.push('(');
            let kmi_args = kmi_args_as_data(kmi);
            let kmi_data = kmi_attrs_or_none(4, kmi)?;
            fw.push_str(&format!("\"{kmi_id}\""));
            if kmi_data.is_none() {
                fw.push_str(", ");
            } else {
                fw.push_str(&format!(",\n{}", indent(5)));
            }
            fw.push_str(&kmi_args);
            match &kmi_data {
                None => fw.push_str(", None),\n"),
                Some(data) => {
                    fw.push_str(",\n");
                    fw.push_str(&format!("{}{{", indent(5)));
                    fw.push_str(data);
                    fw.push_str(&indent(6));
                    fw.push_str(&format!("}},\n{}", indent(5)));
                    fw.push_str("),\n");
                }
            }
            fw.push_str(&indent(4));
        }
        fw.push_str(&format!("],\n{}", indent(3)));
        fw.push_str(&format!("}},\n{}", indent(2)));
        fw.push_str(&format!("),\n{}", indent(1)));
    }
    fw.push_str("]\n\n\n");
    fw.push_str("if __name__ == \"__main__\":\n");
    fw.push_str("    # Only add keywords that are supported.\n");
    fw.push_str("    from bpy.app import version as blender_version\n");
    fw.push_str("    keywords = {}\n");
    fw.push_str("    if blender_version >= (2, 92, 0):\n");
    fw.push_str("        keywords[\"keyconfig_version\"] = keyconfig_version\n");
    fw.push_str("    import os\n");
    fw.push_str("    from bl_keymap_utils.io import keyconfig_import_from_data\n");
    fw.push_str("    keyconfig_import_from_data(\n");
    fw.push_str("        os.path.splitext(os.path.basename(__file__))[0],\n");
    fw.push_str("        keyconfig_data,\n");
    fw.push_str("        **keywords,\n");
    fw.push_str("    )\n");
    Ok(fw)
}

// Import -------------------------------------------------------------------

/// Parsed keyconfig data: `(km_name, km_args, items)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeyMapData {
    pub name: String,
    pub space_type: String,
    pub region_type: String,
    pub modal: bool,
    pub items: Vec<KeyMapItemData>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeyMapItemData {
    pub idname: String,
    pub args: HashMap<String, PropValue>,
    pub active: Option<bool>,
    /// `(attr, value)` list; nested lists via `PropValue::Nested`-like pairs
    /// encoded as `Tuple` is not used — nested property lists are
    /// `PropValue::Nested` with is_set=true.
    pub properties: Option<Vec<(String, PropValue)>>,
}

/// `_init_properties_from_data` over a property bag; warnings collected
/// instead of printed. Unknown attributes warn like upstream.
pub fn init_properties_from_data(
    base_props: &mut HashMap<String, PropValue>,
    known_attrs: &[&str],
    base_value: &[(String, PropValue)],
    class_name: &str,
    warnings: &mut Vec<String>,
) {
    for (attr, value) in base_value {
        if let PropValue::Nested(nested) = value {
            base_props.remove(attr); // property_unset
            let mut sub: HashMap<String, PropValue> = HashMap::new();
            let pairs: Vec<(String, PropValue)> =
                nested.iter().map(|(n, v, _)| (n.clone(), v.clone())).collect();
            init_properties_from_data(&mut sub, known_attrs, &pairs, class_name, warnings);
            base_props.insert(attr.clone(), PropValue::Nested(
                sub.into_iter().map(|(n, v)| (n, v, true)).collect()));
        } else if known_attrs.contains(&attr.as_str()) || known_attrs.is_empty() {
            base_props.insert(attr.clone(), value.clone());
        } else {
            warnings.push(format!("Warning: property '{attr}' not found in item '{class_name}'"));
        }
    }
}

pub fn keymap_init_from_data(km: &mut KeyMap, km_items: &[KeyMapItemData], is_modal: bool,
    warnings: &mut Vec<String>) {
    for item in km_items {
        let get_str = |key: &str| match item.args.get(key) {
            Some(PropValue::Str(s)) => s.clone(),
            _ => String::new(),
        };
        let get_bool = |key: &str| matches!(item.args.get(key), Some(PropValue::Bool(true)));
        let get_mod = |key: &str| match item.args.get(key) {
            Some(PropValue::Bool(true)) => 1,
            Some(PropValue::Int(i)) => *i as i32,
            _ => 0,
        };
        let mut kmi = KeyMapItem::new(&item.idname, &get_str("type"), &get_str("value"));
        if is_modal { kmi.propvalue = item.idname.clone(); }
        kmi.any = get_bool("any");
        kmi.shift = get_mod("shift"); kmi.ctrl = get_mod("ctrl");
        kmi.alt = get_mod("alt"); kmi.oskey = get_mod("oskey"); kmi.hyper = get_mod("hyper");
        let km_mod = get_str("key_modifier");
        if !km_mod.is_empty() { kmi.key_modifier = km_mod; }
        let dir = get_str("direction");
        if !dir.is_empty() { kmi.direction = dir; }
        kmi.repeat = get_bool("repeat");
        if item.active == Some(false) { kmi.active = false; }
        if let Some(props) = &item.properties {
            let mut bag = HashMap::new();
            init_properties_from_data(&mut bag, &[], props, &item.idname, warnings);
            kmi.properties = Some(bag.into_iter().map(|(n, v)| (n, v, true)).collect());
        }
        km.keymap_items.push(kmi);
    }
}

pub fn keyconfig_init_from_data(kc: &mut KeyConfig, keyconfig_data: &[KeyMapData],
    warnings: &mut Vec<String>) {
    for data in keyconfig_data {
        let mut km = KeyMap {
            name: data.name.clone(), space_type: data.space_type.clone(),
            region_type: data.region_type.clone(), is_modal: data.modal,
            ..Default::default()
        };
        keymap_init_from_data(&mut km, &data.items, data.modal, warnings);
        kc.keymaps.push(km);
    }
}

/// `keyconfig_import_from_data`: versioning update is caller-supplied.
pub fn keyconfig_import_from_data<F>(
    name: &str,
    keyconfig_data: Vec<KeyMapData>,
    keyconfig_version: Option<(u32, u32, u32)>,
    update: &mut F,
    warnings: &mut Vec<String>,
) -> KeyConfig
where F: FnMut(Vec<KeyMapData>, (u32, u32, u32)) -> Vec<KeyMapData> {
    let data = match keyconfig_version {
        Some(v) => update(keyconfig_data, v),
        None => keyconfig_data,
    };
    let mut kc = KeyConfig { name: name.into(), keymaps: Vec::new() };
    keyconfig_init_from_data(&mut kc, &data, warnings);
    kc
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repr_and_args() {
        assert_eq!(round_float_32(0.1), 0.1f32 as f64);
        assert_eq!(repr_f32(1.5), "1.5");
        let mut kmi = KeyMapItem::new("wm.save", "S", "PRESS");
        kmi.ctrl = 1; kmi.shift = -1; kmi.repeat = true;
        assert_eq!(kmi_args_as_data(&kmi),
            "{\"type\": 'S', \"value\": 'PRESS', \"shift\": -1, \"ctrl\": True, \"repeat\": True}");
    }
    #[test]
    fn export_import_roundtrip_shape() {
        let mut km = KeyMap { name: "Window".into(), space_type: "EMPTY".into(),
            region_type: "WINDOW".into(), is_user_modified: true, ..Default::default() };
        km.keymap_items.push(KeyMapItem::new("wm.save", "S", "PRESS"));
        let user = KeyConfig { name: "user".into(), keymaps: vec![km] };
        let text = keyconfig_export_as_data(&user, &user, true, (4, 2, 0), false).unwrap();
        assert!(text.starts_with("keyconfig_version = (4, 2, 0)\n"));
        assert!(text.contains("\"Window\""));
        assert!(text.contains("keyconfig_import_from_data("));

        let mut warnings = Vec::new();
        let kc = keyconfig_import_from_data("mine", vec![KeyMapData {
            name: "Window".into(), space_type: "EMPTY".into(), region_type: "WINDOW".into(),
            modal: false,
            items: vec![KeyMapItemData { idname: "wm.save".into(),
                args: HashMap::from([("type".into(), PropValue::Str("S".into())),
                                     ("value".into(), PropValue::Str("PRESS".into()))]),
                active: Some(false), properties: None }],
        }], Some((0, 0, 0)), &mut |d, _| d, &mut warnings);
        assert_eq!(kc.keymaps[0].keymap_items[0].type_, "S");
        assert!(!kc.keymaps[0].keymap_items[0].active);
    }
    #[test]
    fn merge_priority() {
        let kc1 = KeyConfig { name: "a".into(), keymaps: vec![
            KeyMap { name: "Window".into(), ..Default::default() }] };
        let kc2 = KeyConfig { name: "b".into(), keymaps: vec![
            KeyMap { name: "Window".into(), ..Default::default() },
            KeyMap { name: "Screen".into(), ..Default::default() }] };
        let merged = keyconfig_merge(&kc1, &kc2, false);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[1].0.name, "Screen");
    }
}
