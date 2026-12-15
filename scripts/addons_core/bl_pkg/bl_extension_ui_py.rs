//! Rust port of `scripts/addons_core/bl_pkg/bl_extension_ui.py`.
//! Preferences UI for extensions/add-ons: panel/menu registration table,
//! size formatting, manifest zipping, the visibility filter
//! (`ExtensionUI_FilterParams`), error/notify singletons as state
//! machines, section sorting, and tag bookkeeping. Layout drawing is
//! represented as [`DrawCmd`] lists; `bpy` layout execution and the
//! large per-item panel draw bodies are the named omissions.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

pub const ORIGINAL_PATH: &str = "scripts/addons_core/bl_pkg/bl_extension_ui.py";
pub const ORIGINAL_LINES: u32 = 2470;
pub const STATUS: &str = "written-partial: bpy execution (UILayout drawing, panel/menu registration, preferences context) and per-item expanded draw bodies omitted";

pub const ALL: &[&str] = &[
    "display_errors",
    "register",
    "unregister",
    "ExtensionUI_Visibility",
];
pub const USE_SHOW_ADDON_TYPE_AS_TEXT: bool = true;
pub const USE_SHOW_ADDON_TYPE_AS_ICON: bool = true;
pub const USE_ADDON_IGNORE_EXTENSION_MANIFEST_HACK: bool = true;

// --- Registration table (complete, `classes` order) ---------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UiClassDef {
    pub class_name: &'static str,
    pub kind: &'static str,
    pub bl_label: &'static str,
    pub bl_space_type: &'static str,
    pub bl_region_type: &'static str,
    pub bl_ui_units_x: u32,
}
pub const CLASSES: &[UiClassDef] = &[
    UiClassDef { class_name: "USERPREF_PT_addons_tags", kind: "Panel", bl_label: "Add-on Tags", bl_space_type: "TOPBAR", bl_region_type: "HEADER", bl_ui_units_x: 13 },
    UiClassDef { class_name: "USERPREF_MT_addons_settings", kind: "Menu", bl_label: "Add-ons Settings", bl_space_type: "", bl_region_type: "", bl_ui_units_x: 0 },
    UiClassDef { class_name: "USERPREF_PT_extensions_filter", kind: "Panel", bl_label: "Extensions Tags & Repository Filter Settings", bl_space_type: "TOPBAR", bl_region_type: "HEADER", bl_ui_units_x: 13 },
    UiClassDef { class_name: "USERPREF_MT_extensions_settings", kind: "Menu", bl_label: "Extension Settings", bl_space_type: "", bl_region_type: "", bl_ui_units_x: 0 },
    UiClassDef { class_name: "USERPREF_MT_extensions_item", kind: "Menu", bl_label: "Extension Item", bl_space_type: "", bl_region_type: "", bl_ui_units_x: 0 },
    UiClassDef { class_name: "USERPREF_MT_extensions_active_repo_extra", kind: "Menu", bl_label: "Active Extension Repository", bl_space_type: "", bl_region_type: "", bl_ui_units_x: 0 },
];

/// Panels/menus the draw functions append to, in register order.
pub const APPEND_TARGETS: &[(&str, &str)] = &[
    ("USERPREF_PT_addons", "addons_panel_draw"),
    ("USERPREF_PT_extensions", "extensions_panel_draw"),
    ("USERPREF_MT_extensions_active_repo", "extensions_repo_active_draw"),
];
pub fn register_order() -> Vec<&'static str> {
    CLASSES.iter().map(|c| c.class_name).collect()
}
pub fn unregister_order() -> Vec<&'static str> {
    CLASSES.iter().rev().map(|c| c.class_name).collect()
}

// --- Add-on type tables ---------------------------------------------------------

