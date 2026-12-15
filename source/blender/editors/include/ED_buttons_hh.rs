//! Properties editor (buttons) tabs, search string and outliner synchronisation.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_buttons.hh";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written-partial: tab/search logic over stand-ins; UI menu drawing recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "ScrArea"),
    ("struct", "SpaceProperties"),
    ("struct", "bContext"),
    ("struct", "PointerRNA"),
    ("struct", "Layout"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_buttons_tabs_list", signature: "Vector<eSpaceButtons_Context> ED_buttons_tabs_list(const SpaceProperties *sbuts, bool apply_filter = true)", category: "editor" },
    FunctionSpec { name: "ED_buttons_visible_tabs_menu", signature: "void ED_buttons_visible_tabs_menu(bContext *C, ui::Layout *layout, void *)", category: "menu" },
    FunctionSpec { name: "ED_buttons_navbar_menu", signature: "void ED_buttons_navbar_menu(bContext *C, ui::Layout *layout, void *)", category: "menu" },
    FunctionSpec { name: "ED_buttons_tab_has_search_result", signature: "bool ED_buttons_tab_has_search_result(SpaceProperties *sbuts, int index)", category: "editor" },
    FunctionSpec { name: "ED_buttons_search_string_set", signature: "void ED_buttons_search_string_set(SpaceProperties *sbuts, const char *value)", category: "editor" },
    FunctionSpec { name: "ED_buttons_search_string_length", signature: "int ED_buttons_search_string_length(SpaceProperties *sbuts)", category: "editor" },
    FunctionSpec { name: "ED_buttons_search_string_get", signature: "const char * ED_buttons_search_string_get(SpaceProperties *sbuts)", category: "editor" },
    FunctionSpec { name: "ED_buttons_should_sync_with_outliner", signature: "bool ED_buttons_should_sync_with_outliner(const bContext *C, const SpaceProperties *sbuts, ScrArea *area)", category: "editor" },
    FunctionSpec { name: "ED_buttons_set_context", signature: "void ED_buttons_set_context(const bContext *C, SpaceProperties *sbuts, PointerRNA *ptr, eSpaceButtons_Context context)", category: "editor" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Debug, Default)]
pub struct SpacePropertiesState { pub tabs: Vec<String>, pub active_tab: String,
    pub search: String, pub pinned: bool }
impl SpacePropertiesState {
    pub fn visible_tabs(&self, apply_filter: bool, matching: &[&str]) -> Vec<&str> {
        self.tabs.iter().map(|t| t.as_str())
            .filter(|t| !apply_filter || self.search.is_empty() || matching.contains(t))
            .collect()
    }
    pub fn tab_has_search_result(&self, index: usize, results: &[bool]) -> bool {
        !self.search.is_empty() && results.get(index).copied().unwrap_or(false)
    }
    pub fn set_search(&mut self, value: &str) { self.search = value.to_string(); }
    pub fn search_length(&self) -> i32 { self.search.chars().count() as i32 }
    /// Sync with outliner only when unpinned and not searching.
    pub fn should_sync_with_outliner(&self, has_active_object: bool) -> bool {
        !self.pinned && self.search.is_empty() && has_active_object
    }
    pub fn set_context(&mut self, context: &str) -> bool {
        if self.tabs.iter().any(|t| t == context) {
            self.active_tab = context.to_string(); true
        } else { false }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_buttons_tabs_list").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
