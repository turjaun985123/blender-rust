//! Rust port of `scripts/addons_core/bl_pkg/bl_extension_ops.py`.
//! Thin operator wrapper around the extension utils: the full operator
//! registration table (idname/label/options/properties, in `classes`
//! order) plus the substantive helper logic — URL handling, repo lookup,
//! marked-package grouping, asset-library bookkeeping, wheel filtering,
//! enabled-extension sets, and the modal command handle state machine.
//! `bpy` execution (operator invoke/modal/draw, drop handling, preference
//! mutation) is the named omission.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

pub const ORIGINAL_PATH: &str = "scripts/addons_core/bl_pkg/bl_extension_ops.py";
pub const ORIGINAL_LINES: u32 = 4624;
pub const STATUS: &str = "written-partial: bpy execution (operator invoke/modal/draw, file-drop, preferences/addon_utils mutation, signal handling) omitted";

pub const ALL: &[&str] = &["extension_repos_read", "pkg_wheel_filter"];

/// Shared RNA property definitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RnaProp {
    pub name: &'static str,
    pub kind: &'static str,
    pub subtype: &'static str,
    pub options: &'static [&'static str],
    pub default: &'static str,
    pub description: &'static str,
}
pub const RNA_PROP_URL: RnaProp = RnaProp {
    name: "URL",
    kind: "StringProperty",
    subtype: "FILE_PATH",
    options: &["HIDDEN"],
    default: "",
    description: "",
};
pub const RNA_PROP_DIRECTORY: RnaProp = RnaProp {
    name: "Repo Directory",
    kind: "StringProperty",
    subtype: "DIR_PATH",
    options: &[],
    default: "",
    description: "",
};
pub const RNA_PROP_REPO_INDEX: RnaProp = RnaProp {
    name: "Repo Index",
    kind: "IntProperty",
    subtype: "",
    options: &[],
    default: "-1",
    description: "",
};
pub const RNA_PROP_REMOTE_URL: RnaProp = RnaProp {
    name: "Repo URL",
    kind: "StringProperty",
    subtype: "FILE_PATH",
    options: &[],
    default: "",
    description: "",
};
pub const RNA_PROP_PKG_ID: RnaProp = RnaProp {
    name: "Package ID",
    kind: "StringProperty",
    subtype: "",
    options: &[],
    default: "",
    description: "",
};
/// `SKIP_SAVE`: enabling runs code, so never reuse the last value.
pub const RNA_PROP_ENABLE_ON_INSTALL: RnaProp = RnaProp {
    name: "Enable on Install",
    kind: "BoolProperty",
    subtype: "",
    options: &["SKIP_SAVE"],
    default: "True",
    description: "Enable after installing",
};
pub const RNA_PROP_ENABLE_ON_INSTALL_TYPE_MAP: &[(&str, &str)] = &[
    ("add-on", "Enable Add-on"),
    ("asset-library", "Enable Asset Library"),
    ("theme", "Set Current Theme"),
];

pub const EXT_BASE_PKG_IDNAME: &str = "bl_ext";
pub const EXT_BASE_PKG_IDNAME_WITH_DOT: &str = "bl_ext.";
pub const IS_CONCURRENT: bool = true;

pub const BLENDER_FILTER_BY_TYPE_MAP: &[(&str, &str)] = &[
    ("ALL", ""),
    ("ADDON", "add-on"),
    ("ASSET_LIBRARY", "asset-library"),
    ("THEME", "theme"),
];
pub fn blender_filter_by_type(enum_value: &str) -> Option<&'static str> {
    BLENDER_FILTER_BY_TYPE_MAP
        .iter()
        .find(|(k, _)| *k == enum_value)
        .map(|(_, v)| *v)
}

