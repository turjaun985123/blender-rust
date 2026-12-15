//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_keyconfig.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Keyconfig preferences: per-keyconfig pref storage, RNA type registry and keymap item filtering.
//! Omissions: UserDef/wmKeyMap DNA and RNA extension; prefs and keymaps are local records.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_keyconfig.h";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmKeyConfigPref {
    pub idname: String,
    pub select_mouse: i32,
    pub properties: HashMap<String, String>,
}
#[derive(Clone, Debug, Default)]
pub struct UserDef {
    pub keyconfig_prefs: Vec<WmKeyConfigPref>,
    pub select_mouse: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmKeyConfigPrefTypeRuntime {
    pub idname: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmKeyMapItem {
    pub idname: String,
    pub is_user_defined: bool,
    pub is_user_modified: bool,
}
#[derive(Clone, Debug, Default)]
pub struct WmKeyMap {
    pub idname: String,
    pub items: Vec<WmKeyMapItem>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WmKeyConfigFilterItemParams {
    pub check_item: bool,
    pub check_diff_item_add: bool,
    pub check_diff_item_remove: bool,
}
pub const WM_KEY_CONFIG_FILTER_ITEM_ALL: WmKeyConfigFilterItemParams =
    WmKeyConfigFilterItemParams { check_item: true, check_diff_item_add: true,
        check_diff_item_remove: true };

pub fn bke_keyconfig_pref_ensure<'a>(userdef: &'a mut UserDef, kc_idname: &str)
    -> &'a mut WmKeyConfigPref
{
    if let Some(index) = userdef.keyconfig_prefs.iter().position(|p| p.idname == kc_idname) {
        return &mut userdef.keyconfig_prefs[index];
    }
    userdef.keyconfig_prefs.push(WmKeyConfigPref {
        idname: kc_idname.to_string(), ..WmKeyConfigPref::default() });
    userdef.keyconfig_prefs.last_mut().unwrap()
}

#[derive(Default)]
pub struct KeyConfigPrefTypeRegistry {
    pub types: Vec<WmKeyConfigPrefTypeRuntime>,
}
impl KeyConfigPrefTypeRegistry {
    pub fn init(&mut self) { self.types.clear(); }
    pub fn free(&mut self) { self.types.clear(); }
    pub fn add(&mut self, runtime: WmKeyConfigPrefTypeRuntime) {
        if self.find(&runtime.idname).is_none() { self.types.push(runtime); }
    }
    pub fn remove(&mut self, idname: &str) {
        self.types.retain(|t| t.idname != idname);
    }
    pub fn find(&self, idname: &str) -> Option<&WmKeyConfigPrefTypeRuntime> {
        self.types.iter().find(|t| t.idname == idname)
    }
}
pub fn bke_keyconfig_pref_set_select_mouse(userdef: &mut UserDef, value: i32, override_: bool) {
    if override_ || userdef.select_mouse == 0 {
        userdef.select_mouse = value;
    }
    for pref in &mut userdef.keyconfig_prefs {
        if override_ { pref.select_mouse = value; }
    }
}
/// Filter (and optionally remove) keymap items matching `filter_fn`,
/// honouring which item classes the params ask to check.
pub fn bke_keyconfig_keymap_filter_item(
    keymap: &mut WmKeyMap,
    params: &WmKeyConfigFilterItemParams,
    mut filter_fn: impl FnMut(&WmKeyMapItem) -> bool,
) {
    keymap.items.retain(|item| {
        let checked = (params.check_item && !item.is_user_defined)
            || (params.check_diff_item_add && item.is_user_defined)
            || (params.check_diff_item_remove && item.is_user_modified);
        !(checked && filter_fn(item))
    });
}
pub fn bke_keyconfig_pref_filter_items(
    keymaps: &mut [WmKeyMap],
    params: &WmKeyConfigFilterItemParams,
    mut filter_fn: impl FnMut(&WmKeyMapItem) -> bool,
) {
    for keymap in keymaps {
        bke_keyconfig_keymap_filter_item(keymap, params, &mut filter_fn);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prefs_and_filter() {
        let mut userdef = UserDef::default();
        bke_keyconfig_pref_ensure(&mut userdef, "Blender").select_mouse = 1;
        assert_eq!(bke_keyconfig_pref_ensure(&mut userdef, "Blender").select_mouse, 1);
        assert_eq!(userdef.keyconfig_prefs.len(), 1);
        let mut keymap = WmKeyMap { idname: "3D View".into(), items: vec![
            WmKeyMapItem { idname: "view3d.select".into(), ..Default::default() },
            WmKeyMapItem { idname: "custom.op".into(), is_user_defined: true,
                ..Default::default() },
        ] };
        let params = WmKeyConfigFilterItemParams { check_item: true,
            check_diff_item_add: false, check_diff_item_remove: false };
        bke_keyconfig_keymap_filter_item(&mut keymap, &params, |_| true);
        assert_eq!(keymap.items.len(), 1);
        assert_eq!(keymap.items[0].idname, "custom.op");
    }
}
