//! Key-config preferences: per-keyconfig property groups on the user
//! definition, the runtime preference-type registry, and item filtering.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/keyconfig.cc";
pub const ORIGINAL_LINES: u32 = 207;
pub const STATUS: &str = "written-partial: RNA/IDProperty runtime represented by a typed local property map; global registry is an owned struct instead of a process-global hash";

pub const WM_KEYCONFIG_STR_DEFAULT: &str = "Blender";

#[derive(Clone, Debug, PartialEq)]
pub enum IdPropertyValue {
    Int(i32),
    Float(f32),
    Bool(bool),
    String(String),
}

/// Property group attached to a key-config preference.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdPropertyGroup {
    pub name: String,
    pub properties: HashMap<String, IdPropertyValue>,
}

impl IdPropertyGroup {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), properties: HashMap::new() }
    }
    pub fn get_int(&self, name: &str) -> Option<i32> {
        match self.properties.get(name) {
            Some(IdPropertyValue::Int(v)) => Some(*v),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WmKeyConfigPref {
    pub idname: String,
    pub prop: Option<IdPropertyGroup>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WmKeyMapItem {
    pub idname: String,
    pub properties: Option<IdPropertyGroup>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmKeyMapDiffItem {
    pub add_item: Option<WmKeyMapItem>,
    pub remove_item: Option<WmKeyMapItem>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmKeyMap {
    pub items: Vec<WmKeyMapItem>,
    pub diff_items: Vec<WmKeyMapDiffItem>,
}

#[derive(Clone, Debug, Default)]
pub struct UserDef {
    pub user_keyconfig_prefs: Vec<WmKeyConfigPref>,
    pub user_keymaps: Vec<WmKeyMap>,
}

/// Find or create the preference entry for `kc_idname`, ensuring it has a
/// property group. Returns its index.
pub fn bke_keyconfig_pref_ensure(userdef: &mut UserDef, kc_idname: &str) -> usize {
    let index = match userdef.user_keyconfig_prefs.iter().position(|p| p.idname == kc_idname) {
        Some(i) => i,
        None => {
            userdef.user_keyconfig_prefs.push(WmKeyConfigPref {
                idname: kc_idname.to_string(),
                prop: None,
            });
            userdef.user_keyconfig_prefs.len() - 1
        }
    };
    let pref = &mut userdef.user_keyconfig_prefs[index];
    if pref.prop.is_none() {
        pref.prop = Some(IdPropertyGroup::new(kc_idname));
    }
    index
}

/// Runtime registration of a key-config preference type (RNA side).
#[derive(Clone, Debug, PartialEq)]
pub struct WmKeyConfigPrefTypeRuntime {
    pub idname: String,
}

/// Owned equivalent of the process-global preference-type hash.
#[derive(Clone, Debug, Default)]
pub struct KeyConfigPrefTypeRegistry {
    types: HashMap<String, WmKeyConfigPrefTypeRuntime>,
}

impl KeyConfigPrefTypeRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn find(&self, idname: &str, quiet: bool) -> Option<&WmKeyConfigPrefTypeRuntime> {
        if idname.is_empty() {
            if !quiet {
                eprintln!("search for empty keyconfig-pref");
            }
            return None;
        }
        let found = self.types.get(idname);
        if found.is_none() && !quiet {
            eprintln!("search for unknown keyconfig-pref '{idname}'");
        }
        found
    }

    pub fn add(&mut self, pref_type: WmKeyConfigPrefTypeRuntime) {
        self.types.insert(pref_type.idname.clone(), pref_type);
    }

    pub fn remove(&mut self, idname: &str) -> Option<WmKeyConfigPrefTypeRuntime> {
        self.types.remove(idname)
    }

    pub fn clear(&mut self) {
        self.types.clear();
    }

    pub fn len(&self) -> usize {
        self.types.len()
    }
    pub fn is_empty(&self) -> bool {
        self.types.is_empty()
    }
}

/// Versioning helper: record the select-mouse preference on the default
/// key-config, optionally overriding an existing value.
pub fn bke_keyconfig_pref_set_select_mouse(userdef: &mut UserDef, value: i32, override_: bool) {
    let index = bke_keyconfig_pref_ensure(userdef, WM_KEYCONFIG_STR_DEFAULT);
    let group = userdef.user_keyconfig_prefs[index].prop.as_mut().expect("ensured above");
    match group.properties.get_mut("select_mouse") {
        None => {
            group.properties.insert("select_mouse".to_string(), IdPropertyValue::Int(value));
        }
        Some(existing) => {
            if override_ {
                *existing = IdPropertyValue::Int(value);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WmKeyConfigFilterItemParams {
    pub check_diff_item_add: bool,
    pub check_diff_item_remove: bool,
    pub check_item: bool,
}

/// Remove every item (and diff item) for which `filter_fn` returns true.
/// Returns how many entries were removed.
pub fn bke_keyconfig_keymap_filter_item<F>(
    keymap: &mut WmKeyMap,
    params: &WmKeyConfigFilterItemParams,
    mut filter_fn: F,
) -> usize
where
    F: FnMut(&WmKeyMapItem) -> bool,
{
    let mut removed = 0;
    if params.check_diff_item_add || params.check_diff_item_remove {
        let before = keymap.diff_items.len();
        keymap.diff_items.retain(|diff| {
            let hit_add = params.check_diff_item_add
                && diff.add_item.as_ref().is_some_and(&mut filter_fn);
            let hit_remove = !hit_add
                && params.check_diff_item_remove
                && diff.remove_item.as_ref().is_some_and(&mut filter_fn);
            !(hit_add || hit_remove)
        });
        removed += before - keymap.diff_items.len();
    }
    if params.check_item {
        let before = keymap.items.len();
        keymap.items.retain(|item| !filter_fn(item));
        removed += before - keymap.items.len();
    }
    removed
}

pub fn bke_keyconfig_pref_filter_items<F>(
    userdef: &mut UserDef,
    params: &WmKeyConfigFilterItemParams,
    mut filter_fn: F,
) -> usize
where
    F: FnMut(&WmKeyMapItem) -> bool,
{
    let mut removed = 0;
    for keymap in &mut userdef.user_keymaps {
        removed += bke_keyconfig_keymap_filter_item(keymap, params, &mut filter_fn);
    }
    removed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &str) -> WmKeyMapItem {
        WmKeyMapItem { idname: name.to_string(), properties: None }
    }

    #[test]
    fn ensure_creates_once_with_group() {
        let mut userdef = UserDef::default();
        let a = bke_keyconfig_pref_ensure(&mut userdef, "Blender");
        let b = bke_keyconfig_pref_ensure(&mut userdef, "Blender");
        assert_eq!(a, b);
        assert_eq!(userdef.user_keyconfig_prefs.len(), 1);
        assert_eq!(userdef.user_keyconfig_prefs[a].prop.as_ref().unwrap().name, "Blender");
    }

    #[test]
    fn registry_round_trip() {
        let mut reg = KeyConfigPrefTypeRegistry::new();
        assert!(reg.find("Blender", true).is_none());
        assert!(reg.find("", true).is_none());
        reg.add(WmKeyConfigPrefTypeRuntime { idname: "Blender".into() });
        assert_eq!(reg.find("Blender", true).unwrap().idname, "Blender");
        assert!(reg.remove("Blender").is_some());
        assert!(reg.is_empty());
    }

    #[test]
    fn select_mouse_set_and_override() {
        let mut userdef = UserDef::default();
        bke_keyconfig_pref_set_select_mouse(&mut userdef, 1, false);
        bke_keyconfig_pref_set_select_mouse(&mut userdef, 2, false);
        let group = userdef.user_keyconfig_prefs[0].prop.as_ref().unwrap();
        assert_eq!(group.get_int("select_mouse"), Some(1));
        bke_keyconfig_pref_set_select_mouse(&mut userdef, 2, true);
        let group = userdef.user_keyconfig_prefs[0].prop.as_ref().unwrap();
        assert_eq!(group.get_int("select_mouse"), Some(2));
    }

    #[test]
    fn filter_items_and_diffs() {
        let mut keymap = WmKeyMap {
            items: vec![item("keep"), item("drop"), item("keep2")],
            diff_items: vec![
                WmKeyMapDiffItem { add_item: Some(item("drop")), remove_item: None },
                WmKeyMapDiffItem { add_item: None, remove_item: Some(item("keep")) },
                WmKeyMapDiffItem { add_item: Some(item("keep")), remove_item: Some(item("drop")) },
            ],
        };
        let params = WmKeyConfigFilterItemParams {
            check_diff_item_add: true,
            check_diff_item_remove: false,
            check_item: true,
        };
        let removed = bke_keyconfig_keymap_filter_item(&mut keymap, &params, |i| i.idname == "drop");
        assert_eq!(removed, 2);
        assert_eq!(keymap.items.len(), 2);
        assert_eq!(keymap.diff_items.len(), 2);

        let mut userdef = UserDef { user_keymaps: vec![keymap], ..Default::default() };
        let params = WmKeyConfigFilterItemParams {
            check_diff_item_add: false,
            check_diff_item_remove: true,
            check_item: false,
        };
        assert_eq!(bke_keyconfig_pref_filter_items(&mut userdef, &params, |i| i.idname == "drop"), 1);
    }
}
