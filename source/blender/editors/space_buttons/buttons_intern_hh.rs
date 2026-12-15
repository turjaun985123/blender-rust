//! Internal declarations for the Properties (buttons) editor.
//! Original: `source/blender/editors/space_buttons/buttons_intern.hh` (104 lines).
//! STATUS: written — runtime/context structs and declaration table modelled;
//! omitted: live RNA pointer types (stand-ins used).
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_buttons/buttons_intern.hh";
pub const ORIGINAL_LINES: u32 = 104;
pub const STATUS: &str = "written";
// Verified: UI_MAX_NAME_STR = 256; DNA_space_enums.h SB_PIN_CONTEXT = 1<<1.
pub const UI_MAX_NAME_STR: usize = 256;
pub const SB_PIN_CONTEXT: u32 = 1 << 1;
pub const CONTEXT_PATH_MAX: usize = 8; // ButsContextPath ptr[8]

/// PointerRNA stand-in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PointerStandIn { pub type_name: String, pub data_id: Option<String> }
impl PointerStandIn {
    pub fn new(type_name: &str, data_id: Option<&str>) -> Self {
        Self { type_name: type_name.into(), data_id: data_id.map(str::to_string) }
    }
    pub fn is_null(&self) -> bool { self.type_name.is_empty() }
}

/// SpaceProperties_Runtime.
#[derive(Clone, Debug, Default)]
pub struct SpacePropertiesRuntime {
    pub search_string: String,
    /// Bit per tab (tab order): tab has properties matching the filter.
    /// Only valid when search_string is non-empty.
    pub tab_search_results: Vec<bool>,
}
impl SpacePropertiesRuntime {
    pub fn set_search(&mut self, s: &str) {
        // Fixed char buffer upstream: truncate to UI_MAX_NAME_STR-1 bytes worth.
        self.search_string = s.chars().take(UI_MAX_NAME_STR - 1).collect();
        if self.search_string.is_empty() { self.tab_search_results.clear(); }
    }
    pub fn filtering(&self) -> bool { !self.search_string.is_empty() }
    pub fn tab_matches(&self, tab: usize) -> bool {
        !self.filtering() || self.tab_search_results.get(tab).copied().unwrap_or(false)
    }
    pub fn record_tab_results(&mut self, results: Vec<bool>) {
        if self.filtering() { self.tab_search_results = results; }
    }
}

/// ButsContextPath: fixed 8-deep pointer path plus flags.
#[derive(Clone, Debug, Default)]
pub struct ButsContextPath {
    pub ptr: Vec<PointerStandIn>, pub flag: i32, pub collection_ctx: i32,
}
impl ButsContextPath {
    pub fn push(&mut self, p: PointerStandIn) -> bool {
        if self.ptr.len() >= CONTEXT_PATH_MAX { return false; }
        self.ptr.push(p); true
    }
    pub fn len(&self) -> usize { self.ptr.len() }
    pub fn is_empty(&self) -> bool { self.ptr.is_empty() }
    pub fn leaf(&self) -> Option<&PointerStandIn> { self.ptr.last() }
    pub fn contains_type(&self, type_name: &str) -> bool {
        self.ptr.iter().any(|p| p.type_name == type_name)
    }
    pub fn clear(&mut self) { self.ptr.clear(); self.flag = 0; self.collection_ctx = 0; }
}

/// ButsTextureUser (list node upstream; Vec entry here).
#[derive(Clone, Debug, PartialEq)]
pub struct ButsTextureUser {
    pub id_name: Option<String>, pub ptr: PointerStandIn,
    pub prop_name: Option<String>, pub node_tree: Option<String>,
    pub node: Option<String>, pub socket: Option<String>,
    pub category: Option<&'static str>, pub icon: i32,
    pub name: Option<String>, pub index: i32,
}
impl Default for ButsTextureUser {
    fn default() -> Self { Self { id_name: None, ptr: PointerStandIn::default(),
        prop_name: None, node_tree: None, node: None, socket: None,
        category: None, icon: 0, name: None, index: 0 } }
}

/// ButsContextTexture.
#[derive(Clone, Debug, Default)]
pub struct ButsContextTexture {
    pub users: Vec<ButsTextureUser>,
    pub texture_name: Option<String>,
    pub active_index: Option<usize>,
}
impl ButsContextTexture {
    pub fn add_user(&mut self, user: ButsTextureUser) -> usize {
        self.users.push(user); self.users.len() - 1
    }
    pub fn set_active(&mut self, index: usize) -> bool {
        if index >= self.users.len() { return false; }
        self.active_index = Some(index); true
    }
    pub fn active_user(&self) -> Option<&ButsTextureUser> {
        self.active_index.and_then(|i| self.users.get(i))
    }
}

/// Internal entry points declared in the header, by defining unit.
pub const INTERNAL_FUNCTIONS: &[(&str, &str)] = &[
    ("buttons_context_compute", "buttons_context.cc"),
    ("buttons_context", "buttons_context.cc"),
    ("buttons_context_register", "buttons_context.cc"),
    ("buttons_context_id_path", "buttons_context.cc"),
    ("buttons_texture_context_compute", "buttons_texture.cc"),
    ("BUTTONS_OT_start_filter", "buttons_ops.cc"),
    ("BUTTONS_OT_clear_filter", "buttons_ops.cc"),
    ("BUTTONS_OT_toggle_pin", "buttons_ops.cc"),
    ("BUTTONS_OT_file_browse", "buttons_ops.cc"),
    ("BUTTONS_OT_directory_browse", "buttons_ops.cc"), // differs only by WM_FILESEL_DIRECTORY
    ("BUTTONS_OT_context_menu", "buttons_ops.cc"),
];
pub fn defining_unit(symbol: &str) -> Option<&'static str> {
    INTERNAL_FUNCTIONS.iter().find(|(s, _)| *s == symbol).map(|(_, u)| *u)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn search_truncates_and_gates_tabs() {
        let mut rt = SpacePropertiesRuntime::default();
        rt.record_tab_results(vec![true]);
        assert!(rt.tab_search_results.is_empty()); // invalid without search text
        rt.set_search(&"x".repeat(400));
        assert_eq!(rt.search_string.chars().count(), UI_MAX_NAME_STR - 1);
        rt.record_tab_results(vec![false, true]);
        assert!(!rt.tab_matches(0) && rt.tab_matches(1) && !rt.tab_matches(9));
        rt.set_search("");
        assert!(rt.tab_matches(0));
    }
    #[test] fn path_capacity() {
        let mut p = ButsContextPath::default();
        for i in 0..CONTEXT_PATH_MAX { assert!(p.push(PointerStandIn::new(&format!("T{i}"), None))); }
        assert!(!p.push(PointerStandIn::new("overflow", None)));
        assert!(p.contains_type("T3"));
    }
    #[test] fn decl_table() {
        assert_eq!(defining_unit("BUTTONS_OT_directory_browse"), Some("buttons_ops.cc"));
        assert_eq!(defining_unit("nope"), None);
    }
}