// --- Operator registration table (complete, `classes` order) ----------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorProp {
    pub attr: &'static str,
    pub definition: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub class_name: &'static str,
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
    pub bl_options: &'static [&'static str],
    pub doc: &'static str,
    pub props: &'static [OperatorProp],
}
const fn prop(attr: &'static str, definition: &'static str) -> OperatorProp {
    OperatorProp { attr, definition }
}
const P_REPO_DIRECTORY: OperatorProp = prop("repo_directory", "rna_prop_directory");
const P_REPO_INDEX: OperatorProp = prop("repo_index", "rna_prop_repo_index");
const P_PKG_ID: OperatorProp = prop("pkg_id", "rna_prop_pkg_id");
const P_ENABLE: OperatorProp = prop("enable_on_install", "rna_prop_enable_on_install");
const P_URL: OperatorProp = prop("url", "rna_prop_url");
const P_ACTIVE_SYNC: OperatorProp = prop(
    "use_active_only",
    "BoolProperty(name=\"Active Only\", description=\"Only sync the active repository\")",
);
const P_ACTIVE_REFRESH: OperatorProp = prop(
    "use_active_only",
    "BoolProperty(name=\"Active Only\", description=\"Only refresh the active repository\")",
);
const P_ACTIVE_UPGRADE: OperatorProp = prop(
    "use_active_only",
    "BoolProperty(name=\"Active Only\", description=\"Only upgrade the active repository\")",
);

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { class_name: "EXTENSIONS_OT_repo_sync", bl_idname: "extensions.repo_sync", bl_label: "Ext Repo Sync", bl_options: &[], doc: "", props: &[P_REPO_DIRECTORY, P_REPO_INDEX] },
    OperatorDef { class_name: "EXTENSIONS_OT_repo_sync_all", bl_idname: "extensions.repo_sync_all", bl_label: "Refresh Remote", bl_options: &[], doc: "Refresh the list of extensions for all the remote repositories", props: &[P_ACTIVE_SYNC] },
    OperatorDef { class_name: "EXTENSIONS_OT_repo_refresh_all", bl_idname: "extensions.repo_refresh_all", bl_label: "Refresh Local", bl_options: &[], doc: "", props: &[P_ACTIVE_REFRESH] },
    OperatorDef { class_name: "EXTENSIONS_OT_repo_enable_from_drop", bl_idname: "extensions.repo_enable_from_drop", bl_label: "Enable Repository from Drop", bl_options: &["INTERNAL"], doc: "", props: &[P_REPO_INDEX] },
    OperatorDef { class_name: "EXTENSIONS_OT_repo_unlock", bl_idname: "extensions.repo_unlock", bl_label: "Force Unlock Active Repository", bl_options: &["INTERNAL"], doc: "", props: &[] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_install_files", bl_idname: "extensions.package_install_files", bl_label: "Install from Disk", bl_options: &[], doc: "Install extensions from files into a locally managed repository", props: &[
        prop("filter_glob", "StringProperty(default=\"*.zip;*.py\", options={'HIDDEN'})"),
        prop("directory", "StringProperty(name=\"Directory\", subtype='DIR_PATH', default=\"\")"),
        prop("files", "CollectionProperty(type=OperatorFileListElement, options={'HIDDEN','SKIP_SAVE'})"),
        prop("filepath", "StringProperty(subtype='FILE_PATH')"),
        prop("repo", "EnumProperty(name=\"User Repository\", items=rna_prop_repo_enum_valid_only_itemf, description=\"The user repository to install extensions into\")"),
        P_ENABLE,
        prop("target", "EnumProperty(name=\"Legacy Target Path\", items=PREFERENCES_OT_addon_install._target_path_items, description=\"Path to install legacy add-on packages to\")"),
        prop("overwrite", "BoolProperty(name=\"Legacy Overwrite\", description=\"Remove existing add-ons with the same ID\", default=True)"),
        P_URL,
    ] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_install", bl_idname: "extensions.package_install", bl_label: "Install Extension", bl_options: &[], doc: "Download and install the extension", props: &[
        P_REPO_DIRECTORY, P_REPO_INDEX, P_PKG_ID, P_ENABLE, P_URL,
        prop("do_legacy_replace", "BoolProperty(name=\"Do Legacy Replace\", default=False, options={'HIDDEN','SKIP_SAVE'})"),
    ] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_uninstall", bl_idname: "extensions.package_uninstall", bl_label: "Ext Package Uninstall", bl_options: &[], doc: "", props: &[P_REPO_DIRECTORY, P_REPO_INDEX, P_PKG_ID] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_uninstall_system", bl_idname: "extensions.package_uninstall_system", bl_label: "Uninstall", bl_options: &["INTERNAL"], doc: "", props: &[] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_disable", bl_idname: "extensions.package_disable", bl_label: "Disable extension", bl_options: &[], doc: "", props: &[] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_theme_enable", bl_idname: "extensions.package_theme_enable", bl_label: "Enable theme extension", bl_options: &[], doc: "", props: &[P_PKG_ID, P_REPO_INDEX] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_theme_disable", bl_idname: "extensions.package_theme_disable", bl_label: "Disable theme extension", bl_options: &[], doc: "", props: &[P_PKG_ID, P_REPO_INDEX] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_asset_library_enable", bl_idname: "extensions.package_asset_library_enable", bl_label: "Enable asset library extension", bl_options: &[], doc: "", props: &[P_PKG_ID, P_REPO_INDEX] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_asset_library_disable", bl_idname: "extensions.package_asset_library_disable", bl_label: "Disable asset library extension", bl_options: &[], doc: "", props: &[P_PKG_ID, P_REPO_INDEX] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_asset_library_show", bl_idname: "extensions.package_asset_library_show", bl_label: "Show asset library extension", bl_options: &["INTERNAL"], doc: "", props: &[P_PKG_ID, P_REPO_INDEX] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_upgrade_all", bl_idname: "extensions.package_upgrade_all", bl_label: "Install Available Updates", bl_options: &[], doc: "", props: &[P_ACTIVE_UPGRADE] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_install_marked", bl_idname: "extensions.package_install_marked", bl_label: "Ext Package Install Marked", bl_options: &[], doc: "", props: &[P_ENABLE] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_uninstall_marked", bl_idname: "extensions.package_uninstall_marked", bl_label: "Ext Package Uninstall Marked", bl_options: &[], doc: "", props: &[] },
    OperatorDef { class_name: "EXTENSIONS_OT_status_clear_errors", bl_idname: "extensions.status_clear_errors", bl_label: "Clear Status", bl_options: &[], doc: "", props: &[] },
    OperatorDef { class_name: "EXTENSIONS_OT_status_clear", bl_idname: "extensions.status_clear", bl_label: "Clear Status", bl_options: &[], doc: "", props: &[] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_show_set", bl_idname: "extensions.package_show_set", bl_label: "Show Package Set", bl_options: &[], doc: "", props: &[P_PKG_ID, P_REPO_INDEX] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_show_clear", bl_idname: "extensions.package_show_clear", bl_label: "Show Package Clear", bl_options: &[], doc: "", props: &[P_PKG_ID, P_REPO_INDEX] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_mark_set", bl_idname: "extensions.package_mark_set", bl_label: "Mark Package", bl_options: &[], doc: "", props: &[P_PKG_ID, P_REPO_INDEX] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_mark_clear", bl_idname: "extensions.package_mark_clear", bl_label: "Clear Marked Package", bl_options: &[], doc: "", props: &[P_PKG_ID, P_REPO_INDEX] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_mark_set_all", bl_idname: "extensions.package_mark_set_all", bl_label: "Mark All Packages", bl_options: &[], doc: "", props: &[] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_mark_clear_all", bl_idname: "extensions.package_mark_clear_all", bl_label: "Clear All Marked Packages", bl_options: &[], doc: "", props: &[] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_show_settings", bl_idname: "extensions.package_show_settings", bl_label: "Show Settings", bl_options: &[], doc: "", props: &[P_PKG_ID, P_REPO_INDEX] },
    OperatorDef { class_name: "EXTENSIONS_OT_package_obsolete_marked", bl_idname: "extensions.package_obsolete_marked", bl_label: "Obsolete Marked", bl_options: &[], doc: "", props: &[] },
    OperatorDef { class_name: "EXTENSIONS_OT_repo_lock_all", bl_idname: "extensions.repo_lock_all", bl_label: "Lock All Repositories (Testing)", bl_options: &[], doc: "", props: &[] },
    OperatorDef { class_name: "EXTENSIONS_OT_repo_unlock_all", bl_idname: "extensions.repo_unlock_all", bl_label: "Unlock All Repositories (Testing)", bl_options: &[], doc: "", props: &[] },
    OperatorDef { class_name: "EXTENSIONS_OT_userpref_tags_set", bl_idname: "extensions.userpref_tags_set", bl_label: "Set Extension Tags", bl_options: &["INTERNAL"], doc: "", props: &[
        prop("value", "BoolProperty(name=\"Value\", description=\"Enable or disable all tags\", options={'SKIP_SAVE'})"),
        prop("data_path", "StringProperty(name=\"Data Path\", options={'SKIP_SAVE'})"),
    ] },
    OperatorDef { class_name: "EXTENSIONS_OT_userpref_show_for_update", bl_idname: "extensions.userpref_show_for_update", bl_label: "", bl_options: &["INTERNAL"], doc: "", props: &[] },
    OperatorDef { class_name: "EXTENSIONS_OT_userpref_show_package", bl_idname: "extensions.userpref_show_package", bl_label: "", bl_options: &["INTERNAL"], doc: "", props: &[
        prop("extension_id", "StringProperty(name=\"Extension ID\", description=\"The extension to show, formatted as \\\"{repo_module}.{pkg_id}\\\"\")"),
    ] },
    OperatorDef { class_name: "EXTENSIONS_OT_userpref_show_online", bl_idname: "extensions.userpref_show_online", bl_label: "", bl_options: &["INTERNAL"], doc: "", props: &[] },
    OperatorDef { class_name: "EXTENSIONS_OT_userpref_allow_online", bl_idname: "extensions.userpref_allow_online", bl_label: "", bl_options: &["INTERNAL"], doc: "", props: &[] },
    OperatorDef { class_name: "EXTENSIONS_OT_userpref_allow_online_popup", bl_idname: "extensions.userpref_allow_online_popup", bl_label: "", bl_options: &["INTERNAL"], doc: "", props: &[] },
];