pub const ADDON_TYPE_EXTENSION: usize = 0;
pub const ADDON_TYPE_LEGACY_CORE: usize = 1;
pub const ADDON_TYPE_LEGACY_USER: usize = 2;
pub const ADDON_TYPE_LEGACY_OTHER: usize = 3;
pub const ADDON_TYPE_NAME: &[&str] = &["Extension", "Core", "Legacy (User)", "Legacy (Other)"];
pub const ADDON_TYPE_ICON: &[&str] = &["COMMUNITY", "BLENDER", "FILE_FOLDER", "PACKAGE"];
pub const EXTENSION_TYPE_LABELS: &[(&str, &str)] = &[
    ("add-on", "Add-on"),
    ("asset-library", "Asset Library"),
    ("theme", "Theme"),
];
pub fn extension_type_label(pkg_type: &str) -> Option<&'static str> {
    EXTENSION_TYPE_LABELS
        .iter()
        .find(|(k, _)| *k == pkg_type)
        .map(|(_, v)| *v)
}

// --- Generic utilities ------------------------------------------------------------

pub fn size_as_fmt_string(mut num: f64, precision: usize) -> String {
    for unit in ["B", "KB", "MB", "GB", "TB", "PB", "EB", "ZB"] {
        if num.abs() < 1024.0 {
            return format!("{num:3.precision$} {unit}");
        }
        num /= 1024.0;
    }
    format!("{num:.precision$} YB")
}

pub fn sizes_as_percentage_string(size_partial: i64, size_final: i64) -> String {
    let percent = if size_final == 0 {
        0.0
    } else {
        size_partial.min(size_final) as f64 / size_final as f64
    };
    format!("{:6.2}%", percent * 100.0)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepoRef {
    pub directory: String,
    pub module: String,
}

/// `(repo_index, pkg_id)` from a theme filepath inside a repo.
pub fn pkg_repo_and_id_from_theme_path(
    repos_all: &[RepoRef],
    filepath: &str,
) -> Option<(usize, String)> {
    if filepath.is_empty() {
        return None;
    }
    let dirpath = Path::new(filepath).parent()?;
    let pkg_id = dirpath.file_name()?.to_string_lossy().into_owned();
    let repo_directory = dirpath.parent()?.to_string_lossy().into_owned();
    repos_all
        .iter()
        .position(|repo| repo.directory == repo_directory)
        .map(|index| (index, pkg_id))
}

pub fn pkg_repo_module_prefix(repo: &RepoRef) -> String {
    format!("bl_ext.{}.", repo.module)
}

/// Name of the directory above the module.
pub fn module_parent_dirname(module_filepath: &str) -> String {
    let parts: Vec<&str> = module_filepath.rsplit('/').collect();
    // parts are reversed: [file, dir, parent, ...]
    if parts.is_empty() {
        return String::new();
    }
    if parts[0] == "__init__.py" {
        if parts.len() >= 3 {
            return parts[2].to_string();
        }
    } else if parts.len() >= 2 {
        return parts[1].to_string();
    }
    String::new()
}

pub fn domain_extract_from_url(url: &str) -> String {
    let rest = url.split("://").nth(1).unwrap_or(url);
    rest.split('/').next().unwrap_or("").to_string()
}

// --- Manifest stand-in + zipping ---------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PkgManifest {
    pub name: String,
    pub tagline: String,
    pub version: String,
    pub pkg_type: String,
    pub website: String,
    pub tags: Vec<String>,
    pub archive_size: i64,
    pub blocked: bool,
}

pub type ManifestMap = BTreeMap<String, PkgManifest>;

/// Zip local/remote manifests: remote order first, orphans last.
pub fn pkg_manifest_zip_all_items(
    pkg_manifest_local: Option<&ManifestMap>,
    pkg_manifest_remote: Option<&ManifestMap>,
) -> Vec<(String, Option<PkgManifest>, Option<PkgManifest>)> {
    match (pkg_manifest_local, pkg_manifest_remote) {
        (None, None) => Vec::new(),
        (Some(local), None) => local
            .iter()
            .map(|(id, item)| (id.clone(), Some(item.clone()), None))
            .collect(),
        (None, Some(remote)) => remote
            .iter()
            .map(|(id, item)| (id.clone(), None, Some(item.clone())))
            .collect(),
        (Some(local), Some(remote)) => {
            let mut local_copy: BTreeMap<String, PkgManifest> = local.clone();
            let mut result: Vec<_> = remote
                .iter()
                .map(|(id, item_remote)| {
                    (
                        id.clone(),
                        local_copy.remove(id),
                        Some(item_remote.clone()),
                    )
                })
                .collect();
            for (id, item_local) in local_copy {
                result.push((id, Some(item_local), None));
            }
            result
        }
    }
}

