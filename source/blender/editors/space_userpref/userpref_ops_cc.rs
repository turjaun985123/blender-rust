//! Preferences operators: theme reset, auto-execution paths, asset
//! libraries, extension repositories, extension URL drop handling,
//! file association, and the search-filter operators. Operator
//! definitions carry their RNA properties; execution runs over a
//! local preferences model, with UI/file-system effects returned as
//! decisions for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_userpref/userpref_ops.cc";
pub const ORIGINAL_LINES: u32 = 1275;
pub const STATUS: &str = "written-partial: popups/file-select, callbacks, actual file deletion, platform file-association and extension-operator dispatch are modeled as decisions, not executed";

// Operator flags (WM_types).
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_INTERNAL: u32 = 1 << 8;
// DNA flags.
pub const ASSET_LIBRARY_USE_REMOTE_URL: i32 = 1 << 2;
pub const USER_EXTENSION_REPO_FLAG_DISABLED: i32 = 1 << 1;
pub const USER_EXTENSION_REPO_FLAG_USE_CUSTOM_DIRECTORY: i32 = 1 << 2;
pub const USER_EXTENSION_REPO_FLAG_USE_REMOTE_URL: i32 = 1 << 3;
pub const USER_EXTENSION_REPO_FLAG_SYNC_ON_STARTUP: i32 = 1 << 4;
pub const USER_EXTENSION_REPO_FLAG_USE_ACCESS_TOKEN: i32 = 1 << 5;
pub const FILE_MAX: usize = 1024;
pub const MAX_NAME: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum AssetLibraryAddType {
    Remote = 0,
    Local = 1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ExtensionRepoAddType {
    Remote = 0,
    Local = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind {
    Bool,
    Int,
    String,
    Enum,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Property {
    pub id: &'static str,
    pub kind: PropKind,
    pub label: &'static str,
    pub description: &'static str,
    pub default_int: i32,
    pub range: (i32, i32),
    pub soft_range: (i32, i32),
    pub max_length: usize,
    pub subtype: &'static str,
    pub hidden: bool,
    pub skip_save: bool,
    pub items: &'static [EnumItem],
    pub items_func: Option<&'static str>,
}

const fn prop(id: &'static str, kind: PropKind, label: &'static str) -> Property {
    Property {
        id,
        kind,
        label,
        description: "",
        default_int: 0,
        range: (0, 0),
        soft_range: (0, 0),
        max_length: 0,
        subtype: "",
        hidden: false,
        skip_save: false,
        items: &[],
        items_func: None,
    }
}
const fn index_prop(skip_save: bool) -> Property {
    Property {
        description: "",
        range: (0, i32::MAX),
        soft_range: (0, 1000),
        skip_save,
        ..prop("index", PropKind::Int, "Index")
    }
}
const fn copied_string(id: &'static str, max_length: usize, subtype: &'static str) -> Property {
    // Label/description are copied from the DNA RNA property at
    // registration time in the original.
    Property { max_length, subtype, skip_save: true, ..prop(id, PropKind::String, "") }
}
const fn copied_bool(id: &'static str) -> Property {
    Property { skip_save: true, ..prop(id, PropKind::Bool, "") }
}

pub const CUSTOM_LIBRARY_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "REMOTE", icon: "INTERNET", name: "Add Remote Asset Library",
        description: "Add an asset library referencing a remote repository with support for listing and updating asset libraries" },
    EnumItem { value: 1, identifier: "LOCAL", icon: "DISK_DRIVE", name: "Add Local Asset Library",
        description: "Add an asset library managed via the file system without referencing an external repository" },
];
pub const REPO_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "REMOTE", icon: "INTERNET", name: "Add Remote Repository",
        description: "Add a repository referencing a remote repository with support for listing and updating extensions" },
    EnumItem { value: 1, identifier: "LOCAL", icon: "DISK_DRIVE", name: "Add Local Repository",
        description: "Add a repository managed manually without referencing an external repository" },
];