/// `register()` order is `classes` order; `unregister()` reverses it.
pub fn register_order() -> Vec<&'static str> {
    OPERATORS.iter().map(|op| op.class_name).collect()
}
pub fn unregister_order() -> Vec<&'static str> {
    OPERATORS.iter().rev().map(|op| op.class_name).collect()
}
pub fn operator_by_idname(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|op| op.bl_idname == idname)
}

// --- Repo items ---------------------------------------------------------------

/// Named-tuple copy of a preferences repo, with `use_remote_url` /
/// `use_access_token` already applied.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepoItem {
    pub name: String,
    pub directory: String,
    pub source: String,
    pub remote_url: String,
    pub module: String,
    pub use_cache: bool,
    pub access_token: String,
}

/// Preferences-side repo before `repo_paths_or_none` resolution.
#[derive(Clone, Debug, Default)]
pub struct PrefsRepo {
    pub name: String,
    pub directory: String,
    pub source: String,
    pub module: String,
    pub enabled: bool,
    pub use_remote_url: bool,
    pub remote_url: String,
    pub use_cache: bool,
    pub use_access_token: bool,
    pub access_token: String,
}

impl PrefsRepo {
    pub fn to_repo_item(&self) -> RepoItem {
        RepoItem {
            name: self.name.clone(),
            directory: self.directory.clone(),
            source: self.source.clone(),
            remote_url: if self.use_remote_url {
                self.remote_url.clone()
            } else {
                String::new()
            },
            module: self.module.clone(),
            use_cache: self.use_cache,
            access_token: if self.use_access_token {
                self.access_token.clone()
            } else {
                String::new()
            },
        }
    }
}

pub fn extension_repos_read(
    repos: &[PrefsRepo],
    include_disabled: bool,
    use_active_only: bool,
    active_index: Option<usize>,
) -> Vec<RepoItem> {
    repos
        .iter()
        .enumerate()
        .filter(|(i, repo)| {
            (include_disabled || repo.enabled)
                && (!use_active_only || active_index == Some(*i))
        })
        .map(|(_, repo)| repo.to_repo_item())
        .collect()
}

pub fn repo_lookup_by_index_or_none<T>(repos: &[T], index: i32) -> Option<&T> {
    if index < 0 {
        // Python negative indexing wraps; `repo_index` default is -1 and
        // upstream relies on IndexError only out of range.
        let wrapped = repos.len() as i32 + index;
        if wrapped < 0 {
            return None;
        }
        return repos.get(wrapped as usize);
    }
    repos.get(index as usize)
}

pub fn repo_user_directory(extensions_user_resource: &str, repo_module_name: &str) -> String {
    if extensions_user_resource.is_empty() {
        return String::new();
    }
    Path::new(extensions_user_resource)
        .join(".user")
        .join(repo_module_name)
        .to_string_lossy()
        .into_owned()
}