/// Official-repo website overrides the manifest website for add-ons.
pub fn addon_ignore_manifest_website_hack(
    module_name: &str,
    item_doc_url: &str,
    remote_websites: &HashMap<(String, String), String>,
) -> String {
    let parts: Vec<&str> = module_name.split('.').collect();
    if parts.len() < 3 {
        return item_doc_url.to_string();
    }
    let (repo_module, pkg_id) = (parts[1], parts[2]);
    match remote_websites.get(&(repo_module.to_string(), pkg_id.to_string())) {
        Some(website) if !website.is_empty() => website.clone(),
        _ => item_doc_url.to_string(),
    }
}

// --- Draw commands -------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DrawCmd {
    Label { text: String, icon: String },
    Operator { idname: String, text: String, icon: String },
    Prop { data_path: String, text: String },
    Separator,
    Menu { idname: String, text: String, icon: String },
}

fn label(text: &str, icon: &str) -> DrawCmd {
    DrawCmd::Label {
        text: text.into(),
        icon: icon.into(),
    }
}
fn operator(idname: &str, text: &str, icon: &str) -> DrawCmd {
    DrawCmd::Operator {
        idname: idname.into(),
        text: text.into(),
        icon: icon.into(),
    }
}

pub fn addons_settings_menu_draw() -> Vec<DrawCmd> {
    vec![
        operator("extensions.repo_refresh_all", "Refresh Local", "FILE_REFRESH"),
        DrawCmd::Separator,
        operator("extensions.package_install_files", "Install from Disk...", ""),
    ]
}

/// Extension settings menu; testing entries only in debug builds.
pub fn extensions_settings_menu_draw(debug: bool) -> Vec<DrawCmd> {
    let mut cmds = vec![
        operator("wm.url_open_preset", "Visit Extensions Platform", "URL"),
        DrawCmd::Separator,
        operator("extensions.repo_sync_all", "", "FILE_REFRESH"),
        operator("extensions.repo_refresh_all", "", ""),
        DrawCmd::Separator,
        operator(
            "extensions.package_upgrade_all",
            "Install Available Updates",
            "IMPORT",
        ),
        operator("extensions.package_install_files", "Install from Disk...", ""),
        DrawCmd::Separator,
        operator("extensions.package_mark_set_all", "Mark All", ""),
        operator("extensions.package_mark_clear_all", "Unmark All", ""),
    ];
    if debug {
        cmds.push(DrawCmd::Separator);
        cmds.push(operator("extensions.package_obsolete_marked", "", ""));
        cmds.push(DrawCmd::Separator);
        cmds.push(operator("extensions.repo_lock_all", "", ""));
        cmds.push(operator("extensions.repo_unlock_all", "", ""));
    }
    cmds
}

pub fn extensions_filter_panel_draw() -> Vec<DrawCmd> {
    vec![DrawCmd::Prop {
        data_path: "extension_repo_filter".into(),
        text: String::new(),
    }]
}

/// Online-extensions request box (shown when online access is off).
pub fn extensions_panel_draw_online_request() -> Vec<DrawCmd> {
    vec![
        label("Online Extensions", ""),
        label("Online access is disabled", "INFO"),
        operator("extensions.userpref_allow_online", "Allow Online Access", ""),
        operator("extensions.userpref_show_online", "Show Online Settings", ""),
    ]
}

/// Header row of the extensions panel: search, type, filter, settings.
pub fn extensions_panel_header_draw(use_filter: bool) -> Vec<DrawCmd> {
    vec![
        DrawCmd::Prop {
            data_path: "extension_search".into(),
            text: String::new(),
        },
        DrawCmd::Prop {
            data_path: "extension_type".into(),
            text: String::new(),
        },
        DrawCmd::Prop {
            data_path: "extension_use_filter".into(),
            text: if use_filter { "FILTER_FILLED" } else { "FILTER" }.into(),
        },
        DrawCmd::Menu {
            idname: "USERPREF_MT_extensions_settings".into(),
            text: String::new(),
            icon: "DOWNARROW_HLT".into(),
        },
    ]
}