/// Enum items visible for asset-library add: remote is hidden
/// (by dropping the first item) without the experimental flag.
pub fn custom_library_type_itemf(use_remote_libraries: bool) -> &'static [EnumItem] {
    if use_remote_libraries {
        CUSTOM_LIBRARY_TYPE_ITEMS
    } else {
        debug_assert_eq!(CUSTOM_LIBRARY_TYPE_ITEMS[0].value, AssetLibraryAddType::Remote as i32);
        &CUSTOM_LIBRARY_TYPE_ITEMS[1..]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorType {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub exec: Option<&'static str>,
    pub invoke: Option<&'static str>,
    pub ui: Option<&'static str>,
    pub poll: Option<&'static str>,
    pub flag: u32,
    pub properties: &'static [Property],
    /// File-select setup, when the operator opens a file browser.
    pub filesel: Option<&'static str>,
}

const fn ot(name: &'static str, idname: &'static str, description: &'static str) -> OperatorType {
    OperatorType {
        name,
        idname,
        description,
        exec: None,
        invoke: None,
        ui: None,
        poll: None,
        flag: 0,
        properties: &[],
        filesel: None,
    }
}

pub const OPERATORS: &[OperatorType] = &[
    OperatorType {
        exec: Some("preferences_reset_default_theme_exec"),
        flag: OPTYPE_REGISTER,
        ..ot("Reset to Default Theme", "PREFERENCES_OT_reset_default_theme", "Reset to the default theme colors")
    },
    OperatorType {
        exec: Some("preferences_autoexec_add_exec"),
        flag: OPTYPE_INTERNAL,
        ..ot("Add Auto-Execution Path", "PREFERENCES_OT_autoexec_path_add", "Add path to exclude from auto-execution")
    },
    OperatorType {
        exec: Some("preferences_autoexec_remove_exec"),
        flag: OPTYPE_INTERNAL,
        properties: &[index_prop(false)],
        ..ot("Remove Auto-Execution Path", "PREFERENCES_OT_autoexec_path_remove", "Remove path to exclude from auto-execution")
    },
    OperatorType {
        exec: Some("preferences_asset_library_add_exec"),
        invoke: Some("preferences_asset_library_add_invoke"),
        ui: Some("preferences_asset_library_add_ui"),
        flag: OPTYPE_INTERNAL | OPTYPE_REGISTER,
        filesel: Some("FILE_TYPE_FOLDER, FILE_SPECIAL, FILE_OPENFILE, WM_FILESEL_DIRECTORY, FILE_DEFAULTDISPLAY, FILE_SORT_DEFAULT"),
        properties: &[
            copied_string("name", MAX_NAME, ""),
            copied_string("remote_url", FILE_MAX, ""),
            copied_bool("use_auth_token"),
            copied_string("auth_token", 0, "PASSWORD"),
            Property {
                description: "The kind of asset library to add",
                default_int: AssetLibraryAddType::Local as i32,
                hidden: true,
                skip_save: true,
                items: CUSTOM_LIBRARY_TYPE_ITEMS,
                items_func: Some("custom_library_type_itemf"),
                ..prop("type", PropKind::Enum, "Type")
            },
        ],
        ..ot("Add Asset Library", "PREFERENCES_OT_asset_library_add",
             "Add a directory to be used by the Asset Browser as source of assets")
    },
    OperatorType {
        exec: Some("preferences_asset_library_remove_exec"),
        poll: Some("preferences_asset_library_remove_poll"),
        flag: OPTYPE_INTERNAL,
        properties: &[index_prop(false)],
        ..ot("Remove Asset Library", "PREFERENCES_OT_asset_library_remove",
             "Remove a path to a .blend file, so the Asset Browser will not attempt to show it anymore")
    },
    OperatorType {
        exec: Some("preferences_extension_repo_add_exec"),
        invoke: Some("preferences_extension_repo_add_invoke"),
        ui: Some("preferences_extension_repo_add_ui"),
        flag: OPTYPE_INTERNAL | OPTYPE_REGISTER,
        properties: &[
            copied_string("name", MAX_NAME, ""),
            copied_string("remote_url", FILE_MAX, ""),
            copied_bool("use_access_token"),
            copied_string("access_token", 0, "PASSWORD"),
            copied_bool("use_sync_on_startup"),
            copied_bool("use_custom_directory"),
            copied_string("custom_directory", FILE_MAX, "DIRPATH"),
            Property {
                description: "The kind of repository to add",
                hidden: true,
                skip_save: true,
                items: REPO_TYPE_ITEMS,
                ..prop("type", PropKind::Enum, "Type")
            },
        ],
        ..ot("Add Extension Repository", "PREFERENCES_OT_extension_repo_add",
             "Add a new repository used to store extensions")
    },
    OperatorType {
        exec: Some("preferences_extension_repo_remove_exec"),
        invoke: Some("preferences_extension_repo_remove_invoke"),
        poll: Some("preferences_extension_repo_remove_poll"),
        flag: OPTYPE_INTERNAL,
        properties: &[
            index_prop(true),
            Property {
                description: "Remove extension files when removing the repository",
                skip_save: true,
                ..prop("remove_files", PropKind::Bool, "Remove Files")
            },
        ],
        ..ot("Remove Extension Repository", "PREFERENCES_OT_extension_repo_remove",
             "Remove an extension repository")
    },
    OperatorType {
        invoke: Some("preferences_extension_url_drop_invoke"),
        properties: &[Property {
            description: "Location of the extension to install",
            ..prop("url", PropKind::String, "URL")
        }],
        ..ot("Drop Extension URL", "PREFERENCES_OT_extension_url_drop", "Handle dropping an extension URL")
    },
    OperatorType {
        exec: Some("associate_blend_exec"),
        poll: Some("associate_blend_poll"),
        ..ot("Register File Association", "PREFERENCES_OT_associate_blend",
             "Use this installation for .blend files and to display thumbnails")
    },
    OperatorType {
        exec: Some("unassociate_blend_exec"),
        poll: Some("associate_blend_poll"),
        ..ot("Remove File Association", "PREFERENCES_OT_unassociate_blend",
             "Remove this installation's associations with .blend files")
    },
    OperatorType {
        exec: Some("preferences_start_filter_exec"),
        poll: Some("ED_operator_preferences_active"),
        ..ot("Filter", "PREFERENCES_OT_start_filter", "Start entering filter text")
    },
    OperatorType {
        exec: Some("preferences_clear_filter_exec"),
        poll: Some("ED_operator_preferences_active"),
        ..ot("Clear Filter", "PREFERENCES_OT_clear_filter", "Clear the search filter")
    },
];

/// Registration order, including the extension drop-boxes.
pub fn ed_operatortypes_userpref() -> Vec<&'static str> {
    OPERATORS.iter().map(|o| o.idname).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus {
    Finished,
    Cancelled,
    RunningModal,
    PassThrough,
    Interface,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetLibrary {
    pub name: String,
    pub path: String,
    pub flag: i32,
    pub extension_id: String,
    pub has_auth_token: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepoSource {
    User,
    System,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtensionRepo {
    pub name: String,
    pub module: String,
    pub custom_dirpath: String,
    pub remote_url: String,
    pub flag: i32,
    pub source: RepoSource,
    pub has_access_token: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Preferences {
    pub autoexec_paths: Vec<String>,
    pub asset_libraries: Vec<AssetLibrary>,
    pub extension_repos: Vec<ExtensionRepo>,
    pub active_extension_repo: i32,
    pub search_string: String,
    pub is_dirty: bool,
    pub theme_reset_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reports {
    pub messages: Vec<(&'static str, String)>,
}
impl Reports {
    fn info(&mut self, msg: String) { self.messages.push(("INFO", msg)); }
    fn warning(&mut self, msg: String) { self.messages.push(("WARNING", msg)); }
    fn error(&mut self, msg: String) { self.messages.push(("ERROR", msg)); }
}

pub fn preferences_reset_default_theme_exec(prefs: &mut Preferences) -> OpStatus {
    prefs.theme_reset_count += 1;
    prefs.is_dirty = true;
    OpStatus::Finished
}

pub fn preferences_autoexec_add_exec(prefs: &mut Preferences) -> OpStatus {
    prefs.autoexec_paths.push(String::new());
    prefs.is_dirty = true;
    OpStatus::Finished
}

pub fn preferences_autoexec_remove_exec(prefs: &mut Preferences, index: i32) -> OpStatus {
    if index >= 0 && (index as usize) < prefs.autoexec_paths.len() {
        prefs.autoexec_paths.remove(index as usize);
        prefs.is_dirty = true;
    }
    OpStatus::Finished
}

/// Add an asset library; naming/ordering is the caller's
/// `ED_userpref_asset_library_new`, here the created entry is pushed.
pub fn preferences_asset_library_add_exec(
    prefs: &mut Preferences,
    library_type: AssetLibraryAddType,
    name: Option<&str>,
    directory: &str,
    remote_url: &str,
    use_auth_token: bool,
    create: impl Fn(&str, &str, AssetLibraryAddType, bool) -> AssetLibrary,
) -> OpStatus {
    let name = name.unwrap_or("");
    let lib = match library_type {
        AssetLibraryAddType::Local => create(name, directory, library_type, false),
        AssetLibraryAddType::Remote => create(name, remote_url, library_type, use_auth_token),
    };
    prefs.asset_libraries.push(lib);
    prefs.is_dirty = true;
    OpStatus::Finished
}

/// Local add without a directory opens the file selector; otherwise
/// a confirm popup ("Add Asset Library" / "Create").
pub fn preferences_asset_library_add_invoke(
    library_type: AssetLibraryAddType,
    directory_is_set: bool,
) -> OpStatus {
    if library_type == AssetLibraryAddType::Local && !directory_is_set {
        OpStatus::RunningModal
    } else {
        OpStatus::Interface
    }
}

/// Popup fields per library type, in draw order. The token field
/// only appears when authentication is enabled; its icon is locked
/// when a token is present.
pub fn preferences_asset_library_add_ui(
    library_type: AssetLibraryAddType,
    use_auth_token: bool,
    auth_token_present: bool,
) -> Vec<(&'static str, &'static str)> {
    match library_type {
        AssetLibraryAddType::Remote => {
            let mut fields = vec![("remote_url", "NONE"), ("use_auth_token", "NONE")];
            if use_auth_token {
                fields.push(("auth_token", if auth_token_present { "LOCKED" } else { "UNLOCKED" }));
            }
            fields
        }
        AssetLibraryAddType::Local => vec![("name", "NONE")],
    }
}

pub fn preferences_asset_library_remove_poll(
    prefs: &Preferences,
) -> Result<(), &'static str> {
    if prefs.asset_libraries.is_empty() {
        Err("There is no asset library to remove")
    } else {
        Ok(())
    }
}

pub fn preferences_asset_library_remove_exec(
    prefs: &mut Preferences,
    index: i32,
    reports: &mut Reports,
    remove: impl Fn(&mut Preferences, usize),
) -> OpStatus {
    if index < 0 || index as usize >= prefs.asset_libraries.len() {
        return OpStatus::Cancelled;
    }
    if !prefs.asset_libraries[index as usize].extension_id.is_empty() {
        reports.error(
            "Asset libraries defined by an extension are removed by uninstalling the extension"
                .to_string(),
        );
        return OpStatus::Cancelled;
    }
    remove(prefs, index as usize);
    prefs.is_dirty = true;
    OpStatus::Finished
}

pub fn extension_repo_default_name(repo_type: ExtensionRepoAddType) -> &'static str {
    match repo_type {
        ExtensionRepoAddType::Remote => "Remote Repository",
        ExtensionRepoAddType::Local => "User Repository",
    }
}

fn strip_trailing_slashes(path: &str) -> &str {
    path.trim_end_matches(['/', '\\'])
}
fn basename(path: &str) -> &str {
    let trimmed = strip_trailing_slashes(path);
    match trimmed.rfind(['/', '\\']) {
        Some(i) => &trimmed[i + 1..],
        None => trimmed,
    }
}

/// Module name from a directory or display name: separators and
/// dots/dashes become underscores, trailing underscores stripped.
pub fn extension_repo_module_name(source: &str) -> String {
    let mut module: String = source
        .chars()
        .map(|c| if matches!(c, '.' | '-' | '/' | '\\') { '_' } else { c })
        .collect();
    while module.ends_with('_') {
        module.pop();
    }
    module
}

pub struct ExtensionRepoAddProps<'a> {
    pub repo_type: ExtensionRepoAddType,
    pub name: Option<&'a str>,
    pub remote_url: &'a str,
    pub use_access_token: bool,
    pub access_token_present: bool,
    pub use_sync_on_startup: bool,
    pub use_custom_directory: bool,
    pub custom_directory: &'a str,
}

/// Add an extension repository, deriving name and module, applying
/// flags, activating it and reporting the addition. Callback events
/// (update pre/post, sync) are returned in order.
pub fn preferences_extension_repo_add_exec(
    prefs: &mut Preferences,
    props: &ExtensionRepoAddProps,
    remote_to_name: impl Fn(&str) -> String,
    reports: &mut Reports,
) -> (OpStatus, Vec<&'static str>) {
    let events = vec!["EXTENSION_REPOS_UPDATE_PRE"];
    let custom_directory = if props.use_custom_directory {
        strip_trailing_slashes(props.custom_directory).to_string()
    } else {
        String::new()
    };
    let mut name = props.name.unwrap_or("").to_string();
    if name.is_empty() {
        name = match props.repo_type {
            ExtensionRepoAddType::Remote => remote_to_name(props.remote_url),
            ExtensionRepoAddType::Local => {
                if props.use_custom_directory {
                    strip_trailing_slashes(basename(&custom_directory)).to_string()
                } else {
                    String::new()
                }
            }
        };
    }
    if name.is_empty() {
        name = extension_repo_default_name(props.repo_type).to_string();
    }
    let module_source = if custom_directory.is_empty() {
        name.clone()
    } else {
        basename(&custom_directory).to_string()
    };
    let mut flag = 0;
    if props.use_sync_on_startup {
        flag |= USER_EXTENSION_REPO_FLAG_SYNC_ON_STARTUP;
    }
    if props.use_custom_directory {
        flag |= USER_EXTENSION_REPO_FLAG_USE_CUSTOM_DIRECTORY;
    }
    let mut remote_url = String::new();
    let mut has_access_token = false;
    if props.repo_type == ExtensionRepoAddType::Remote {
        remote_url = props.remote_url.to_string();
        flag |= USER_EXTENSION_REPO_FLAG_USE_REMOTE_URL;
        if props.use_access_token {
            flag |= USER_EXTENSION_REPO_FLAG_USE_ACCESS_TOKEN;
            has_access_token = props.access_token_present;
        }
    }
    prefs.extension_repos.push(ExtensionRepo {
        name: name.clone(),
        module: extension_repo_module_name(&module_source),
        custom_dirpath: custom_directory,
        remote_url,
        flag,
        source: RepoSource::User,
        has_access_token,
    });
    prefs.active_extension_repo = prefs.extension_repos.len() as i32 - 1;
    prefs.is_dirty = true;
    reports.info(format!(
        "Added {} \"{}\"",
        extension_repo_default_name(props.repo_type),
        name
    ));
    let mut events = events;
    events.push("EXTENSION_REPOS_UPDATE_POST");
    events.push("EXTENSION_REPOS_SYNC");
    (OpStatus::Finished, events)
}

/// Invoke presets the name (remote leaves it unset for URL-derived
/// naming) and opens the confirm popup.
pub fn preferences_extension_repo_add_invoke(
    repo_type: ExtensionRepoAddType,
    name_is_set: bool,
) -> (Option<&'static str>, OpStatus) {
    let preset = if name_is_set {
        None
    } else if repo_type == ExtensionRepoAddType::Remote {
        None
    } else {
        Some(extension_repo_default_name(repo_type))
    };
    (preset, OpStatus::Interface)
}

pub fn preferences_extension_repo_add_ui(
    repo_type: ExtensionRepoAddType,
    use_access_token: bool,
    access_token_present: bool,
    use_custom_directory: bool,
) -> Vec<(&'static str, bool)> {
    let mut fields: Vec<(&'static str, bool)> = match repo_type {
        ExtensionRepoAddType::Remote => {
            let mut f = vec![("remote_url", true), ("use_sync_on_startup", true), ("use_access_token", true)];
            if use_access_token {
                let _ = access_token_present;
                f.push(("access_token", use_access_token));
            }
            f
        }
        ExtensionRepoAddType::Local => vec![("name", true)],
    };
    fields.push(("use_custom_directory", true));
    fields.push(("custom_directory", use_custom_directory));
    fields
}

pub fn preferences_extension_repo_remove_poll(prefs: &Preferences) -> Result<(), &'static str> {
    if prefs.extension_repos.is_empty() {
        Err("There is no extension repository to remove")
    } else {
        Ok(())
    }
}

/// Whether file removal is allowed for this repo: system local
/// repositories keep their files.
fn effective_remove_files(repo: &ExtensionRepo, remove_files: bool) -> bool {
    if remove_files
        && repo.flag & USER_EXTENSION_REPO_FLAG_USE_REMOTE_URL == 0
        && repo.source == RepoSource::System
    {
        false
    } else {
        remove_files
    }
}

/// Confirm dialog message and button for repository removal.
pub fn preferences_extension_repo_remove_invoke(
    prefs: &Preferences,
    index: i32,
    remove_files: bool,
    dirpath: &str,
    user_dirpath: &str,
) -> Option<(String, &'static str)> {
    if index < 0 || index as usize >= prefs.extension_repos.len() {
        return None;
    }
    let repo = &prefs.extension_repos[index as usize];
    let mut remove_files = effective_remove_files(repo, remove_files);
    let message = if remove_files {
        if !dirpath.is_empty() || !user_dirpath.is_empty() {
            let mut msg = "Remove all files in:".to_string();
            for path in [dirpath, user_dirpath] {
                if !path.is_empty() {
                    msg.push_str(&format!("\n\"{path}\""));
                }
            }
            msg
        } else {
            remove_files = false;
            "Remove, local files not found.".to_string()
        }
    } else {
        "Remove, keeping local files.".to_string()
    };
    let confirm = if remove_files { "Remove Repository & Files" } else { "Remove Repository" };
    Some((message, confirm))
}

pub struct RepoRemoveEffects {
    pub status: OpStatus,
    /// Directories to delete: (path, recursive). Custom directories
    /// are cleared non-recursively for safety.
    pub delete_dirs: Vec<(String, bool)>,
    pub events: Vec<&'static str>,
}

pub fn preferences_extension_repo_remove_exec(
    prefs: &mut Preferences,
    index: i32,
    remove_files: bool,
    module_is_valid: bool,
    dirpath: &str,
    dirpath_is_dir: bool,
    user_dirpath: &str,
    user_dirpath_is_dir: bool,
    reports: &mut Reports,
) -> RepoRemoveEffects {
    let cancelled = RepoRemoveEffects {
        status: OpStatus::Cancelled,
        delete_dirs: Vec::new(),
        events: Vec::new(),
    };
    if index < 0 || index as usize >= prefs.extension_repos.len() {
        return cancelled;
    }
    let repo = prefs.extension_repos[index as usize].clone();
    let mut remove_files = remove_files;
    if remove_files && !effective_remove_files(&repo, true) {
        reports.warning("Unable to remove files for \"System\" repositories".to_string());
        remove_files = false;
    }
    if remove_files && !module_is_valid {
        reports.warning(format!(
            "Unable to remove files, the module name \"{}\" is invalid and could remove non-repository files",
            repo.module
        ));
        remove_files = false;
    }
    let mut delete_dirs = Vec::new();
    if remove_files {
        if !dirpath.is_empty() && dirpath_is_dir {
            let recursive = repo.flag & USER_EXTENSION_REPO_FLAG_USE_CUSTOM_DIRECTORY == 0;
            delete_dirs.push((dirpath.to_string(), recursive));
        }
        if !user_dirpath.is_empty() && user_dirpath_is_dir {
            delete_dirs.push((user_dirpath.to_string(), true));
        }
    }
    prefs.extension_repos.remove(index as usize);
    let remaining = prefs.extension_repos.len() as i32;
    prefs.active_extension_repo = prefs.active_extension_repo.clamp(0, remaining - 1);
    prefs.is_dirty = true;
    RepoRemoveEffects {
        status: OpStatus::Finished,
        delete_dirs,
        events: vec!["EXTENSION_REPOS_UPDATE_PRE", "EXTENSION_REPOS_UPDATE_POST"],
    }
}

/// Which extension operator a dropped URL dispatches to, and
/// whether the URL property is passed along.
pub fn preferences_extension_url_drop_invoke(
    url: &str,
    internet_allowed: bool,
    operator_exists: bool,
    reports: &mut Reports,
) -> (OpStatus, &'static str, bool) {
    let url_is_file = url.starts_with("file://");
    let url_is_online = url.starts_with("http://") || url.starts_with("https://");
    let url_is_remote = url_is_file || url_is_online;
    let mut idname = if url_is_remote {
        "extensions.package_install"
    } else {
        "extensions.package_install_files"
    };
    let mut use_url = true;
    if url_is_online && !internet_allowed {
        idname = "extensions.userpref_allow_online_popup";
        use_url = false;
    }
    if operator_exists {
        (OpStatus::Finished, idname, use_url)
    } else {
        reports.error(format!("Extension operator not found \"{idname}\""));
        (OpStatus::Cancelled, idname, use_url)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Windows,
    MacOs,
    Linux,
}

pub fn associate_blend_poll(platform: Platform, is_store_install: bool) -> Result<(), &'static str> {
    match platform {
        Platform::Windows => {
            if is_store_install {
                Err("Not available for Microsoft Store installations")
            } else {
                Ok(())
            }
        }
        Platform::MacOs => Err("Windows & Linux only operator"),
        Platform::Linux => Ok(()),
    }
}

/// Register/unregister file association via the platform hook.
pub fn associate_blend_exec(
    register: bool,
    platform: Platform,
    is_store_install: bool,
    all_users: bool,
    reports: &mut Reports,
    platform_set: impl Fn(bool, bool) -> Result<(), String>,
) -> OpStatus {
    if platform == Platform::MacOs {
        return OpStatus::Cancelled;
    }
    if platform == Platform::Windows && is_store_install {
        reports.error(if register {
            "Registration not possible from Microsoft Store installations".to_string()
        } else {
            "Unregistration not possible from Microsoft Store installations".to_string()
        });
        return OpStatus::Cancelled;
    }
    match platform_set(register, all_users) {
        Ok(()) => {
            reports.info(if register {
                "File association registered".to_string()
            } else {
                "File association unregistered".to_string()
            });
            OpStatus::Finished
        }
        Err(msg) => {
            reports.error(if msg.is_empty() {
                if register {
                    "Unable to register file association".to_string()
                } else {
                    "Unable to unregister file association".to_string()
                }
            } else {
                msg
            });
            OpStatus::Cancelled
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragKind {
    String,
    Path,
    Other,
}

/// End index of a `scheme://` prefix, 0 when there is none.
pub fn remote_scheme_end(s: &str) -> usize {
    match s.find("://") {
        Some(i) if i > 0 && s[..i].chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')) => {
            i + 3
        }
        _ => 0,
    }
}

fn path_extension(s: &str) -> Option<&str> {
    let base = basename(s);
    base.rfind('.').map(|i| &base[i..])
}

/// Dragged text is an extension when it is a single-line URL ending
/// in `.zip` (query stripped) or under a known repository prefix.
pub fn drop_extension_url_poll(
    kind: DragKind,
    text: &str,
    has_known_repo_prefix: bool,
) -> bool {
    if kind != DragKind::String {
        return false;
    }
    if remote_scheme_end(text) == 0 {
        return false;
    }
    if text.contains('\n') {
        return false;
    }
    let stripped = text.split('?').next().unwrap_or(text);
    let has_known_extension = path_extension(stripped)
        .map(|ext| ext.eq_ignore_ascii_case(".zip"))
        .unwrap_or(false);
    has_known_extension || has_known_repo_prefix
}

pub fn drop_extension_path_poll(kind: DragKind, path: &str) -> bool {
    kind == DragKind::Path
        && path_extension(path)
            .map(|ext| ext.eq_ignore_ascii_case(".zip"))
            .unwrap_or(false)
}

/// Copy the dragged URL/path into the operator's `url` property.
pub fn drop_extension_copy(drag_value: &str) -> (&'static str, String) {
    ("url", drag_value.to_string())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DropBox {
    pub map: &'static str,
    pub space_type: i32,
    pub region_type: i32,
    pub operator: &'static str,
    pub poll: &'static str,
    pub copy: &'static str,
}

pub fn ed_dropbox_drop_extension() -> Vec<DropBox> {
    vec![
        DropBox {
            map: "Window",
            space_type: 0,
            region_type: 0,
            operator: "PREFERENCES_OT_extension_url_drop",
            poll: "drop_extension_url_poll",
            copy: "drop_extension_url_copy",
        },
        DropBox {
            map: "Window",
            space_type: 0,
            region_type: 0,
            operator: "PREFERENCES_OT_extension_url_drop",
            poll: "drop_extension_path_poll",
            copy: "drop_extension_path_copy",
        },
    ]
}

/// Start filter: focus the navigation region's `search_filter`.
pub fn preferences_start_filter_exec() -> (&'static str, i32) {
    ("search_filter", 4)
}

/// Clear filter: the original writes a NUL over the first byte of
/// the search string, leaving its length untouched; the visible
/// string becomes empty. Modeled faithfully.
pub fn preferences_clear_filter_exec(prefs: &mut Preferences) -> OpStatus {
    if !prefs.search_string.is_empty() {
        prefs.search_string.replace_range(0..1, "\0");
    }
    OpStatus::Finished
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn operator_table() {
        assert_eq!(OPERATORS.len(), 12);
        assert_eq!(ed_operatortypes_userpref()[0], "PREFERENCES_OT_reset_default_theme");
        let add = &OPERATORS[3];
        assert_eq!(add.properties.len(), 5);
        assert_eq!(add.properties[4].default_int, 1);
        assert_eq!(custom_library_type_itemf(false).len(), 1);
        assert_eq!(custom_library_type_itemf(true).len(), 2);
        assert_eq!(ed_dropbox_drop_extension().len(), 2);
    }
    #[test]
    fn simple_ops() {
        let mut prefs = Preferences::default();
        assert_eq!(preferences_reset_default_theme_exec(&mut prefs), OpStatus::Finished);
        preferences_autoexec_add_exec(&mut prefs);
        preferences_autoexec_add_exec(&mut prefs);
        preferences_autoexec_remove_exec(&mut prefs, 0);
        assert_eq!(prefs.autoexec_paths.len(), 1);
        prefs.search_string = "font".to_string();
        preferences_clear_filter_exec(&mut prefs);
        assert_eq!(prefs.search_string, "\0ont");
        assert_eq!(preferences_start_filter_exec().0, "search_filter");
    }
    #[test]
    fn extension_repo_add_remove() {
        let mut prefs = Preferences::default();
        let mut reports = Reports::default();
        let props = ExtensionRepoAddProps {
            repo_type: ExtensionRepoAddType::Local,
            name: None,
            remote_url: "",
            use_access_token: false,
            access_token_present: false,
            use_sync_on_startup: true,
            use_custom_directory: true,
            custom_directory: "/home/user/my-extensions/",
        };
        let (status, events) = preferences_extension_repo_add_exec(
            &mut prefs, &props, |_| String::new(), &mut reports,
        );
        assert_eq!(status, OpStatus::Finished);
        assert_eq!(events.len(), 3);
        assert_eq!(prefs.extension_repos[0].name, "my-extensions");
        assert_eq!(prefs.extension_repos[0].module, "my_extensions");
        assert_ne!(prefs.extension_repos[0].flag & USER_EXTENSION_REPO_FLAG_SYNC_ON_STARTUP, 0);
        let (msg, confirm) =
            preferences_extension_repo_remove_invoke(&prefs, 0, true, "/data/repo", "").unwrap();
        assert!(msg.contains("/data/repo"));
        assert_eq!(confirm, "Remove Repository & Files");
        let effects = preferences_extension_repo_remove_exec(
            &mut prefs, 0, true, true, "/data/repo", true, "", false, &mut reports,
        );
        assert_eq!(effects.status, OpStatus::Finished);
        // Custom directory: non-recursive delete.
        assert_eq!(effects.delete_dirs, vec![("/data/repo".to_string(), false)]);
        assert!(prefs.extension_repos.is_empty());
    }
    #[test]
    fn drop_and_associate() {
        assert!(drop_extension_url_poll(DragKind::String, "https://x.org/a.zip?r=1", false));
        assert!(!drop_extension_url_poll(DragKind::String, "https://x.org/a.tar", false));
        assert!(drop_extension_url_poll(DragKind::String, "https://x.org/repo", true));
        assert!(!drop_extension_url_poll(DragKind::String, "https://x.org/a.zip\nb", false));
        assert!(drop_extension_path_poll(DragKind::Path, "/tmp/A.ZIP"));
        let mut reports = Reports::default();
        let (status, idname, use_url) =
            preferences_extension_url_drop_invoke("https://x.org/a.zip", false, true, &mut reports);
        assert_eq!(status, OpStatus::Finished);
        assert_eq!(idname, "extensions.userpref_allow_online_popup");
        assert!(!use_url);
        assert!(associate_blend_poll(Platform::Linux, false).is_ok());
        assert!(associate_blend_poll(Platform::MacOs, false).is_err());
        let status = associate_blend_exec(true, Platform::Linux, false, false, &mut reports, |_, _| Ok(()));
        assert_eq!(status, OpStatus::Finished);
    }
    #[test]
    fn asset_library_ops() {
        let mut prefs = Preferences::default();
        let mut reports = Reports::default();
        assert!(preferences_asset_library_remove_poll(&prefs).is_err());
        preferences_asset_library_add_exec(
            &mut prefs, AssetLibraryAddType::Local, None, "/libs", "", false,
            |name, path, _, _| AssetLibrary {
                name: name.to_string(),
                path: path.to_string(),
                flag: 0,
                extension_id: "ext".to_string(),
                has_auth_token: false,
            },
        );
        assert_eq!(prefs.asset_libraries.len(), 1);
        // Extension-owned libraries cannot be removed here.
        let status = preferences_asset_library_remove_exec(&mut prefs, 0, &mut reports, |p, i| {
            p.asset_libraries.remove(i);
        });
        assert_eq!(status, OpStatus::Cancelled);
        assert_eq!(
            preferences_asset_library_add_invoke(AssetLibraryAddType::Local, false),
            OpStatus::RunningModal
        );
        assert_eq!(preferences_asset_library_add_ui(AssetLibraryAddType::Remote, true, true).len(), 3);
    }
}