pub fn repo_iter_valid_only<'a>(
    repos: &'a [PrefsRepo],
    exclude_remote: bool,
    exclude_system: bool,
    directory_valid: &dyn Fn(&PrefsRepo) -> bool,
) -> Vec<&'a PrefsRepo> {
    repos
        .iter()
        .filter(|repo| repo.enabled)
        .filter(|repo| !(exclude_remote && repo.use_remote_url))
        .filter(|repo| {
            !(exclude_system && !repo.use_remote_url && repo.source == "SYSTEM")
        })
        .filter(|repo| directory_valid(repo))
        .collect()
}

/// Enum items for the install-target repo: local first (DISK_DRIVE),
/// separator, then remote (INTERNET), each alphabetical by name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RepoEnumItem {
    Item {
        identifier: String,
        name: String,
        icon: &'static str,
        number: usize,
    },
    Separator,
}

pub fn rna_prop_repo_enum_valid_only_items(repos_valid: &[RepoItem]) -> Vec<RepoEnumItem> {
    let mut sorted: Vec<&RepoItem> = repos_valid.iter().collect();
    sorted.sort_by_key(|repo| repo.name.to_lowercase());
    let mut result = Vec::new();
    let mut has_local = false;
    let mut has_remote = false;
    for repo in &sorted {
        if !repo.remote_url.is_empty() {
            has_remote = true;
            continue;
        }
        has_local = true;
        let number = result.len();
        result.push(RepoEnumItem::Item {
            identifier: repo.module.clone(),
            name: repo.name.clone(),
            icon: "DISK_DRIVE",
            number,
        });
    }
    if has_remote {
        if has_local {
            result.push(RepoEnumItem::Separator);
        }
        for repo in &sorted {
            if repo.remote_url.is_empty() {
                continue;
            }
            let number = result.len();
            result.push(RepoEnumItem::Item {
                identifier: repo.module.clone(),
                name: repo.name.clone(),
                icon: "INTERNET",
                number,
            });
        }
    }
    result
}

// --- URL helpers ---------------------------------------------------------------

pub fn url_append_defaults(
    url: &str,
    platform: &str,
    blender_version: (u32, u32, u32),
    python_version: (u32, u32, u32),
) -> String {
    if url.starts_with("file://") {
        return url.to_string();
    }
    let sep = if url.contains('?') { '&' } else { '?' };
    format!(
        "{url}{sep}platform={platform}&blender_version={}.{}.{}&python_version={}.{}.{}",
        blender_version.0,
        blender_version.1,
        blender_version.2,
        python_version.0,
        python_version.1,
        python_version.2
    )
}

/// Consistent `file://` form; only UNC paths on Windows change.
pub fn url_normalize(url: &str, is_windows: bool) -> String {
    let prefix = "file://";
    if url.starts_with(prefix) && is_windows {
        let path_lstrip = url[prefix.len()..].trim_start_matches('/');
        let bytes = path_lstrip.as_bytes();
        let is_drive = bytes.len() >= 2
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':';
        if !is_drive {
            return format!("{prefix}{path_lstrip}");
        }
    }
    url.to_string()
}

pub fn preferences_repo_find_by_remote_url(
    repos: &[PrefsRepo],
    remote_url: &str,
) -> Option<usize> {
    let remote_url = remote_url.trim_end_matches('/');
    repos.iter().position(|repo| {
        repo.use_remote_url && repo.remote_url.trim_end_matches('/') == remote_url
    })
}

pub fn online_user_agent_from_blender(
    blender_version: (u32, u32, u32),
    system: &str,
    machine: &str,
    version_cycle: &str,
) -> String {
    format!(
        "Blender/{}.{}.{} ({} {}; cycle={})",
        blender_version.0, blender_version.1, blender_version.2, system, machine,
        version_cycle
    )
}

// --- Small helpers --------------------------------------------------------------

/// True = cancelled, False = finished, None = still running.
pub fn operator_finished_result(operator_result: &HashSet<&str>) -> Option<bool> {
    if operator_result.contains("CANCELLED") {
        return Some(true);
    }
    if operator_result.contains("FINISHED") {
        return Some(false);
    }
    None
}

pub fn sequence_split_with_job_limit<T: Clone>(items: &[T], job_limit: usize) -> Vec<Vec<T>> {
    if job_limit == 1 {
        return vec![items.to_vec()];
    }
    items.iter().map(|elem| vec![elem.clone()]).collect()
}

pub fn pkg_info_check_exclude_filter_ex(
    name: &str,
    tagline: &str,
    search_casefold: &str,
    translated_name: &str,
    translated_tagline: &str,
) -> bool {
    name.to_lowercase().contains(search_casefold)
        || translated_name.to_lowercase().contains(search_casefold)
        || tagline.to_lowercase().contains(search_casefold)
        || translated_tagline.to_lowercase().contains(search_casefold)
}

/// Temp files (`.` prefix, `.~temp~` suffix optionally + digits) to stage
/// as stale in a repo directory.
pub fn extensions_repo_temp_files_stale(repo_directory: &Path) -> Vec<PathBuf> {
    let (prefix, suffix) = (".", ".~temp~");
    let mut paths = Vec::new();
    if let Ok(entries) = std::fs::read_dir(repo_directory) {
        for entry in entries.flatten() {
            let filename = entry.file_name().to_string_lossy().into_owned();
            if !filename.starts_with(prefix) {
                continue;
            }
            let Some(i) = filename.rfind(suffix) else {
                continue;
            };
            let ext_end = &filename[i + suffix.len()..];
            if !ext_end.is_empty() && !ext_end.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            paths.push(entry.path());
        }
    }
    paths.sort();
    paths
}