pub fn extensions_repo_active_draw() -> Vec<DrawCmd> {
    vec![
        operator("extensions.repo_sync_all", "", "FILE_REFRESH"),
        operator("extensions.repo_refresh_all", "", "FILE_REFRESH"),
        DrawCmd::Separator,
        DrawCmd::Menu {
            idname: "USERPREF_MT_extensions_active_repo_extra".into(),
            text: String::new(),
            icon: "DOWNARROW_HLT".into(),
        },
    ]
}

// --- Visibility filter -----------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtensionUi {
    pub repo_index: usize,
    pub pkg_id: String,
    pub item_local: Option<PkgManifest>,
    pub item_remote: Option<PkgManifest>,
    pub is_enabled: bool,
    pub is_outdated: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ExtensionUiFilterParams {
    pub search_casefold: String,
    pub tags_exclude: HashSet<String>,
    pub filter_by_type: String,
    pub addons_enabled: HashSet<String>,
    pub asset_libraries_enabled_ids: HashSet<String>,
    pub active_theme_info: Option<(usize, String)>,
    pub repos_all: Vec<RepoRef>,
    /// `None` when the filter is `_ALL_`.
    pub repo_filter: Option<String>,
    pub show_installed_enabled: bool,
    pub show_installed_disabled: bool,
    pub show_available: bool,
    pub has_installed_enabled: bool,
    pub has_installed_disabled: bool,
    pub has_available: bool,
}

impl ExtensionUiFilterParams {
    pub fn new(repo_filter: Option<String>) -> Self {
        Self {
            repo_filter: repo_filter.filter(|f| f != "_ALL_"),
            show_installed_enabled: true,
            show_installed_disabled: true,
            show_available: true,
            ..Default::default()
        }
    }

    /// Visible extensions of one repo; updates the `has_*` flags even for
    /// items hidden by the panel show toggles.
    pub fn extension_ui_visible(
        &mut self,
        repo_index: usize,
        pkg_manifest_local: Option<&ManifestMap>,
        pkg_manifest_remote: Option<&ManifestMap>,
    ) -> Vec<ExtensionUi> {
        if let Some(repo_filter) = &self.repo_filter {
            if self.repos_all.get(repo_index).map(|r| &r.module) != Some(repo_filter) {
                return Vec::new();
            }
        }
        let repo_module = self
            .repos_all
            .get(repo_index)
            .map(|r| r.module.clone())
            .unwrap_or_default();
        let repo_module_prefix = format!("bl_ext.{repo_module}.");
        let mut result = Vec::new();

        for (pkg_id, item_local, item_remote) in
            pkg_manifest_zip_all_items(pkg_manifest_local, pkg_manifest_remote)
        {
            let is_installed = item_local.is_some();
            let item = item_local.clone().or_else(|| item_remote.clone());
            let Some(item) = item else { continue };
            if !self.filter_by_type.is_empty() && self.filter_by_type != item.pkg_type {
                continue;
            }
            if !self.search_casefold.is_empty()
                && !item.name.to_lowercase().contains(&self.search_casefold)
                && !item.tagline.to_lowercase().contains(&self.search_casefold)
            {
                continue;
            }
            if !self.tags_exclude.is_empty()
                && tags_exclude_match(&item.tags, &self.tags_exclude)
            {
                continue;
            }

            let is_enabled = match item.pkg_type.as_str() {
                "add-on" => {
                    is_installed
                        && self
                            .addons_enabled
                            .contains(&format!("{repo_module_prefix}{pkg_id}"))
                }
                "asset-library" => {
                    is_installed
                        && self
                            .asset_libraries_enabled_ids
                            .contains(&format!("{repo_module}.{pkg_id}"))
                }
                "theme" => self.active_theme_info == Some((repo_index, pkg_id.clone())),
                _ => is_installed,
            };

            let is_outdated = match (&item_local, &item_remote) {
                (Some(local), Some(remote)) => remote.version != local.version,
                _ => false,
            };

            if is_installed {
                if is_enabled {
                    self.has_installed_enabled = true;
                    if !self.show_installed_enabled {
                        continue;
                    }
                } else {
                    self.has_installed_disabled = true;
                    if !self.show_installed_disabled {
                        continue;
                    }
                }
            } else {
                self.has_available = true;
                if !self.show_available {
                    continue;
                }
            }

            result.push(ExtensionUi {
                repo_index,
                pkg_id,
                item_local,
                item_remote,
                is_enabled,
                is_outdated,
            });
        }
        result
    }
}

