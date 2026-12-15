//! User-preferences editor interface: operator registration, tab list
//! and per-tab search-result queries, the search string, and asset
//! library creation/removal/active selection. Preference data is a
//! stand-in table; search matching and library bookkeeping are real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_userpref.hh";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written-partial: preference RNA/UI execution recorded as actions";

#[derive(Clone, Debug, PartialEq)]
pub enum UserPrefAction {
    RegisterOperator(&'static str),
    AssetLibraryAdded { name: String },
    AssetLibraryRemoved { name: String },
}

pub const USERPREF_OPERATORS: &[&str] = &[
    "PREFERENCES_OT_addon_enable", "PREFERENCES_OT_addon_disable",
    "PREFERENCES_OT_addon_refresh", "PREFERENCES_OT_addon_install",
    "PREFERENCES_OT_addon_remove", "PREFERENCES_OT_keyconfig_activate",
    "PREFERENCES_OT_keyconfig_import", "PREFERENCES_OT_keyconfig_export",
    "PREFERENCES_OT_keyconfig_remove", "PREFERENCES_OT_keyconfig_test",
    "PREFERENCES_OT_theme_install", "PREFERENCES_OT_copy_prev",
    "PREFERENCES_OT_studiolight_install", "PREFERENCES_OT_studiolight_uninstall",
    "PREFERENCES_OT_studiolight_refresh", "PREFERENCES_OT_autoexec_path_add",
    "PREFERENCES_OT_autoexec_path_remove", "PREFERENCES_OT_asset_library_add",
    "PREFERENCES_OT_asset_library_remove", "PREFERENCES_OT_app_template_install",
    "PREFERENCES_OT_app_template_enable", "PREFERENCES_OT_save_userpref",
    "PREFERENCES_OT_read_userpref", "PREFERENCES_OT_reset_default_theme",
    "PREFERENCES_OT_reset_default_view",
];
pub fn operatortypes_userpref() -> Vec<UserPrefAction> {
    USERPREF_OPERATORS.iter().map(|id| UserPrefAction::RegisterOperator(id)).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum UserPrefTab {
    Interface = 0, Viewport, Lights, Editing, Animation, Extensions,
    Input, Navigation, Keymap, System, SaveLoad, FilePaths, Themes,
    Experimental, Developer,
}
pub const USERPREF_TABS: &[UserPrefTab] = &[
    UserPrefTab::Interface, UserPrefTab::Viewport, UserPrefTab::Lights,
    UserPrefTab::Editing, UserPrefTab::Animation, UserPrefTab::Extensions,
    UserPrefTab::Input, UserPrefTab::Navigation, UserPrefTab::Keymap,
    UserPrefTab::System, UserPrefTab::SaveLoad, UserPrefTab::FilePaths,
    UserPrefTab::Themes, UserPrefTab::Experimental, UserPrefTab::Developer,
];
impl UserPrefTab {
    pub fn name(self) -> &'static str {
        match self {
            Self::Interface => "Interface", Self::Viewport => "Viewport",
            Self::Lights => "Lights", Self::Editing => "Editing",
            Self::Animation => "Animation", Self::Extensions => "Extensions",
            Self::Input => "Input", Self::Navigation => "Navigation",
            Self::Keymap => "Keymap", Self::System => "System",
            Self::SaveLoad => "Save & Load", Self::FilePaths => "File Paths",
            Self::Themes => "Themes", Self::Experimental => "Experimental",
            Self::Developer => "Developer",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SpaceUserPref {
    pub active_tab: i32,
    pub search_string: String,
    /// Searchable labels per tab index.
    pub tab_labels: Vec<Vec<String>>,
    pub show_developer: bool,
    pub show_experimental: bool,
}
impl SpaceUserPref {
    pub fn tabs_list(&self) -> Vec<i32> {
        USERPREF_TABS.iter()
            .filter(|tab| match tab {
                UserPrefTab::Developer => self.show_developer,
                UserPrefTab::Experimental => self.show_experimental,
                _ => true,
            })
            .map(|tab| *tab as i32)
            .collect()
    }
    pub fn search_string_set(&mut self, value: &str) {
        self.search_string = value.to_string();
    }
    pub fn search_string_length(&self) -> usize { self.search_string.chars().count() }
    pub fn search_string_get(&self) -> &str { &self.search_string }
    /// A tab has a search result when the (case-insensitive) search
    /// string matches any of its labels; empty search matches all.
    pub fn tab_has_search_result(&self, index: i32) -> bool {
        if self.search_string.is_empty() { return true; }
        let needle = self.search_string.to_ascii_lowercase();
        self.tab_labels.get(index as usize)
            .map(|labels| labels.iter()
                .any(|l| l.to_ascii_lowercase().contains(&needle)))
            .unwrap_or(false)
    }
    pub fn tabs_with_search_results(&self) -> Vec<i32> {
        self.tabs_list().into_iter()
            .filter(|&i| self.tab_has_search_result(i)).collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum AssetLibraryAddType { Remote = 0, Local = 1 }
pub const CUSTOM_LIBRARY_TYPE_ITEMS: &[(AssetLibraryAddType, &str, &str)] = &[
    (AssetLibraryAddType::Remote, "REMOTE", "Remote"),
    (AssetLibraryAddType::Local, "LOCAL", "Local"),
];

#[derive(Clone, Debug, PartialEq)]
pub struct AssetLibrary {
    pub name: String,
    pub dirpath: String,
    pub library_type: AssetLibraryAddType,
    pub is_project_defined: bool,
    pub uuid: Option<String>,
    pub has_auth_token: bool,
}

#[derive(Clone, Debug, Default)]
pub struct AssetLibraries {
    pub libraries: Vec<AssetLibrary>,
    pub active_name: Option<String>,
}
impl AssetLibraries {
    pub fn new_library(&mut self, name: &str, dirpath: &str,
                       library_type: AssetLibraryAddType,
                       is_project_defined: bool, uuid: Option<String>,
                       has_auth_token: bool) -> Result<UserPrefAction, String> {
        if name.is_empty() { return Err("Asset library name is empty".into()); }
        if self.libraries.iter().any(|l| l.name == name) {
            return Err(format!("Asset library {name} already exists"));
        }
        if library_type == AssetLibraryAddType::Local && dirpath.is_empty() {
            return Err("Local asset library needs a directory path".into());
        }
        self.libraries.push(AssetLibrary { name: name.into(), dirpath: dirpath.into(),
            library_type, is_project_defined, uuid, has_auth_token });
        if self.active_name.is_none() {
            self.active_name = Some(name.into());
        }
        Ok(UserPrefAction::AssetLibraryAdded { name: name.into() })
    }
    pub fn remove(&mut self, name: &str) -> Option<UserPrefAction> {
        let pos = self.libraries.iter().position(|l| l.name == name)?;
        if self.libraries[pos].is_project_defined { return None; }
        self.libraries.remove(pos);
        if self.active_name.as_deref() == Some(name) {
            self.active_name = self.libraries.first().map(|l| l.name.clone());
        }
        Some(UserPrefAction::AssetLibraryRemoved { name: name.into() })
    }
    pub fn active_get(&self) -> Option<&AssetLibrary> {
        let name = self.active_name.as_ref()?;
        self.libraries.iter().find(|l| &l.name == name)
    }
    pub fn active_set(&mut self, name: &str) -> bool {
        if self.libraries.iter().any(|l| l.name == name) {
            self.active_name = Some(name.into());
            true
        } else { false }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_and_tabs() {
        let mut prefs = SpaceUserPref::default();
        prefs.tab_labels = vec![vec!["Resolution Scale".into()], vec!["Orbit Sensitivity".into()]];
        prefs.search_string_set("orbit");
        assert_eq!(prefs.search_string_length(), 5);
        assert!(!prefs.tab_has_search_result(0));
        assert!(prefs.tab_has_search_result(1));
        assert!(!prefs.tabs_list().contains(&(UserPrefTab::Developer as i32)));
    }
    #[test]
    fn asset_libraries() {
        let mut libs = AssetLibraries::default();
        libs.new_library("Mine", "/assets", AssetLibraryAddType::Local,
            false, None, false).unwrap();
        assert!(libs.new_library("Mine", "/x", AssetLibraryAddType::Local,
            false, None, false).is_err());
        assert_eq!(libs.active_get().map(|l| l.name.as_str()), Some("Mine"));
        assert!(libs.remove("Mine").is_some());
        assert!(libs.active_get().is_none());
    }
}