pub fn extensions_repo_package_paths(
    repo_directory: &Path,
    pkg_id_sequence: &[String],
) -> Vec<PathBuf> {
    pkg_id_sequence
        .iter()
        .map(|pkg_id| repo_directory.join(pkg_id))
        .filter(|path| path.exists())
        .collect()
}

/// Lock failures as operator reports; the force-unlock hint shows once.
pub fn lock_result_reports(
    lock_result: &BTreeMap<String, Option<String>>,
    repos: &[RepoItem],
    report_type: &str,
) -> Vec<(String, String)> {
    let unlock_hint = "\nIf the lock was held by a Blender instance that exited unexpectedly,\nuse: \"Force Unlock Repository\" to clear the lock.\nAccess from the \"Repositories\" popover in the extensions preferences.";
    let mut reports = Vec::new();
    for (directory, error) in lock_result {
        let Some(error) = error else { continue };
        let repo_name = repos
            .iter()
            .find(|repo| &repo.directory == directory)
            .map(|repo| repo.name.as_str())
            .unwrap_or("<unknown>");
        let hint = if reports.is_empty() { unlock_hint } else { "" };
        reports.push((
            report_type.to_string(),
            format!("Repository \"{repo_name}\": {error}{hint}"),
        ));
    }
    reports
}

/// Online-action poll: message when online access is unavailable.
pub fn extensions_maybe_online_action_poll(
    online_access: bool,
    online_access_override: bool,
    repo_has_remote_url: bool,
) -> Result<(), String> {
    if !repo_has_remote_url {
        return Ok(());
    }
    if online_access {
        return Ok(());
    }
    if online_access_override {
        Err("Online access required. Launch Blender without --offline-mode".into())
    } else {
        Err("Online access required. Enable online access in System preferences".into())
    }
}

// --- Marked / shown package sets ------------------------------------------------

/// `(repo_index, pkg_id)` keys, as `blender_extension_mark`/`_show`.
pub type PkgKey = (i32, String);

#[derive(Clone, Debug, Default)]
pub struct MarkShowState {
    pub mark: BTreeSet<PkgKey>,
    pub show: BTreeSet<PkgKey>,
}

impl MarkShowState {
    pub fn mark_set(&mut self, repo_index: i32, pkg_id: &str) {
        self.mark.insert((repo_index, pkg_id.to_string()));
    }
    pub fn mark_clear(&mut self, repo_index: i32, pkg_id: &str) {
        self.mark.remove(&(repo_index, pkg_id.to_string()));
    }
    pub fn show_set(&mut self, repo_index: i32, pkg_id: &str) {
        self.show.insert((repo_index, pkg_id.to_string()));
    }
    pub fn show_clear(&mut self, repo_index: i32, pkg_id: &str) {
        self.show.remove(&(repo_index, pkg_id.to_string()));
    }
    /// Mark all visible packages (installable or uninstallable by caller).
    pub fn mark_set_all(&mut self, visible: &[PkgKey]) {
        self.mark.extend(visible.iter().cloned());
    }
    pub fn mark_clear_all(&mut self) {
        self.mark.clear();
    }
}

/// Group marked packages by repo directory, keeping only visible ones and
/// only repos/packages present in the manifest maps.
pub fn pkg_marked_by_repo(
    marked: &BTreeSet<PkgKey>,
    visible: &dyn Fn(&PkgKey) -> bool,
    repo_directories: &[String],
    pkg_ids_by_repo: &[HashSet<String>],
) -> BTreeMap<String, Vec<String>> {
    let mut repo_pkg_map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for key in marked {
        if !visible(key) {
            continue;
        }
        let (repo_index, pkg_id) = key;
        let Some(directory) = repo_directories.get(*repo_index as usize) else {
            continue;
        };
        if let Some(ids) = pkg_ids_by_repo.get(*repo_index as usize) {
            if !ids.contains(pkg_id) {
                continue;
            }
        }
        repo_pkg_map
            .entry(directory.clone())
            .or_default()
            .push(pkg_id.clone());
    }
    repo_pkg_map
}

// --- Asset libraries -------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetLibrary {
    pub name: String,
    pub remote_url: String,
    pub extension_id: String,
    pub enabled: bool,
}

pub fn extension_asset_library_id(repo_module: &str, pkg_id: &str) -> String {
    format!("{repo_module}.{pkg_id}")
}

pub fn extension_asset_library_find<'a>(
    asset_libraries: &'a [AssetLibrary],
    extension_id: &str,
) -> Option<&'a AssetLibrary> {
    asset_libraries
        .iter()
        .find(|lib| lib.extension_id == extension_id)
}

pub fn extension_asset_library_enabled_id_set(
    asset_libraries: &[AssetLibrary],
) -> HashSet<String> {
    asset_libraries
        .iter()
        .filter(|lib| !lib.extension_id.is_empty() && lib.enabled)
        .map(|lib| lib.extension_id.clone())
        .collect()
}

/// Ensure an extension-defined library entry exists with this name/URL and
/// enabled state. User-defined libraries (empty extension_id) untouched.
pub fn extension_asset_library_ensure(
    asset_libraries: &mut Vec<AssetLibrary>,
    extension_id: &str,
    name: &str,
    remote_url: &str,
    enable: bool,
) {
    if extension_id.is_empty() {
        return;
    }
    match asset_libraries
        .iter_mut()
        .find(|lib| lib.extension_id == extension_id)
    {
        Some(lib) => {
            lib.name = name.to_string();
            lib.remote_url = remote_url.to_string();
            lib.enabled = enable;
        }
        None => asset_libraries.push(AssetLibrary {
            name: name.to_string(),
            remote_url: remote_url.to_string(),
            extension_id: extension_id.to_string(),
            enabled: enable,
        }),
    }
}