/// One-off visibility set for operators: `(pkg_id, repo_index)` keys.
#[derive(Clone, Debug, Default)]
pub struct ExtensionUiVisibility {
    visible: HashSet<(String, usize)>,
}

impl ExtensionUiVisibility {
    pub fn new(
        params: &mut ExtensionUiFilterParams,
        manifests: &[(Option<ManifestMap>, Option<ManifestMap>)],
    ) -> Self {
        let mut visible = HashSet::new();
        for (repo_index, (local, remote)) in manifests.iter().enumerate() {
            for ext_ui in params.extension_ui_visible(
                repo_index,
                local.as_ref(),
                remote.as_ref(),
            ) {
                visible.insert((ext_ui.pkg_id, repo_index));
            }
        }
        Self { visible }
    }
    pub fn test(&self, key: &(String, usize)) -> bool {
        self.visible.contains(key)
    }
}

// --- display_errors / notify_info singletons ---------------------------------------------

/// Errors generated while drawing; dismissed by clearing (prev = curr).
#[derive(Clone, Debug, Default)]
pub struct DisplayErrors {
    pub errors_prev: Vec<String>,
    pub errors_curr: Vec<String>,
}

impl DisplayErrors {
    pub fn clear(&mut self) {
        self.errors_prev = self.errors_curr.clone();
    }
    pub fn draw(&self) -> Vec<DrawCmd> {
        if self.errors_curr == self.errors_prev {
            return Vec::new();
        }
        let mut cmds = vec![
            label("Repository Alert:", "STATUS_WARNING_FILLED"),
            operator("extensions.status_clear_errors", "", "X"),
        ];
        for err in &self.errors_curr {
            for line in err.split('\n') {
                cmds.push(label(line, ""));
            }
        }
        cmds
    }
}

/// Notification status: None = not started, False = running, True = done.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NotifyUpdateState {
    #[default]
    NotStarted,
    Running,
    Complete,
}

#[derive(Clone, Debug, Default)]
pub struct NotifyInfo {
    pub update_state: NotifyUpdateState,
}

impl NotifyInfo {
    /// Ensure an update is triggered; returns whether one is in progress.
    /// `start` stands in for `update_non_blocking` over repos with URLs.
    pub fn update_ensure(
        &mut self,
        has_repos_with_remote_url: bool,
        update_in_progress: bool,
        start: &mut dyn FnMut() -> bool,
    ) -> bool {
        match self.update_state {
            NotifyUpdateState::Complete => false,
            NotifyUpdateState::NotStarted => {
                self.update_state = NotifyUpdateState::Complete;
                if has_repos_with_remote_url && start() {
                    self.update_state = NotifyUpdateState::Running;
                    return true;
                }
                false
            }
            NotifyUpdateState::Running => {
                if update_in_progress {
                    true
                } else {
                    self.update_state = NotifyUpdateState::Complete;
                    false
                }
            }
        }
    }
    /// An external update should show in preferences.
    pub fn update_show_in_preferences(&mut self) {
        if self.update_state == NotifyUpdateState::Complete {
            self.update_state = NotifyUpdateState::Running;
        }
    }
}

// --- Sections -----------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct ExtensionUiSection {
    pub panel_header: Option<String>,
    pub panel_header_action: Option<String>,
    pub sort_by_blocked: bool,
    pub enabled: bool,
    pub extension_ui_list: Vec<ExtensionUi>,
}

