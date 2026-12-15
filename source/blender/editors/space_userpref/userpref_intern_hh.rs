//! Internal declarations shared inside the preferences space:
//! panel/operator registration hooks and the runtime search state.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_userpref/userpref_intern.hh";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written";

// DNA eUserPref_Section values used by the runtime state sizing.
pub const USER_SECTION_DEVELOPER_TOOLS: usize = 18;
pub const USER_SECTION_ASSETS: usize = 19;

/// Registration entry points defined by sibling translation units.
pub const INTERNAL_EXPORTS: &[&str] = &[
    "userpref_panels_register",
    "userpref_asset_libraries_panel_draw",
    "userpref_ui_asset_libraries_count",
    "PREFERENCES_OT_start_filter",
    "PREFERENCES_OT_clear_filter",
];

/// Runtime-only state of the preferences space.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpaceUserPrefRuntime {
    /// Filter text for the property search.
    pub search_string: String,
    /// Per-tab search results, in tab order; only meaningful while a
    /// search string is set. Sized at twice the developer-tools
    /// section index, as in the original.
    pub tab_search_results: [bool; USER_SECTION_DEVELOPER_TOOLS * 2],
}

impl Default for SpaceUserPrefRuntime {
    fn default() -> Self {
        Self {
            search_string: String::new(),
            tab_search_results: [false; USER_SECTION_DEVELOPER_TOOLS * 2],
        }
    }
}

impl SpaceUserPrefRuntime {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn tab_has_search_result(&self, index: usize) -> bool {
        self.tab_search_results[index]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn runtime_defaults() {
        let rt = SpaceUserPrefRuntime::new();
        assert!(rt.search_string.is_empty());
        assert_eq!(rt.tab_search_results.len(), 36);
        assert!(!rt.tab_has_search_result(0));
        assert_eq!(INTERNAL_EXPORTS.len(), 5);
    }
}