pub fn extension_asset_library_disable(
    asset_libraries: &mut [AssetLibrary],
    repo_module: &str,
    pkg_id: &str,
) {
    let extension_id = extension_asset_library_id(repo_module, pkg_id);
    if let Some(lib) = asset_libraries
        .iter_mut()
        .find(|lib| lib.extension_id == extension_id)
    {
        lib.enabled = false;
    }
}

/// After repos are renamed, rewrite library extension_ids to the new
/// module names. `module_map` maps old module -> new module.
pub fn extension_asset_libraries_repos_update(
    asset_libraries: &mut [AssetLibrary],
    module_map: &HashMap<String, String>,
) {
    for lib in asset_libraries.iter_mut() {
        let Some((repo_module, pkg_id)) = lib.extension_id.split_once('.') else {
            continue;
        };
        if let Some(module_new) = module_map.get(repo_module) {
            lib.extension_id = extension_asset_library_id(module_new, pkg_id);
        }
    }
}

/// Enabled state per extension_id, for capture/restore around installs.
pub fn asset_library_state_capture(
    asset_libraries: &[AssetLibrary],
    extension_ids: &[String],
) -> Vec<(String, Option<bool>)> {
    extension_ids
        .iter()
        .map(|id| {
            (
                id.clone(),
                extension_asset_library_find(asset_libraries, id).map(|lib| lib.enabled),
            )
        })
        .collect()
}

pub fn asset_library_state_restore(
    asset_libraries: &mut [AssetLibrary],
    state: &[(String, Option<bool>)],
) {
    for (extension_id, enabled) in state {
        if let (Some(lib), Some(enabled)) = (
            asset_libraries
                .iter_mut()
                .find(|lib| &lib.extension_id == extension_id),
            enabled,
        ) {
            lib.enabled = *enabled;
        }
    }
}

// --- Wheel filtering --------------------------------------------------------------

fn python_versions_from_tag(tag: &str) -> Result<BTreeSet<Vec<u32>>, String> {
    let mut result = BTreeSet::new();
    for part in tag.split('.') {
        let digits: String = part.chars().skip_while(|c| c.is_alphabetic()).collect();
        if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
            return Err(format!("unable to parse tag {part:?}"));
        }
        if digits.len() == 1 {
            result.insert(vec![digits.parse().map_err(|_| "bad".to_string())?]);
        } else {
            result.insert(vec![
                digits[..1].parse().map_err(|_| "bad".to_string())?,
                digits[1..].parse().map_err(|_| "bad".to_string())?,
            ]);
        }
    }
    Ok(result)
}

fn platform_tag_compatible(platform_tag: &str, platform_tag_current: &str) -> bool {
    if platform_tag == "any" || platform_tag == platform_tag_current {
        return true;
    }
    if platform_tag_current.starts_with("macosx_") && platform_tag.starts_with("macosx_") {
        let arch = platform_tag_current.rsplit('_').next().unwrap_or("");
        return platform_tag.ends_with(&format!("_{arch}"))
            || platform_tag.ends_with("_universal2");
    }
    if platform_tag_current.starts_with("linux_") && platform_tag.starts_with("manylinux") {
        let arch = platform_tag_current
            .split_once('_')
            .map(|(_, a)| a)
            .unwrap_or("");
        return platform_tag.ends_with(&format!("_{arch}"));
    }
    false
}

/// Filter wheels to this platform/Python, including stable-ABI allowance
/// for older wheels. Returns compatible wheels + diagnostic messages.
pub fn extensions_wheel_filter_for_system(
    wheels: &[String],
    platform_tag_current: &str,
    python_version_current: (u32, u32),
) -> (Vec<String>, Vec<String>) {
    let platform_tag_current = platform_tag_current.replace('-', "_");
    let mut compatible = Vec::new();
    let mut messages = Vec::new();
    for wheel in wheels {
        let filename = wheel.rsplit('/').next().unwrap_or(wheel);
        if !filename.to_lowercase().ends_with(".whl") {
            messages.push("Error: wheel doesn't end with \".whl\", skipping!".into());
            continue;
        }
        let split: Vec<&str> = filename[..filename.len() - 4].split('-').collect();
        if !(5..=6).contains(&split.len()) {
            messages.push(format!(
                "Error: wheel doesn't follow naming spec \"{filename}\""
            ));
            continue;
        }
        let (python_tag, abi_tag, platform_tag) = (
            split[split.len() - 3],
            split[split.len() - 2],
            split[split.len() - 1],
        );
        if !platform_tag_compatible(platform_tag, &platform_tag_current) {
            messages.push(format!(
                "Skipping wheel for other system ({platform_tag} != {platform_tag_current}): {filename}"
            ));
            continue;
        }
        let python_versions = match python_versions_from_tag(python_tag) {
            Ok(v) => v,
            Err(e) => {
                messages.push(format!(
                    "Error: wheel \"{filename}\" unable to parse Python version {e}"
                ));
                continue;
            }
        };
        let mut is_compat = false;
        for version in &python_versions {
            if version.len() == 1 {
                if python_version_current.0 == version[0] {
                    is_compat = true;
                }
            } else if python_version_current == (version[0], version[1]) {
                is_compat = true;
            } else if abi_tag == "abi3"
                && python_version_current.0 == version[0]
                && python_version_current >= (version[0], version[1])
            {
                // Stable ABI: older wheel works on newer Python.
                is_compat = true;
            }
        }
        if !is_compat {
            messages.push(format!(
                "Skipping wheel for other Python version ({python_tag}): {filename}"
            ));
            continue;
        }
        compatible.push(wheel.clone());
    }
    (compatible, messages)
}