impl ExtensionUiSection {
    pub fn new(
        panel_header: Option<String>,
        panel_header_action: Option<String>,
        sort_by_blocked: bool,
    ) -> Self {
        Self {
            panel_header,
            panel_header_action,
            sort_by_blocked,
            enabled: true,
            extension_ui_list: Vec::new(),
        }
    }
    pub fn sort(&mut self) {
        if self.sort_by_blocked {
            self.extension_ui_list.sort_by_key(sort_by_blocked_and_name_key);
        } else {
            self.extension_ui_list.sort_by_key(sort_by_name_key);
        }
    }
}

fn item_name(ext_ui: &ExtensionUi) -> String {
    ext_ui
        .item_local
        .as_ref()
        .or(ext_ui.item_remote.as_ref())
        .map(|item| item.name.to_lowercase())
        .unwrap_or_default()
}
pub fn sort_by_blocked_and_name_key(ext_ui: &ExtensionUi) -> (bool, String) {
    let blocked = ext_ui
        .item_remote
        .as_ref()
        .is_some_and(|item| item.blocked);
    (!blocked, item_name(ext_ui))
}
pub fn sort_by_name_key(ext_ui: &ExtensionUi) -> String {
    item_name(ext_ui)
}

// --- Tags -----------------------------------------------------------------------------------

/// True when every item tag is excluded (or the item has no tags).
pub fn tags_exclude_match(item_tags: &[String], exclude_tags: &HashSet<String>) -> bool {
    if item_tags.is_empty() {
        return true;
    }
    item_tags.iter().all(|tag| exclude_tags.contains(tag))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagItem {
    pub name: String,
    pub show_tag: bool,
}

pub fn tags_exclude_get(tags: &[TagItem]) -> HashSet<String> {
    tags.iter()
        .filter(|item| !item.show_tag)
        .map(|item| item.name.clone())
        .collect()
}

/// Refresh the tag collection to `tags_next`, preserving existing
/// show_tag values; returns sorted tag names.
pub fn tags_refresh(
    tags: &mut Vec<TagItem>,
    tags_next: &BTreeSet<String>,
    default_value: bool,
) -> Vec<String> {
    tags.retain(|item| tags_next.contains(&item.name));
    let existing: HashSet<String> = tags.iter().map(|item| item.name.clone()).collect();
    for tag in tags_next {
        if !existing.contains(tag) {
            tags.push(TagItem {
                name: tag.clone(),
                show_tag: default_value,
            });
        }
    }
    tags_next.iter().cloned().collect()
}

pub fn tags_clear(tags: &mut Vec<TagItem>) {
    tags.clear();
}

/// Tags present on visible extensions (plus legacy categories upstream).
pub fn tags_current(visible: &[ExtensionUi]) -> BTreeSet<String> {
    let mut tags = BTreeSet::new();
    for ext_ui in visible {
        if let Some(item) = ext_ui.item_local.as_ref().or(ext_ui.item_remote.as_ref()) {
            tags.extend(item.tags.iter().cloned());
        }
    }
    tags
}

/// Two-column tag panel layout commands.
pub fn tags_panel_draw(tags_sorted: &[String], tags_attr: &str) -> Vec<DrawCmd> {
    let mut cmds = vec![
        label("Show Tags", ""),
        label("Select", ""),
        operator("extensions.userpref_tags_set", "All", ""),
        operator("extensions.userpref_tags_set", "None", ""),
        DrawCmd::Separator,
    ];
    let _ = tags_attr;
    if tags_sorted.is_empty() {
        cmds.push(label("No visible tags.", ""));
        return cmds;
    }
    for tag in tags_sorted {
        cmds.push(DrawCmd::Prop {
            data_path: "show_tag".into(),
            text: tag.clone(),
        });
    }
    cmds
}

/// Legacy add-on -> extension package reverse lookup table entry.
pub fn extensions_map_from_legacy_addons_reverse_lookup<'a>(
    legacy_map: &'a HashMap<String, String>,
    pkg_id: &str,
) -> Option<&'a String> {
    legacy_map.get(pkg_id)
}

