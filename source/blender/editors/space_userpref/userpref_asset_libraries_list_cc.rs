//! Asset-library list for the preferences panel: built-in entries,
//! user libraries, and extension libraries grouped under repository
//! rows, plus the row/panel presentation decisions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_userpref/userpref_asset_libraries_list.cc";
pub const ORIGINAL_LINES: u32 = 332;
pub const STATUS: &str = "written-partial: tree-view/UI drawing is modeled as row data and decisions, not rendered";

// DNA asset library types and flags.
pub const ASSET_LIBRARY_LOCAL: i32 = 1;
pub const ASSET_LIBRARY_ALL: i32 = 2;
pub const ASSET_LIBRARY_ESSENTIALS: i32 = 3;
pub const ASSET_LIBRARY_CUSTOM: i32 = 100;
pub const ASSET_LIBRARY_DISABLED: i32 = 1 << 1;
pub const ASSET_LIBRARY_USE_REMOTE_URL: i32 = 1 << 2;
pub const ASSET_LIBRARY_PROJECT_DEFINED: i32 = 1 << 4;
pub const USER_EXTENSION_REPO_FLAG_DISABLED: i32 = 1 << 1;
pub const USER_EXTENSION_REPO_FLAG_ASSET_LIBRARIES_COLLAPSED: i32 = 1 << 6;
pub const FIXED_ITEMS_COUNT: usize = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserAssetLibrary {
    pub name: String,
    pub flag: i32,
    pub remote_url: String,
    /// Index of the extension repository owning this library, if any.
    pub extension_repo: Option<usize>,
    pub owner: LibraryOwner,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryOwner {
    User,
    Extension,
    Project,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtensionRepo {
    pub name: String,
    pub flag: i32,
}

/// One row of the UI list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnyAssetLibraryDefinition {
    pub library_type: i32,
    /// Index into the user libraries, when this row is one.
    pub user_library: Option<usize>,
    /// Index into the extension repositories, for repo rows and the
    /// extension libraries grouped under them.
    pub extension_repo: Option<usize>,
}

impl AnyAssetLibraryDefinition {
    pub fn is_extension_repo(&self) -> bool {
        self.user_library.is_none() && self.extension_repo.is_some()
    }
}

/// Build the UI list: All, Essentials, plain user libraries (remote
/// ones hidden unless the experimental flag is on), then extension
/// libraries grouped under a row per repository that has any.
pub fn userpref_ui_asset_libraries(
    libraries: &[UserAssetLibrary],
    repos: &[ExtensionRepo],
    use_remote_libraries: bool,
) -> Vec<AnyAssetLibraryDefinition> {
    let mut result = vec![
        AnyAssetLibraryDefinition { library_type: ASSET_LIBRARY_ALL, user_library: None, extension_repo: None },
        AnyAssetLibraryDefinition { library_type: ASSET_LIBRARY_ESSENTIALS, user_library: None, extension_repo: None },
    ];
    debug_assert_eq!(result.len(), FIXED_ITEMS_COUNT);
    let mut extension_libraries = Vec::new();
    for (i, lib) in libraries.iter().enumerate() {
        if !use_remote_libraries && lib.flag & ASSET_LIBRARY_USE_REMOTE_URL != 0 {
            continue;
        }
        if lib.extension_repo.is_some() {
            extension_libraries.push(i);
            continue;
        }
        result.push(AnyAssetLibraryDefinition {
            library_type: ASSET_LIBRARY_CUSTOM,
            user_library: Some(i),
            extension_repo: None,
        });
    }
    for (repo_index, _repo) in repos.iter().enumerate() {
        let mut has_repo_row = false;
        for &lib_index in &extension_libraries {
            if libraries[lib_index].extension_repo != Some(repo_index) {
                continue;
            }
            if !has_repo_row {
                result.push(AnyAssetLibraryDefinition {
                    library_type: ASSET_LIBRARY_CUSTOM,
                    user_library: None,
                    extension_repo: Some(repo_index),
                });
                has_repo_row = true;
            }
            result.push(AnyAssetLibraryDefinition {
                library_type: ASSET_LIBRARY_CUSTOM,
                user_library: Some(lib_index),
                extension_repo: Some(repo_index),
            });
        }
    }
    result
}

/// Row count without building the list when remote libraries are on.
pub fn userpref_ui_asset_libraries_count(
    libraries: &[UserAssetLibrary],
    repos: &[ExtensionRepo],
    use_remote_libraries: bool,
) -> usize {
    if use_remote_libraries {
        let mut count = libraries.len() + FIXED_ITEMS_COUNT;
        for (repo_index, _) in repos.iter().enumerate() {
            if libraries.iter().any(|l| l.extension_repo == Some(repo_index)) {
                count += 1;
            }
        }
        debug_assert_eq!(
            count,
            userpref_ui_asset_libraries(libraries, repos, use_remote_libraries).len()
        );
        count
    } else {
        userpref_ui_asset_libraries(libraries, repos, use_remote_libraries).len()
    }
}

pub fn userpref_ui_asset_libraries_index_from_user_library(
    libraries: &[UserAssetLibrary],
    repos: &[ExtensionRepo],
    use_remote_libraries: bool,
    user_library: usize,
) -> Option<usize> {
    userpref_ui_asset_libraries(libraries, repos, use_remote_libraries)
        .iter()
        .position(|l| l.user_library == Some(user_library))
}

/// Active user library, or `None` for built-in/repository rows and
/// out-of-range indices.
pub fn ed_userpref_asset_library_active_get(
    libraries: &[UserAssetLibrary],
    repos: &[ExtensionRepo],
    use_remote_libraries: bool,
    active: i32,
) -> Option<usize> {
    let list = userpref_ui_asset_libraries(libraries, repos, use_remote_libraries);
    if active < 0 || active as usize >= list.len() {
        return None;
    }
    list[active as usize].user_library
}

pub fn ed_userpref_asset_library_active_set(
    libraries: &[UserAssetLibrary],
    repos: &[ExtensionRepo],
    use_remote_libraries: bool,
    user_library: usize,
    active: &mut i32,
) {
    if let Some(index) = userpref_ui_asset_libraries_index_from_user_library(
        libraries, repos, use_remote_libraries, user_library,
    ) {
        *active = index as i32;
    }
}

/// Extension libraries only work while their repository is enabled.
pub fn asset_library_repo_is_disabled(
    definition: &AnyAssetLibraryDefinition,
    repos: &[ExtensionRepo],
) -> bool {
    definition
        .extension_repo
        .map(|i| repos[i].flag & USER_EXTENSION_REPO_FLAG_DISABLED != 0)
        .unwrap_or(false)
}

/// Project heading row: project name with its icon, when a project
/// is loaded.
pub fn asset_library_project_heading(project_name: Option<&str>) -> Option<(String, &'static str)> {
    project_name.map(|name| (name.to_string(), "PROJECT"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryRow {
    pub label: String,
    pub icon: &'static str,
    /// Grayed out (disabled repository, or the Built-In tag).
    pub active: bool,
    /// Editable (project-defined libraries are not).
    pub enabled: bool,
    pub built_in_tag: bool,
    pub error_icon: bool,
    /// Enabled checkbox state, for user libraries.
    pub enabled_checkbox: Option<bool>,
}

pub fn asset_library_list_item_row(
    definition: &AnyAssetLibraryDefinition,
    label: &str,
    libraries: &[UserAssetLibrary],
    repos: &[ExtensionRepo],
) -> LibraryRow {
    let lib = definition.user_library.map(|i| &libraries[i]);
    let is_remote = lib.map(|l| l.flag & ASSET_LIBRARY_USE_REMOTE_URL != 0).unwrap_or(false);
    let is_project = lib.map(|l| l.flag & ASSET_LIBRARY_PROJECT_DEFINED != 0).unwrap_or(false);
    let (icon, built_in_tag, enabled) = match lib {
        Some(l) => {
            let icon = if l.owner == LibraryOwner::Extension {
                "EXTENSION"
            } else if is_remote {
                "INTERNET"
            } else {
                "DISK_DRIVE"
            };
            (icon, false, !is_project)
        }
        None => ("NONE", true, true),
    };
    LibraryRow {
        label: label.to_string(),
        icon,
        active: !asset_library_repo_is_disabled(definition, repos),
        enabled,
        built_in_tag,
        error_icon: lib
            .map(|l| {
                l.flag & ASSET_LIBRARY_DISABLED == 0 && is_remote && l.remote_url.is_empty()
            })
            .unwrap_or(false),
        enabled_checkbox: lib.map(|l| l.flag & ASSET_LIBRARY_DISABLED == 0),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepoRow {
    pub label: String,
    pub active: bool,
    pub disabled_tag: bool,
    pub collapsed: bool,
}

pub fn asset_library_repo_item_row(
    definition: &AnyAssetLibraryDefinition,
    label: &str,
    repos: &[ExtensionRepo],
) -> RepoRow {
    let disabled = asset_library_repo_is_disabled(definition, repos);
    RepoRow {
        label: label.to_string(),
        active: !disabled,
        disabled_tag: disabled,
        collapsed: definition
            .extension_repo
            .map(|i| repos[i].flag & USER_EXTENSION_REPO_FLAG_ASSET_LIBRARIES_COLLAPSED != 0)
            .unwrap_or(false),
    }
}

/// Repo rows match by repository identity, not by (renamable) name.
pub fn asset_library_repo_matches(
    a: &AnyAssetLibraryDefinition,
    b: &AnyAssetLibraryDefinition,
) -> bool {
    a.is_extension_repo() && b.is_extension_repo() && a.extension_repo == b.extension_repo
}

/// Collapsing writes the flag; the RNA `show_expanded` property is
/// its inverse.
pub fn asset_library_repo_set_collapsed(repo: &mut ExtensionRepo, collapsed: bool) -> bool {
    if collapsed {
        repo.flag |= USER_EXTENSION_REPO_FLAG_ASSET_LIBRARIES_COLLAPSED;
    } else {
        repo.flag &= !USER_EXTENSION_REPO_FLAG_ASSET_LIBRARIES_COLLAPSED;
    }
    !collapsed
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanelDraw {
    pub list_title: &'static str,
    /// Add button: menu of types, or a plain local add.
    pub add_menu_enum: bool,
    pub add_type: Option<i32>,
    /// Remove button enabled only for user-owned libraries.
    pub remove_enabled: bool,
    pub remove_index: Option<usize>,
    pub show_project_settings_hint: bool,
    pub show_separator: bool,
    /// Settings for the active library are drawn (not for repo rows).
    pub draw_settings: bool,
    pub settings_enabled: bool,
}

pub fn userpref_asset_libraries_panel_draw(
    libraries: &[UserAssetLibrary],
    repos: &[ExtensionRepo],
    use_remote_libraries: bool,
    active: i32,
) -> PanelDraw {
    let list = userpref_ui_asset_libraries(libraries, repos, use_remote_libraries);
    let in_range = active >= 0 && (active as usize) < list.len();
    let active_lib = if in_range { list[active as usize].user_library } else { None };
    let owner = active_lib.map(|i| libraries[i].owner);
    let is_project = owner == Some(LibraryOwner::Project);
    let mut draw = PanelDraw {
        list_title: "Asset Libraries Preferences",
        add_menu_enum: use_remote_libraries,
        add_type: if use_remote_libraries { None } else { Some(ASSET_LIBRARY_LOCAL) },
        remove_enabled: owner == Some(LibraryOwner::User),
        remove_index: active_lib,
        show_project_settings_hint: false,
        show_separator: false,
        draw_settings: false,
        settings_enabled: false,
    };
    if !in_range {
        return draw;
    }
    if is_project {
        draw.show_project_settings_hint = true;
    } else {
        draw.show_separator = true;
    }
    if list[active as usize].is_extension_repo() {
        return draw;
    }
    draw.draw_settings = true;
    draw.settings_enabled = !is_project;
    draw
}

/// Operator invoked by the project-settings hint button.
pub const PROJECT_SETTINGS_OPERATOR: (&str, &str, &str) =
    ("SCREEN_OT_project_settings_show", "section", "Asset Libraries");

#[cfg(test)]
mod tests {
    use super::*;
    fn lib(name: &str, flag: i32, repo: Option<usize>, owner: LibraryOwner) -> UserAssetLibrary {
        UserAssetLibrary {
            name: name.to_string(),
            flag,
            remote_url: String::new(),
            extension_repo: repo,
            owner,
        }
    }
    #[test]
    fn list_grouping_and_count() {
        let libs = vec![
            lib("Mine", 0, None, LibraryOwner::User),
            lib("Remote", ASSET_LIBRARY_USE_REMOTE_URL, None, LibraryOwner::User),
            lib("Ext A", 0, Some(0), LibraryOwner::Extension),
            lib("Ext B", 0, Some(0), LibraryOwner::Extension),
        ];
        let repos = vec![ExtensionRepo { name: "Repo".to_string(), flag: 0 }];
        let list = userpref_ui_asset_libraries(&libs, &repos, true);
        assert_eq!(list.len(), 2 + 2 + 1 + 2);
        assert!(list[4].is_extension_repo());
        assert_eq!(userpref_ui_asset_libraries_count(&libs, &repos, true), list.len());
        // Remote hidden without the experimental flag.
        assert_eq!(userpref_ui_asset_libraries_count(&libs, &repos, false), list.len() - 1);
        assert_eq!(
            userpref_ui_asset_libraries_index_from_user_library(&libs, &repos, true, 2),
            Some(5)
        );
        assert_eq!(ed_userpref_asset_library_active_get(&libs, &repos, true, 0), None);
        assert_eq!(ed_userpref_asset_library_active_get(&libs, &repos, true, 2), Some(0));
        let mut active = 0;
        ed_userpref_asset_library_active_set(&libs, &repos, true, 1, &mut active);
        assert_eq!(active, 3);
    }
    #[test]
    fn rows_and_panel() {
        let libs = vec![
            lib("Mine", 0, None, LibraryOwner::User),
            lib("Proj", ASSET_LIBRARY_PROJECT_DEFINED, None, LibraryOwner::Project),
            lib("Bad Remote", ASSET_LIBRARY_USE_REMOTE_URL, None, LibraryOwner::User),
        ];
        let repos: Vec<ExtensionRepo> = Vec::new();
        let list = userpref_ui_asset_libraries(&libs, &repos, true);
        let row = asset_library_list_item_row(&list[4], "Bad Remote", &libs, &repos);
        assert!(row.error_icon);
        assert_eq!(row.icon, "INTERNET");
        let built_in = asset_library_list_item_row(&list[0], "All", &libs, &repos);
        assert!(built_in.built_in_tag);
        let draw = userpref_asset_libraries_panel_draw(&libs, &repos, false, 3);
        assert!(draw.show_project_settings_hint);
        assert!(!draw.remove_enabled);
        assert_eq!(draw.add_type, Some(ASSET_LIBRARY_LOCAL));
        let draw = userpref_asset_libraries_panel_draw(&libs, &repos, true, 2);
        assert!(draw.remove_enabled && draw.draw_settings && draw.settings_enabled);
        assert_eq!(asset_library_project_heading(Some("Film")).unwrap().0, "Film");
        assert!(asset_library_project_heading(None).is_none());
    }
}