/// `(unique_pkg_id, absolute wheel paths)` or None when none compatible.
pub fn pkg_wheel_filter(
    repo_module: &str,
    pkg_id: &str,
    repo_directory: &Path,
    wheels_rel: &[String],
    platform_tag_current: &str,
    python_version_current: (u32, u32),
) -> Option<(String, Vec<PathBuf>)> {
    let (wheels_rel, _) = extensions_wheel_filter_for_system(
        wheels_rel,
        platform_tag_current,
        python_version_current,
    );
    if wheels_rel.is_empty() {
        return None;
    }
    let wheels_abs: Vec<PathBuf> = wheels_rel
        .iter()
        .map(|rel| repo_directory.join(pkg_id).join(rel))
        .collect();
    if wheels_abs.is_empty() {
        return None;
    }
    Some((
        format!("{EXT_BASE_PKG_IDNAME_WITH_DOT}{repo_module}.{pkg_id}"),
        wheels_abs,
    ))
}

// --- Enabled extensions ------------------------------------------------------------

/// Enabled add-on module names of one package type, from
/// `(module_name, pkg_type)` pairs.
pub fn extensions_enabled(
    enabled_modules: &[(String, String)],
    pkg_type: &str,
) -> HashSet<String> {
    enabled_modules
        .iter()
        .filter(|(_, ty)| ty == pkg_type)
        .map(|(module, _)| module.clone())
        .collect()
}

/// Pending (about to be enabled) extensions of one type, from
/// `(repo_directory, pkg_ids)` plus a type lookup.
pub fn extensions_enabled_from_repo_directory_and_pkg_id_sequence(
    repo_directory_and_pkg_id_sequence: &[(String, Vec<String>)],
    directory_to_module: &HashMap<String, String>,
    pkg_type_of: &dyn Fn(&str, &str) -> Option<String>,
    pkg_type: &str,
) -> HashSet<String> {
    let mut result = HashSet::new();
    for (directory, pkg_ids) in repo_directory_and_pkg_id_sequence {
        let Some(module) = directory_to_module.get(directory) else {
            continue;
        };
        for pkg_id in pkg_ids {
            if pkg_type_of(directory, pkg_id).as_deref() == Some(pkg_type) {
                result.insert(format!(
                    "{EXT_BASE_PKG_IDNAME_WITH_DOT}{module}.{pkg_id}"
                ));
            }
        }
    }
    result
}

pub fn extension_repos_directory_to_module_map(
    repos: &[PrefsRepo],
) -> HashMap<String, String> {
    repos
        .iter()
        .filter(|repo| repo.enabled)
        .map(|repo| (repo.directory.clone(), repo.module.clone()))
        .collect()
}

pub fn extension_repo_directory_validate_module(
    repo_directory: &Path,
    directory_to_module: &HashMap<String, String>,
) -> Option<String> {
    directory_to_module
        .get(&repo_directory.to_string_lossy().into_owned())
        .cloned()
}

// --- Command handle / non-blocking sync helper --------------------------------------

/// Modal command state: timer + batch + exit request (bpy modal omitted).
#[derive(Clone, Debug, Default)]
pub struct CommandHandle {
    pub has_modal_timer: bool,
    pub has_cmd_batch: bool,
    pub request_exit: bool,
    pub finished: bool,
    pub canceled: bool,
}

impl CommandHandle {
    pub fn op_exec_from_iter(&mut self, is_modal: bool, has_batch: bool) -> &'static str {
        if !has_batch {
            return "CANCELLED";
        }
        self.has_cmd_batch = true;
        if is_modal {
            self.has_modal_timer = true;
            "RUNNING_MODAL"
        } else {
            self.finished = true;
            "FINISHED"
        }
    }
    /// One modal step; `all_complete` comes from the batch.
    pub fn op_modal_step(&mut self, all_complete: bool) -> &'static str {
        if self.request_exit {
            self.canceled = true;
            self.has_modal_timer = false;
            return "CANCELLED";
        }
        if all_complete {
            self.finished = true;
            self.has_modal_timer = false;
            return "FINISHED";
        }
        "RUNNING_MODAL"
    }
    pub fn op_modal_cancel(&mut self) {
        self.request_exit = true;
        self.canceled = true;
        self.has_modal_timer = false;
    }
}

pub fn is_modal(background: bool, has_window: bool) -> bool {
    !background && has_window
}

/// Non-blocking sync helper state for operator draw.
#[derive(Clone, Debug, Default)]
pub struct OperatorNonBlockingSyncHelper {
    pub repo_name: String,
    pub started: bool,
    pub completed: bool,
}