/// Duplicate-module error lines for the add-ons panel.
pub fn addons_panel_draw_error_duplicates(duplicates: &[String]) -> Vec<DrawCmd> {
    let mut cmds = Vec::new();
    if duplicates.is_empty() {
        return cmds;
    }
    cmds.push(label("Duplicate Add-ons:", "ERROR"));
    for module in duplicates {
        cmds.push(label(module, ""));
    }
    cmds
}

pub fn addons_panel_draw_error_generic(lines: &[String]) -> Vec<DrawCmd> {
    lines.iter().map(|line| label(line, "ERROR")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(name: &str, version: &str, pkg_type: &str) -> PkgManifest {
        PkgManifest {
            name: name.into(),
            version: version.into(),
            pkg_type: pkg_type.into(),
            ..Default::default()
        }
    }

    #[test]
    fn size_formatting() {
        assert_eq!(size_as_fmt_string(512.0, 1), "512.0 B");
        assert_eq!(size_as_fmt_string(1536.0, 1), "1.5 KB");
        assert_eq!(sizes_as_percentage_string(1, 4), " 25.00%");
        assert_eq!(sizes_as_percentage_string(5, 0), "  0.00%");
    }

    #[test]
    fn zip_orphans_last() {
        let local = BTreeMap::from([
            ("a".into(), manifest("A", "1", "add-on")),
            ("orphan".into(), manifest("O", "1", "add-on")),
        ]);
        let remote = BTreeMap::from([("a".into(), manifest("A", "2", "add-on"))]);
        let zipped = pkg_manifest_zip_all_items(Some(&local), Some(&remote));
        assert_eq!(zipped.len(), 2);
        assert_eq!(zipped[1].0, "orphan");
        assert!(zipped[1].2.is_none());
    }

    #[test]
    fn visibility_filter() {
        let mut params = ExtensionUiFilterParams::new(Some("_ALL_".into()));
        params.repos_all = vec![RepoRef {
            directory: "/r".into(),
            module: "repo".into(),
        }];
        params.addons_enabled = HashSet::from(["bl_ext.repo.a".to_string()]);
        let local = BTreeMap::from([("a".into(), manifest("A", "1", "add-on"))]);
        let remote = BTreeMap::from([
            ("a".into(), manifest("A", "2", "add-on")),
            ("b".into(), manifest("B", "1", "theme")),
        ]);
        let visible = params.extension_ui_visible(0, Some(&local), Some(&remote));
        assert_eq!(visible.len(), 2);
        assert!(visible[0].is_enabled && visible[0].is_outdated);
        assert!(params.has_installed_enabled && params.has_available);
    }

    #[test]
    fn tags_refresh_preserves_state() {
        let mut tags = vec![TagItem {
            name: "old".into(),
            show_tag: false,
        }];
        let next = BTreeSet::from(["new".to_string(), "old".to_string()]);
        let sorted = tags_refresh(&mut tags, &next, true);
        assert_eq!(sorted, vec!["new".to_string(), "old".to_string()]);
        assert_eq!(tags_exclude_get(&tags), HashSet::from(["old".to_string()]));
    }

    #[test]
    fn notify_info_state_machine() {
        let mut info = NotifyInfo::default();
        assert!(info.update_ensure(true, false, &mut || true));
        assert_eq!(info.update_state, NotifyUpdateState::Running);
        assert!(!info.update_ensure(true, false, &mut || true));
        assert_eq!(info.update_state, NotifyUpdateState::Complete);
        info.update_show_in_preferences();
        assert_eq!(info.update_state, NotifyUpdateState::Running);
    }

    #[test]
    fn registration_table() {
        assert_eq!(CLASSES.len(), 6);
        assert_eq!(unregister_order()[0], "USERPREF_MT_extensions_active_repo_extra");
        assert_eq!(module_parent_dirname("/a/b/pkg/__init__.py"), "b");
        assert_eq!(domain_extract_from_url("https://example.com/x"), "example.com");
    }
}