impl OperatorNonBlockingSyncHelper {
    pub fn new(repo_name: &str) -> Self {
        Self {
            repo_name: repo_name.to_string(),
            started: false,
            completed: false,
        }
    }
    /// Repos to notify: the named one, or all with a remote URL.
    pub fn begin(&mut self, repos_all: &[RepoItem]) -> Vec<RepoItem> {
        self.started = true;
        let repos_notify: Vec<RepoItem> = if !self.repo_name.is_empty() {
            repos_all
                .iter()
                .filter(|repo| repo.name == self.repo_name)
                .cloned()
                .collect()
        } else {
            repos_all
                .iter()
                .filter(|repo| !repo.remote_url.is_empty())
                .cloned()
                .collect()
        };
        if repos_notify.is_empty() {
            self.completed = true;
        }
        repos_notify
    }
    /// Draw decision: Begin / Waiting(text,icon) / Done.
    pub fn draw_state(
        &mut self,
        update_in_progress: bool,
        ui_text: (&str, &str),
    ) -> DrawState {
        if !self.started {
            return DrawState::Begin;
        }
        if !update_in_progress {
            self.completed = true;
            return DrawState::Done;
        }
        DrawState::Waiting(ui_text.0.to_string(), ui_text.1.to_string())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DrawState {
    Begin,
    Waiting(String, String),
    Done,
}

/// SIGINT context state (signal installation itself is bpy/OS-side).
#[derive(Clone, Debug, Default)]
pub struct CheckSigintContext {
    pub has_interrupt: bool,
    pub entered: bool,
}
impl CheckSigintContext {
    pub fn enter(&mut self) {
        self.entered = true;
    }
    pub fn signal_handler_sigint(&mut self) {
        self.has_interrupt = true;
    }
    pub fn exit(&mut self) {
        self.entered = false;
    }
}

/// Theme file to enable: first sorted theme file in the package.
pub fn extension_theme_enable_filepath(
    repo_directory: &Path,
    pkg_idname: &str,
) -> Option<PathBuf> {
    let theme_dir = repo_directory.join(pkg_idname);
    let mut files: Vec<String> = std::fs::read_dir(&theme_dir)
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| !e.path().is_dir())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| !n.starts_with('.') && n.to_lowercase().ends_with(".xml"))
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    files.first().map(|f| theme_dir.join(f))
}

/// Find repo/pkg for a dropped archive URL by matching archive filenames
/// then the absolute URL. Returns `(repo_index, repo_name, pkg_id)`.
pub fn extension_url_find_repo_index_and_pkg_id(
    url: &str,
    repos_all: &[RepoItem],
    remote_archive_urls: &[Vec<(String, String)>],
) -> (i32, String, String) {
    let url_basename = url.rsplit('/').next().unwrap_or(url);
    for (repo_index, archives) in remote_archive_urls.iter().enumerate() {
        let repo = &repos_all[repo_index];
        if repo.remote_url.is_empty() {
            continue;
        }
        for (pkg_id, archive_url) in archives {
            let archive_basename = archive_url.rsplit('/').next().unwrap_or(archive_url);
            if url_basename != archive_basename {
                continue;
            }
            let archive_abs = if let Some(rest) = archive_url.strip_prefix("./") {
                if repo.remote_url.ends_with("index.json") {
                    format!(
                        "{}{}",
                        &repo.remote_url[..repo.remote_url.len() - "index.json".len()],
                        rest
                    )
                } else {
                    format!("{}/{}", repo.remote_url.trim_end_matches('/'), rest)
                }
            } else {
                archive_url.clone()
            };
            if archive_abs == url {
                return (repo_index as i32, repo.name.clone(), pkg_id.clone());
            }
        }
    }
    (-1, String::new(), String::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operator_table_complete() {
        assert_eq!(OPERATORS.len(), 36);
        assert_eq!(register_order()[0], "EXTENSIONS_OT_repo_sync");
        assert_eq!(
            unregister_order()[0],
            "EXTENSIONS_OT_userpref_allow_online_popup"
        );
        let install = operator_by_idname("extensions.package_install_files").unwrap();
        assert_eq!(install.props.len(), 9);
        assert!(OPERATORS
            .iter()
            .all(|op| op.bl_idname.starts_with("extensions.")));
    }

    #[test]
    fn url_normalize_unc() {
        assert_eq!(
            url_normalize("file://///HOST/share/path", true),
            "file://HOST/share/path"
        );
        assert_eq!(
            url_normalize("file:///C:/path", true),
            "file:///C:/path"
        );
        assert_eq!(url_normalize("https://x", true), "https://x");
    }

    #[test]
    fn wheel_filter_platform_and_abi() {
        let wheels = vec![
            "pkg-1.0-cp311-cp311-manylinux_2_17_x86_64.whl".to_string(),
            "pkg-1.0-cp310-abi3-manylinux_2_17_x86_64.whl".to_string(),
            "pkg-1.0-cp311-cp311-win_amd64.whl".to_string(),
            "pkg-1.0-py3-none-any.whl".to_string(),
        ];
        let (ok, _) =
            extensions_wheel_filter_for_system(&wheels, "linux-x86_64", (3, 11));
        assert_eq!(ok.len(), 3);
    }

    #[test]
    fn asset_library_ensure_and_rename() {
        let mut libs = Vec::new();
        extension_asset_library_ensure(&mut libs, "repo.pkg", "Pkg", "https://x/", true);
        assert_eq!(libs.len(), 1);
        assert!(extension_asset_library_enabled_id_set(&libs).contains("repo.pkg"));
        let map = HashMap::from([("repo".to_string(), "repo2".to_string())]);
        extension_asset_libraries_repos_update(&mut libs, &map);
        assert_eq!(libs[0].extension_id, "repo2.pkg");
    }

    #[test]
    fn repo_enum_local_then_remote() {
        let repos = vec![
            RepoItem {
                name: "Remote".into(),
                module: "remote".into(),
                remote_url: "https://x".into(),
                ..Default::default()
            },
            RepoItem {
                name: "Local".into(),
                module: "local".into(),
                ..Default::default()
            },
        ];
        let items = rna_prop_repo_enum_valid_only_items(&repos);
        assert_eq!(items.len(), 3);
        assert_eq!(items[1], RepoEnumItem::Separator);
    }

    #[test]
    fn lock_reports_hint_once() {
        let result = BTreeMap::from([
            ("/a".to_string(), Some("held".to_string())),
            ("/b".to_string(), Some("held".to_string())),
        ]);
        let reports = lock_result_reports(&result, &[], "ERROR");
        assert_eq!(reports.len(), 2);
        assert!(reports[0].1.contains("Force Unlock"));
        assert!(!reports[1].1.contains("Force Unlock"));
    }
}
