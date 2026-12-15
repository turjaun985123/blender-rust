//! Rust port of `scripts/addons_core/bl_pkg/__init__.py`.
//! Blender Extensions add-on entry point: add-on metadata, repository
//! statistics / notification selection, remote asset-library sync
//! bookkeeping, repository-update handler wrapping ("monkeypatching"),
//! theme-preset menu entries and WindowManager property registration.
//! Decision and bookkeeping logic is ported over stand-ins; actually
//! executing `bpy` (class/property/handler registration, operators,
//! timers, the listing downloader) is the named omission.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};

pub const ORIGINAL_PATH: &str = "scripts/addons_core/bl_pkg/__init__.py";
pub const ORIGINAL_LINES: u32 = 1080;
pub const STATUS: &str = "written-partial: bpy execution (class/property/handler/CLI registration, preferences and WindowManager mutation, listing-downloader and sync-mutex internals, TOML/manifest parsing in bl_extension_utils) omitted";

/// `bl_info` add-on metadata, extracted in full.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlInfo {
    pub name: &'static str,
    pub author: &'static str,
    pub version: (u32, u32, u32),
    pub blender: (u32, u32, u32),
    pub location: &'static str,
    pub description: &'static str,
    pub warning: &'static str,
    pub support: &'static str,
    pub category: &'static str,
}

pub const BL_INFO: BlInfo = BlInfo {
    name: "Blender Extensions",
    // Displayed as the maintainer, so show the foundation
    // (original author: Campbell Barton).
    author: "Blender Foundation",
    version: (0, 0, 1),
    blender: (4, 0, 0),
    location: "Edit -> Preferences -> Extensions",
    description: "Extension repository support for remote repositories",
    warning: "",
    support: "OFFICIAL",
    category: "System",
};

/// Auto-refresh remote asset libraries once per day.
pub const REMOTE_ASSET_LIBS_AUTOSYNC_PERIOD_SEC: u64 = 3600 * 24;

/// Sub-modules reloaded by `_local_module_reload` when the add-on module is
/// re-executed with `bpy` already in locals, in reload order.
pub const LOCAL_MODULE_RELOAD_ORDER: &[&str] = &[
    "bl_extension_cli",
    "bl_extension_notify",
    "bl_extension_ops",
    "bl_extension_ui",
    "bl_extension_utils",
];

pub fn local_module_reload_plan(bpy_already_loaded: bool) -> &'static [&'static str] {
    if bpy_already_loaded {
        LOCAL_MODULE_RELOAD_ORDER
    } else {
        &[]
    }
}

// -----------------------------------------------------------------------------
// Status Info

/// Text shown in the UI while an operation runs (`StatusInfoUI`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatusInfoUi {
    pub title: String,
    /// `(kind, line)` pairs; kind is always `"STATUS"` from messages.
    pub log: Vec<(String, String)>,
    pub running: bool,
}

impl StatusInfoUi {
    pub fn new() -> Self {
        Self::default()
    }

    /// Replace the log from a multi-line message. Blank (after right-strip)
    /// lines are dropped, an `"Info: "` prefix is not shown, and an
    /// all-blank message leaves the previous state untouched.
    pub fn from_message(&mut self, title: &str, text: &str) {
        let mut log_new: Vec<(String, String)> = Vec::new();
        for line in text.split('\n') {
            let line = line.trim_end();
            if line.is_empty() {
                continue;
            }
            let line = line.strip_prefix("Info: ").unwrap_or(line);
            log_new.push(("STATUS".to_string(), line.to_string()));
        }
        if log_new.is_empty() {
            return;
        }
        self.title = title.to_string();
        self.running = false;
        self.log = log_new;
    }
}

/// Session cookie: the (unique per session) temporary directory path.
/// Deliberately not a constant, as it may change at run time.
pub fn cookie_from_session(tempdir: &str) -> &str {
    tempdir
}

// -----------------------------------------------------------------------------
// Shared Low Level Utilities

/// The manifest fields this module reads after TOML parsing (parsing and
/// full validation live in `bl_extension_utils` / `bl_extension_ops`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ManifestFields {
    pub blender_version_min: String,
    pub blender_version_max: String,
    pub platforms: Vec<String>,
    /// `wheels` entry; empty when absent.
    pub wheels: Vec<String>,
}

/// Outcome of `manifest_compatible_with_wheel_data_or_error`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ManifestWheelCheck {
    pub error: Option<String>,
    /// Non-fatal diagnostics the original prints.
    pub warnings: Vec<String>,
    /// Absolute wheel paths collected for the caller, when filtering ran
    /// and succeeded.
    pub wheels_abs: Option<Vec<String>>,
}

/// Check a package manifest against this system, collecting wheel paths.
/// Closures stand in for `pkg_manifest_dict_is_valid_or_error(from_repo=
/// False, strict=False)`, `python_versions_from_wheels`,
/// `pkg_manifest_params_compatible_or_error_for_this_system` and
/// `pkg_wheel_filter`. Check order (read, validate, wheel versions,
/// compatibility, wheel filter) and error strings match the original;
/// wheel-version and wheel-filter failures are warnings, not errors.
#[allow(clippy::too_many_arguments)]
pub fn manifest_compatible_with_wheel_data_or_error<V, P, C, W>(
    pkg_manifest_filepath: &str,
    repo_module: &str,
    pkg_id: &str,
    repo_directory: &str,
    manifest: Result<ManifestFields, String>,
    validate: V,
    python_versions_from_wheels: P,
    compatible: C,
    wheel_filter: W,
) -> ManifestWheelCheck
where
    V: FnOnce(&ManifestFields) -> Option<String>,
    P: FnOnce(&[String]) -> Result<Vec<Vec<u32>>, String>,
    C: FnOnce(&str, &str, &[String], &[String]) -> Option<String>,
    W: FnOnce(&str, &str, &str, &[String]) -> Result<Vec<String>, String>,
{
    let mut result = ManifestWheelCheck::default();
    let manifest = match manifest {
        Ok(manifest) => manifest,
        Err(ex) => {
            result.error = Some(format!("Error reading TOML data {ex}"));
            return result;
        }
    };
    if let Some(error) = validate(&manifest) {
        result.error = Some(error);
        return result;
    }
    let wheels_rel: &[String] = &manifest.wheels;
    let mut python_versions: Vec<String> = Vec::new();
    if !wheels_rel.is_empty() {
        match python_versions_from_wheels(wheels_rel) {
            Ok(versions) => {
                python_versions = versions
                    .iter()
                    .map(|v| v.iter().map(|i| i.to_string()).collect::<Vec<_>>().join("."))
                    .collect();
            }
            Err(ex) => result.warnings.push(format!(
                "Error extracting Python version from wheels: {ex} from \"{pkg_manifest_filepath}\""
            )),
        }
    }
    if let Some(error) = compatible(
        &manifest.blender_version_min,
        &manifest.blender_version_max,
        &manifest.platforms,
        &python_versions,
    ) {
        result.error = Some(error);
        return result;
    }
    // The caller may need to collect wheels when refreshing.
    if !wheels_rel.is_empty() {
        match wheel_filter(repo_module, pkg_id, repo_directory, wheels_rel) {
            Ok(wheels_abs) => result.wheels_abs = Some(wheels_abs),
            Err(ex) => result.warnings.push(format!(
                "Error parsing wheel versions: {ex} from \"{pkg_manifest_filepath}\""
            )),
        }
    }
    result
}

// -----------------------------------------------------------------------------
// Repositories (preferences stand-in)

/// One entry of `preferences.extensions.repos`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepoItemPrefs {
    pub name: String,
    pub directory: String,
    pub remote_url: String,
    pub source: String,
    pub module: String,
    pub access_token: String,
    pub enabled: bool,
    pub use_remote_url: bool,
    pub use_sync_on_startup: bool,
    pub use_cache: bool,
    /// `repo_item.as_pointer()` identity, for rename/removal tracking.
    pub pointer: u64,
}

/// `(directory, remote_url)`, or `(None, None)` when the directory is unset
/// or a remote repository has no URL. Local repositories report `""`.
pub fn repo_paths_or_none(repo_item: &RepoItemPrefs) -> (Option<&str>, Option<&str>) {
    if repo_item.directory.is_empty() {
        return (None, None);
    }
    if repo_item.use_remote_url {
        if repo_item.remote_url.is_empty() {
            return (None, None);
        }
        (Some(&repo_item.directory), Some(&repo_item.remote_url))
    } else {
        (Some(&repo_item.directory), Some(""))
    }
}

/// The active repository, or `None` for a negative / out-of-range index.
pub fn repo_active_or_none(repos: &[RepoItemPrefs], active_repo: i32) -> Option<&RepoItemPrefs> {
    if active_repo < 0 {
        return None;
    }
    repos.get(active_repo as usize)
}

/// A package entry as far as statistics need it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PkgEntry {
    pub version: String,
    pub blocked: bool,
    /// Manifest `type` (`"add-on"`, `"theme"`, `"asset-library"`, ...).
    pub pkg_type: String,
}

pub type PkgManifest = BTreeMap<String, PkgEntry>;

/// Count installed packages whose remote version differs. Missing local or
/// remote data counts zero; local-only packages are skipped.
pub fn repo_stats_calc_outdated_for_repo_directory(
    pkg_manifest_local: Option<&PkgManifest>,
    pkg_manifest_remote: Option<&PkgManifest>,
) -> usize {
    let (Some(local), Some(remote)) = (pkg_manifest_local, pkg_manifest_remote) else {
        return 0;
    };
    local
        .iter()
        .filter(|(pkg_id, item_local)| {
            remote
                .get(*pkg_id)
                .is_some_and(|item_remote| item_remote.version != item_local.version)
        })
        .count()
}

/// Directories worth checking for blocked packages: enabled, remote, with a
/// URL and an existing directory. De-duplicated, as in the original's set.
pub fn repo_stats_blocked_directory_subset<F: Fn(&str) -> bool>(
    repos: &[RepoItemPrefs],
    is_dir: F,
) -> BTreeSet<String> {
    repos
        .iter()
        .filter(|r| r.enabled && r.use_remote_url && !r.remote_url.is_empty())
        .map(|r| r.directory.clone())
        .filter(|directory| is_dir(directory))
        .collect()
}

/// Count installed packages blocked in the remote listing, over paired
/// (remote, local) manifests; pairs with missing data are skipped.
pub fn repo_stats_calc_blocked<'a, I>(manifest_pairs: I) -> usize
where
    I: IntoIterator<Item = (Option<&'a PkgManifest>, Option<&'a PkgManifest>)>,
{
    let mut block_count = 0;
    for (remote, local) in manifest_pairs {
        let (Some(remote), Some(local)) = (remote, local) else {
            continue;
        };
        for pkg_id in local.keys() {
            if remote.get(pkg_id).is_some_and(|item| item.blocked) {
                block_count += 1;
            }
        }
    }
    block_count
}

/// Window-manager counters written by `repo_stats_calc`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RepoStats {
    pub extensions_updates: usize,
    pub extensions_blocked: usize,
}

/// Recompute update/blocked counters. `None` in background mode
/// (statistics are a UI concern). Missing repository directories are
/// ignored so unrelated repositories don't bother the user with errors.
pub fn repo_stats_calc<D, O, B>(
    background: bool,
    repos: &[RepoItemPrefs],
    is_dir: D,
    outdated_for_directory: O,
    blocked: B,
) -> Option<RepoStats>
where
    D: Fn(&str) -> bool,
    O: Fn(&str) -> usize,
    B: FnOnce() -> usize,
{
    if background {
        return None;
    }
    let mut package_count = 0;
    for repo_item in repos {
        if !repo_item.enabled || !repo_item.use_remote_url || repo_item.remote_url.is_empty() {
            continue;
        }
        if !is_dir(&repo_item.directory) {
            continue;
        }
        package_count += outdated_for_directory(&repo_item.directory);
    }
    Some(RepoStats {
        extensions_updates: package_count,
        extensions_blocked: blocked(),
    })
}

/// `print_debug`: the message to print, only when `bpy.app.debug` is set.
pub fn print_debug(debug: bool, message: String) -> Option<String> {
    debug.then_some(message)
}

// -----------------------------------------------------------------------------
// Repositories to Notify

/// Repository snapshot handed to the notification sync (`RepoItem`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepoNotifyItem {
    pub name: String,
    pub directory: String,
    pub source: String,
    pub remote_url: String,
    pub module: String,
    pub use_cache: bool,
    pub access_token: String,
}

/// One directory entry probed when deciding whether a repository is empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DirEntryProbe {
    pub name: String,
    pub is_dir: bool,
    /// A package manifest exists inside this entry.
    pub has_manifest: bool,
}

/// A repository "has packages" when it contains a non-hidden sub-directory
/// holding a package manifest: possibly false-positive, never
/// false-negative, which is the trade-off the original accepts.
pub fn repo_directory_has_packages(is_dir: bool, entries: &[DirEntryProbe]) -> bool {
    is_dir
        && entries
            .iter()
            .any(|e| e.is_dir && !e.name.starts_with('.') && e.has_manifest)
}

/// Repositories to check for update notifications, each paired with whether
/// an online sync should run. Sync is all-or-none (avoid bothering users
/// multiple times a day): it runs when any sync-on-startup repository's
/// index is outdated, and then only for sync-on-startup repositories.
/// Empty repositories are skipped.
pub fn repos_to_notify<P, O>(
    repos: &[RepoItemPrefs],
    probe_directory: P,
    repo_index_outdated: O,
) -> Vec<(RepoNotifyItem, bool)>
where
    P: Fn(&str) -> (bool, Vec<DirEntryProbe>),
    O: Fn(&str) -> bool,
{
    let mut repos_remote: Vec<&RepoItemPrefs> = Vec::new();
    for repo_item in repos {
        if !repo_item.enabled || !repo_item.use_remote_url || repo_item.remote_url.is_empty() {
            continue;
        }
        let (is_dir, entries) = probe_directory(&repo_item.directory);
        if !repo_directory_has_packages(is_dir, &entries) {
            continue;
        }
        repos_remote.push(repo_item);
    }
    let do_online_sync = repos_remote
        .iter()
        .any(|r| r.use_sync_on_startup && repo_index_outdated(&r.directory));
    repos_remote
        .into_iter()
        .map(|repo_item| {
            (
                RepoNotifyItem {
                    name: repo_item.name.clone(),
                    directory: repo_item.directory.clone(),
                    source: if repo_item.use_remote_url {
                        String::new()
                    } else {
                        repo_item.source.clone()
                    },
                    remote_url: repo_item.remote_url.clone(),
                    module: repo_item.module.clone(),
                    use_cache: repo_item.use_cache,
                    access_token: repo_item.access_token.clone(),
                },
                repo_item.use_sync_on_startup && do_online_sync,
            )
        })
        .collect()
}

// -----------------------------------------------------------------------------
// Remote Asset Libraries

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadStatus {
    Loading,
    FinishedSuccessfully,
    Failed,
}

/// A running listing download, kept referenced until it finishes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListingDownloader {
    pub remote_url: String,
    pub local_path: PathBuf,
    pub status: DownloadStatus,
    pub error_message: String,
}

/// Why a remote asset-library sync did or did not start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RemoteSyncDecision {
    /// Background mode: updates must be triggered explicitly.
    SkipBackground,
    /// Not a remote library.
    SkipEmptyUrl,
    /// Only HTTP(S) can be downloaded; carries the printed message.
    SkipUnsupportedSchema(String),
    /// Online access is turned off; carries the printed message.
    SkipOnlineAccess(String),
    /// Listing is more recent than `only_if_older_than_sec`.
    SkipRecent,
    /// Another Blender is already syncing this library.
    SkipLocked(String),
    /// Start downloading (after signalling loading has begun).
    Start,
}

/// The guard chain of `remote_asset_library_sync`, in original order.
pub fn remote_asset_library_sync_decision(
    background: bool,
    asset_library_url: &str,
    online_access: bool,
    only_if_older_than_sec: u64,
    is_more_recent_than: bool,
    mutex_locked: bool,
) -> RemoteSyncDecision {
    if background {
        return RemoteSyncDecision::SkipBackground;
    }
    if asset_library_url.is_empty() {
        return RemoteSyncDecision::SkipEmptyUrl;
    }
    let supported_schemas = ["http://", "https://"];
    if !supported_schemas
        .iter()
        .any(|schema| asset_library_url.starts_with(schema))
    {
        return RemoteSyncDecision::SkipUnsupportedSchema(format!(
            "  skipping {asset_library_url:?}, can only handle {}",
            supported_schemas.join(", ")
        ));
    }
    if !online_access {
        return RemoteSyncDecision::SkipOnlineAccess(format!(
            "  skipping {asset_library_url:?}, online access is not allowed,"
        ));
    }
    if only_if_older_than_sec != 0 && is_more_recent_than {
        return RemoteSyncDecision::SkipRecent;
    }
    if !mutex_locked {
        return RemoteSyncDecision::SkipLocked(format!(
            "  skipping {asset_library_url:?}, another Blender is already syncing this asset library,"
        ));
    }
    RemoteSyncDecision::Start
}

/// WindowManager asset-library status signal to emit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AssetLibraryStatusSignal {
    BeginLoading(String),
    PingStillLoading(String),
    PingMetafilesInPlace(String),
    PingLoadedNewPages(String),
    FinishedLoading(String),
    FailedLoading { url: String, message: String },
    /// `on_done_callback` fired while still loading (should not happen).
    UnexpectedDoneWhileLoading,
}

/// Registry of in-flight downloaders (`_downloaders`).
#[derive(Clone, Debug, Default)]
pub struct DownloaderRegistry {
    pub downloaders: Vec<ListingDownloader>,
}

impl DownloaderRegistry {
    /// Cancel every download. The original iterates a copy because
    /// cancelling triggers the done callback, which removes entries;
    /// returns the cancelled downloaders in order.
    pub fn cancel_all(&mut self) -> Vec<ListingDownloader> {
        std::mem::take(&mut self.downloaders)
    }

    /// `_remote_asset_library_sync_done`: remove the downloader and report
    /// its final status. The caller must unlock the sync mutex for the
    /// returned path in all cases (the original's `finally`).
    pub fn on_done(&mut self, remote_url: &str) -> Option<(AssetLibraryStatusSignal, PathBuf)> {
        let index = self
            .downloaders
            .iter()
            .position(|d| d.remote_url == remote_url)?;
        let downloader = self.downloaders.remove(index);
        let signal = match downloader.status {
            DownloadStatus::Loading => AssetLibraryStatusSignal::UnexpectedDoneWhileLoading,
            DownloadStatus::FinishedSuccessfully => {
                AssetLibraryStatusSignal::FinishedLoading(downloader.remote_url.clone())
            }
            DownloadStatus::Failed => AssetLibraryStatusSignal::FailedLoading {
                url: downloader.remote_url.clone(),
                message: downloader.error_message.clone(),
            },
        };
        Some((signal, downloader.local_path))
    }
}

/// `_remote_asset_library_sync_update`: ping only while still loading.
pub fn remote_asset_library_sync_update(
    downloader: &ListingDownloader,
) -> Option<AssetLibraryStatusSignal> {
    (downloader.status == DownloadStatus::Loading)
        .then(|| AssetLibraryStatusSignal::PingStillLoading(downloader.remote_url.clone()))
}

pub fn remote_asset_library_sync_metafiles_done(
    downloader: &ListingDownloader,
) -> AssetLibraryStatusSignal {
    AssetLibraryStatusSignal::PingMetafilesInPlace(downloader.remote_url.clone())
}

pub fn remote_asset_library_sync_new_page_done(
    downloader: &ListingDownloader,
) -> AssetLibraryStatusSignal {
    AssetLibraryStatusSignal::PingLoadedNewPages(downloader.remote_url.clone())
}

/// One asset library from preferences, as far as periodic sync needs it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetLibraryPrefs {
    pub remote_url: String,
    pub path: String,
    pub auth_token: String,
    pub available: bool,
    pub use_remote_url: bool,
}

/// One periodic sync: `(url, auth_token, local_path, only_if_older_than)`.
pub type PeriodicSync = (String, String, PathBuf, u64);

/// `_remote_asset_library_sync_all_periodic`: available remote libraries
/// (extensions-repository token overriding the library's own when present),
/// plus online essentials when enabled. Empty when online access or the
/// experimental feature is off.
pub fn remote_asset_library_sync_all_periodic<T>(
    online_access: bool,
    use_remote_asset_libraries: bool,
    asset_libraries: &[AssetLibraryPrefs],
    auth_token_override: T,
    online_essentials: Option<(String, String)>,
) -> Vec<PeriodicSync>
where
    T: Fn(&str) -> Option<String>,
{
    if !online_access || !use_remote_asset_libraries {
        return Vec::new();
    }
    let mut syncs: Vec<PeriodicSync> = asset_libraries
        .iter()
        .filter(|lib| lib.available && lib.use_remote_url)
        .map(|lib| {
            let auth_token =
                auth_token_override(&lib.remote_url).unwrap_or_else(|| lib.auth_token.clone());
            (
                lib.remote_url.clone(),
                auth_token,
                PathBuf::from(&lib.path),
                REMOTE_ASSET_LIBS_AUTOSYNC_PERIOD_SEC,
            )
        })
        .collect();
    // Online essentials is not a preference; appended with no token.
    if let Some((remote_url, cache_path)) = online_essentials {
        syncs.push((
            remote_url,
            String::new(),
            PathBuf::from(cache_path),
            REMOTE_ASSET_LIBS_AUTOSYNC_PERIOD_SEC,
        ));
    }
    syncs
}

/// `_remote_asset_library_restore_backups`: `(url, path)` pairs whose
/// listing backup should be restored if no other Blender holds the lock.
pub fn remote_asset_library_restore_backups(
    use_remote_asset_libraries: bool,
    asset_libraries: &[AssetLibraryPrefs],
) -> Vec<(String, PathBuf)> {
    if !use_remote_asset_libraries {
        return Vec::new();
    }
    asset_libraries
        .iter()
        .filter(|lib| lib.available && lib.use_remote_url)
        .map(|lib| (lib.remote_url.clone(), PathBuf::from(&lib.path)))
        .collect()
}

// -----------------------------------------------------------------------------
// Remote Asset Library Authentication

/// What `extension_asset_library_repo_and_item_from_url` resolved to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetLibraryRepoMatch {
    pub repo_directory: String,
    pub repo_access_token: String,
    /// The manifest requests authentication for this asset library.
    pub auth_requested: bool,
    /// `assetlib_auth_method_from_directory`, e.g. `"FROM_REPOSITORY"`.
    pub auth_method: String,
}

/// `asset_auth_token_from_url`: a token is passed only when the library
/// comes from an extensions repository, its manifest requests auth, and
/// the repository declares a single repository-wide token.
pub fn asset_auth_token_from_url(resolved: Option<AssetLibraryRepoMatch>) -> Option<String> {
    let resolved = resolved?;
    if !resolved.auth_requested {
        return None;
    }
    if resolved.auth_method == "FROM_REPOSITORY" {
        return Some(resolved.repo_access_token);
    }
    None
}

// -----------------------------------------------------------------------------
// Handlers

/// Outcome of the `extension_repos_sync` handler.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReposSyncAction {
    /// Background, non-remote repo, or online access off for non-`file://`.
    Skip,
    /// Repository disabled/invalid: absent from the readable list.
    SkipUnknownRepo,
    /// Queue non-blocking immediate update for these names; refresh the
    /// preferences update text.
    NotifyImmediately(Vec<String>),
}

pub fn extension_repos_sync(
    background: bool,
    repo_name: &str,
    repo_use_remote_url: bool,
    repo_remote_url: &str,
    online_access: bool,
    readable_repo_names: &[String],
) -> ReposSyncAction {
    if background || !repo_use_remote_url {
        return ReposSyncAction::Skip;
    }
    if !online_access && !repo_remote_url.starts_with("file://") {
        return ReposSyncAction::Skip;
    }
    let repos_notify: Vec<String> = readable_repo_names
        .iter()
        .filter(|name| name.as_str() == repo_name)
        .cloned()
        .collect();
    if repos_notify.is_empty() {
        return ReposSyncAction::SkipUnknownRepo;
    }
    ReposSyncAction::NotifyImmediately(repos_notify)
}

/// `extension_repos_files_clear` deletion plan: the private directory (when
/// present) plus every entry containing a package manifest. Only known
/// package/meta-data locations are removed, so a repository pointing at an
/// arbitrary path cannot wipe user data (#119481). Missing directory: none.
pub fn extension_repos_files_clear_plan(
    directory: &Path,
    directory_is_dir: bool,
    private_dir_is_dir: bool,
    private_dir_name: &str,
    entries: &[DirEntryProbe],
) -> Vec<PathBuf> {
    if !directory_is_dir {
        return Vec::new();
    }
    let mut plan = Vec::new();
    if private_dir_is_dir {
        plan.push(directory.join(private_dir_name));
    }
    for entry in entries {
        if entry.has_manifest {
            plan.push(directory.join(&entry.name));
        }
    }
    plan
}

/// Failure message printed when a planned removal fails.
pub fn repos_files_clear_error(path: &Path, error: &str) -> String {
    format!("Failed to remove \"{}\", error ({error})", path.display())
}

// -----------------------------------------------------------------------------
// Wrap Handlers (monkeypatching repository updates)

/// State captured before repositories update: enabled repository
/// directories, and pointer -> module for following renames/removals.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonkeypatchUpdateState {
    pub dirs: HashSet<String>,
    pub modules: BTreeMap<u64, String>,
}

impl MonkeypatchUpdateState {
    /// `monkeypatch_extensions_repos_update_pre_impl`.
    pub fn pre_impl(&mut self, repos: &[RepoItemPrefs]) {
        self.dirs.clear();
        self.modules.clear();
        for repo_item in repos {
            self.modules
                .insert(repo_item.pointer, repo_item.module.clone());
            if !repo_item.enabled {
                continue;
            }
            if let (Some(directory), _) = repo_paths_or_none(repo_item) {
                self.dirs.insert(directory.to_string());
            }
        }
    }

    /// Directories newly added since `pre_impl` that exist and need their
    /// remote/local data refreshed (`..._post_impl` core). Consumes the
    /// captured state, as the original clears both containers; the module
    /// map is returned for `extension_asset_libraries_repos_update`.
    pub fn post_impl_new_directories<F: Fn(&str) -> bool>(
        &mut self,
        repos: &[RepoItemPrefs],
        exists: F,
    ) -> (Vec<String>, BTreeMap<u64, String>) {
        let mut refresh = Vec::new();
        for repo_item in repos {
            if !repo_item.enabled {
                continue;
            }
            let (Some(directory), _) = repo_paths_or_none(repo_item) else {
                continue;
            };
            if !exists(directory) || self.dirs.contains(directory) {
                continue;
            }
            refresh.push(directory.to_string());
        }
        self.dirs.clear();
        (refresh, std::mem::take(&mut self.modules))
    }
}

fn run_logged(debug: bool, log: &mut Vec<String>, step: impl FnOnce() -> Result<(), String>) {
    if let Err(ex) = step() {
        if let Some(line) = print_debug(debug, format!("ERROR {ex}")) {
            log.push(line);
        }
    }
}

/// Pre wrapper ordering: this module's implementation first, then the
/// original; failures logged, never propagated. Returns debug log lines.
pub fn monkeypatch_update_pre<F, G>(debug: bool, impl_fn: F, fn_orig: G) -> Vec<String>
where
    F: FnOnce() -> Result<(), String>,
    G: FnOnce() -> Result<(), String>,
{
    let mut log = Vec::new();
    if let Some(line) = print_debug(debug, "PRE:".to_string()) {
        log.push(line);
    }
    run_logged(debug, &mut log, impl_fn);
    run_logged(debug, &mut log, fn_orig);
    log
}

/// Post wrapper ordering: original first, then this module's impl.
pub fn monkeypatch_update_post<F, G>(debug: bool, fn_orig: F, impl_fn: G) -> Vec<String>
where
    F: FnOnce() -> Result<(), String>,
    G: FnOnce() -> Result<(), String>,
{
    let mut log = Vec::new();
    if let Some(line) = print_debug(debug, "POST:".to_string()) {
        log.push(line);
    }
    run_logged(debug, &mut log, fn_orig);
    run_logged(debug, &mut log, impl_fn);
    log
}

/// Replace `fn_orig` with `fn_override` in a handler list, returning the
/// displaced original. `None` when the original is not registered.
pub fn monkeypatch_install_in(
    handlers: &mut [String],
    fn_orig: &str,
    fn_override: &str,
) -> Option<String> {
    let slot = handlers.iter_mut().find(|h| h.as_str() == fn_orig)?;
    Some(std::mem::replace(slot, fn_override.to_string()))
}

/// Restore `fn_orig` where `fn_override` sits; whether one was restored.
pub fn monkeypatch_uninstall_in(handlers: &mut [String], fn_override: &str, fn_orig: &str) -> bool {
    match handlers.iter_mut().find(|h| h.as_str() == fn_override) {
        Some(slot) => {
            *slot = fn_orig.to_string();
            true
        }
        None => false,
    }
}

/// `(handler list, original, override)` triples swapped by install/uninstall.
pub const MONKEYPATCH_HANDLERS: &[(&str, &str, &str)] = &[
    (
        "_extension_repos_update_pre",
        "addon_utils._initialize_extension_repos_pre",
        "monkeypatch_extensions_repos_update_pre",
    ),
    (
        "_extension_repos_update_post",
        "addon_utils._initialize_extension_repos_post",
        "monkeypatch_extensions_repos_update_post",
    ),
];

// -----------------------------------------------------------------------------
// Repository Cache Store Singleton

/// Stand-in for `bl_extension_utils.RepoCacheStore`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepoCacheStore {
    pub blender_version: (u32, u32, u32),
    pub python_version: (u32, u32, u32),
    pub cleared: bool,
}

/// The `_repo_cache_store` singleton plus `repo_status_text`.
#[derive(Clone, Debug, Default)]
pub struct ExtensionModuleState {
    pub repo_status_text: StatusInfoUi,
    pub repo_cache_store: Option<RepoCacheStore>,
}

impl ExtensionModuleState {
    /// `repo_cache_store_ensure`: create (refreshing from preferences via
    /// the closure) only when absent.
    pub fn repo_cache_store_ensure<F: FnOnce(&mut RepoCacheStore)>(
        &mut self,
        blender_version: (u32, u32, u32),
        python_version: (u32, u32, u32),
        refresh_from_prefs: F,
    ) -> &RepoCacheStore {
        if self.repo_cache_store.is_none() {
            let mut store = RepoCacheStore {
                blender_version,
                python_version,
                cleared: false,
            };
            refresh_from_prefs(&mut store);
            self.repo_cache_store = Some(store);
        }
        self.repo_cache_store.as_ref().expect("just ensured")
    }

    /// `repo_cache_store_clear`: clear and drop, when present.
    pub fn repo_cache_store_clear(&mut self) {
        if let Some(mut store) = self.repo_cache_store.take() {
            store.cleared = true;
        }
    }
}

// -----------------------------------------------------------------------------
// Theme Integration

/// One theme-preset menu entry: operator text, file path, menu idname.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemePresetEntry {
    pub text: String,
    pub filepath: PathBuf,
    pub menu_idname: String,
}

/// `bpy.path.display_name` approximation: drop extension, separators to
/// spaces, title-case words.
pub fn display_name(filename: &str) -> String {
    let stem = filename.rsplit_once('.').map_or(filename, |(stem, _)| stem);
    stem.split(['_', '-'])
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// `theme_preset_draw` plan: enabled repositories paired by index with
/// their local manifest; each `theme` package yields one entry per file.
pub fn theme_preset_entries<F>(
    menu_idname: &str,
    enabled_repos: &[RepoItemPrefs],
    local_manifests: &[Option<PkgManifest>],
    theme_file_list: F,
) -> Vec<ThemePresetEntry>
where
    F: Fn(&str, &str) -> (String, Vec<String>),
{
    if enabled_repos.is_empty() {
        return Vec::new();
    }
    let mut entries = Vec::new();
    for (i, pkg_manifest_local) in local_manifests.iter().enumerate() {
        let Some(pkg_manifest_local) = pkg_manifest_local else {
            continue;
        };
        let Some(repo_item) = enabled_repos.get(i) else {
            break;
        };
        for (pkg_idname, value) in pkg_manifest_local {
            if value.pkg_type != "theme" {
                continue;
            }
            let (theme_dir, theme_files) = theme_file_list(&repo_item.directory, pkg_idname);
            for filename in theme_files {
                entries.push(ThemePresetEntry {
                    text: display_name(&filename),
                    filepath: Path::new(&theme_dir).join(&filename),
                    menu_idname: menu_idname.to_string(),
                });
            }
        }
    }
    entries
}

/// `cli_extension`: delegate to `bl_extension_cli.cli_extension_handler`.
pub fn cli_extension<F: FnOnce(&[String]) -> i32>(argv: &[String], handler: F) -> i32 {
    handler(argv)
}

// -----------------------------------------------------------------------------
// Registration

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    /// `name=` for WindowManager properties; empty for the dummy group.
    pub label: &'static str,
    pub description: &'static str,
    pub default: &'static str,
    pub options: &'static [&'static str],
}

/// `BlExtDummyGroup` (tag collection item) properties.
pub const BL_EXT_DUMMY_GROUP_PROPERTIES: &[PropertyDef] = &[
    PropertyDef {
        name: "name",
        kind: "StringProperty",
        label: "",
        description: "",
        default: "",
        options: &[],
    },
    PropertyDef {
        name: "show_tag",
        kind: "BoolProperty",
        label: "",
        description: "",
        default: "False",
        options: &[],
    },
];

/// Classes registered by this module (`classes`).
pub const CLASSES: &[&str] = &["BlExtDummyGroup"];

/// CLI commands registered on `register` (`cli_commands`).
pub const CLI_COMMANDS: &[(&str, &str)] = &[
    ("extension", "cli_extension"),
    ("asset_listing", "remote_library.asset_listing_main"),
];

/// `extension_type` enum items; `None` is the separator.
pub const EXTENSION_TYPE_ITEMS: &[Option<(&str, &str, &str)>] = &[
    Some(("ALL", "All", "Show all extension types")),
    None,
    Some(("ADDON", "Add-ons", "Only show add-ons")),
    Some(("ASSET_LIBRARY", "Asset Libraries", "Only show asset libraries")),
    Some(("THEME", "Themes", "Only show themes")),
];

/// WindowManager properties assigned in `register`, in order.
/// `extension_repo_filter` items are dynamic: [`extension_repo_filter_items`].
pub const WINDOW_MANAGER_PROPERTIES: &[PropertyDef] = &[
    PropertyDef {
        name: "addon_tags",
        kind: "CollectionProperty(type=BlExtDummyGroup)",
        label: "Addon Tags",
        description: "",
        default: "",
        options: &[],
    },
    PropertyDef {
        name: "extension_tags",
        kind: "CollectionProperty(type=BlExtDummyGroup)",
        label: "Extension Tags",
        description: "",
        default: "",
        options: &[],
    },
    PropertyDef {
        name: "extension_search",
        kind: "StringProperty",
        label: "Filter",
        description: "Filter by extension name, author & category",
        default: "",
        options: &["TEXTEDIT_UPDATE"],
    },
    PropertyDef {
        name: "extension_type",
        kind: "EnumProperty",
        label: "Filter by Type",
        description: "Show extensions by type",
        default: "ALL",
        options: &[],
    },
    PropertyDef {
        name: "extension_use_filter",
        kind: "BoolProperty",
        label: "Filter Extensions",
        description: "Filter Extensions by Tags & Repository",
        default: "False",
        options: &[],
    },
    PropertyDef {
        name: "extension_show_panel_installed",
        kind: "BoolProperty",
        label: "Show Installed Extensions",
        description: "Show the installed extensions panel",
        default: "True",
        options: &[],
    },
    PropertyDef {
        name: "extension_show_panel_available",
        kind: "BoolProperty",
        label: "Show Available Extensions",
        description: "Show the available extensions panel",
        default: "True",
        options: &[],
    },
    PropertyDef {
        name: "extension_repo_filter",
        kind: "EnumProperty",
        label: "Filter by Repository",
        description: "Filter extensions by repository",
        default: "",
        options: &[],
    },
];

/// Dynamic `extension_repo_filter` items. `_ALL_` cannot collide with a
/// repository module id, which may not start with an underscore.
pub fn extension_repo_filter_items(
    repos: &[RepoItemPrefs],
) -> Vec<Option<(String, String, String)>> {
    let mut items = vec![
        Some((
            "_ALL_".to_string(),
            "All Repositories".to_string(),
            "Show extensions from all repositories".to_string(),
        )),
        None,
    ];
    items.extend(repos.iter().filter(|r| r.enabled).map(|repo| {
        Some((
            repo.module.clone(),
            repo.name.clone(),
            "Only show extensions from this repository".to_string(),
        ))
    }));
    items
}

/// Ordered side effects of `register`; tail depends on background mode and
/// the show-updates preference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegisterStep {
    /// `bl_extension_utils.rpt_ = rpt_` translation override.
    SetReportTranslation,
    /// `_bl_owner_id_set("")`, else the UI is filtered out (#122754).
    SetBlOwnerIdEmpty,
    RepoCacheStoreClear,
    RegisterClasses,
    RegisterOps,
    RegisterUi,
    AssignWindowManagerProperties,
    AppendThemePresetDraw,
    AppendReposSyncHandler,
    AppendReposFilesClearHandler,
    RegisterCliCommands,
    MonkeypatchInstall,
    /// Preferences may have changed while Blender wasn't running.
    AssetLibrariesSyncIfDirty,
    RestoreRemoteAssetLibraryBackups,
    /// Non-background + `view.show_extensions_updates`.
    NotifyUpdatesNonBlocking,
    /// Non-background only.
    RemoteAssetLibrarySyncAllPeriodic,
}

pub fn register_plan(background: bool, show_extensions_updates: bool) -> Vec<RegisterStep> {
    let mut steps = vec![
        RegisterStep::SetReportTranslation,
        RegisterStep::SetBlOwnerIdEmpty,
        RegisterStep::RepoCacheStoreClear,
        RegisterStep::RegisterClasses,
        RegisterStep::RegisterOps,
        RegisterStep::RegisterUi,
        RegisterStep::AssignWindowManagerProperties,
        RegisterStep::AppendThemePresetDraw,
        RegisterStep::AppendReposSyncHandler,
        RegisterStep::AppendReposFilesClearHandler,
        RegisterStep::RegisterCliCommands,
        RegisterStep::MonkeypatchInstall,
        RegisterStep::AssetLibrariesSyncIfDirty,
        RegisterStep::RestoreRemoteAssetLibraryBackups,
    ];
    if !background {
        if show_extensions_updates {
            steps.push(RegisterStep::NotifyUpdatesNonBlocking);
        }
        steps.push(RegisterStep::RemoteAssetLibrarySyncAllPeriodic);
    }
    steps
}

/// WindowManager properties deleted in `unregister`, in order. Note
/// `addon_tags` is assigned in `register` but not deleted, as upstream.
pub const WINDOW_MANAGER_PROPERTIES_DELETED: &[&str] = &[
    "extension_tags",
    "extension_search",
    "extension_type",
    "extension_use_filter",
    "extension_show_panel_installed",
    "extension_show_panel_available",
    "extension_repo_filter",
];

/// Ordered side effects of `unregister`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnregisterStep {
    UnregisterOps,
    UnregisterUi,
    DeleteWindowManagerProperties,
    UnregisterClasses,
    RepoCacheStoreClear,
    RemoveThemePresetDraw,
    RemoveReposSyncHandlerIfPresent,
    RemoveReposFilesClearHandlerIfPresent,
    UnregisterCliCommands,
    MonkeypatchUninstall,
}

pub const UNREGISTER_PLAN: &[UnregisterStep] = &[
    UnregisterStep::UnregisterOps,
    UnregisterStep::UnregisterUi,
    UnregisterStep::DeleteWindowManagerProperties,
    UnregisterStep::UnregisterClasses,
    UnregisterStep::RepoCacheStoreClear,
    UnregisterStep::RemoveThemePresetDraw,
    UnregisterStep::RemoveReposSyncHandlerIfPresent,
    UnregisterStep::RemoveReposFilesClearHandlerIfPresent,
    UnregisterStep::UnregisterCliCommands,
    UnregisterStep::MonkeypatchUninstall,
];

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(module: &str) -> RepoItemPrefs {
        RepoItemPrefs {
            name: module.to_string(),
            directory: format!("/repos/{module}"),
            remote_url: "https://example.com/index.json".to_string(),
            module: module.to_string(),
            enabled: true,
            use_remote_url: true,
            use_sync_on_startup: true,
            ..Default::default()
        }
    }

    #[test]
    fn status_from_message_strips_info_and_blanks() {
        let mut status = StatusInfoUi::new();
        status.running = true;
        status.from_message("Sync", "Info: done\n\n  \nwarning: x  \n");
        assert_eq!(status.title, "Sync");
        assert!(!status.running);
        assert_eq!(
            status.log,
            vec![
                ("STATUS".to_string(), "done".to_string()),
                ("STATUS".to_string(), "warning: x".to_string()),
            ]
        );
        status.from_message("Other", "\n \n");
        assert_eq!(status.title, "Sync");
    }

    #[test]
    fn repo_paths_and_active() {
        let mut item = repo("a");
        assert_eq!(
            repo_paths_or_none(&item),
            (Some("/repos/a"), Some("https://example.com/index.json"))
        );
        item.use_remote_url = false;
        assert_eq!(repo_paths_or_none(&item), (Some("/repos/a"), Some("")));
        item.use_remote_url = true;
        item.remote_url.clear();
        assert_eq!(repo_paths_or_none(&item), (None, None));
        let repos = vec![repo("a")];
        assert!(repo_active_or_none(&repos, -1).is_none());
        assert!(repo_active_or_none(&repos, 1).is_none());
        assert_eq!(repo_active_or_none(&repos, 0).unwrap().module, "a");
    }

    #[test]
    fn outdated_and_blocked_counts() {
        let entry = |version: &str, blocked: bool| PkgEntry {
            version: version.to_string(),
            blocked,
            ..Default::default()
        };
        let local: PkgManifest = [
            ("a".into(), entry("1.0", false)),
            ("b".into(), entry("1.0", false)),
            ("c".into(), entry("1.0", false)),
        ]
        .into_iter()
        .collect();
        let remote: PkgManifest = [
            ("a".into(), entry("1.1", true)),
            ("b".into(), entry("1.0", false)),
        ]
        .into_iter()
        .collect();
        assert_eq!(
            repo_stats_calc_outdated_for_repo_directory(Some(&local), Some(&remote)),
            1
        );
        assert_eq!(repo_stats_calc_outdated_for_repo_directory(None, Some(&remote)), 0);
        assert_eq!(
            repo_stats_calc_blocked([(Some(&remote), Some(&local)), (None, Some(&local))]),
            1
        );
    }

    #[test]
    fn notify_sync_is_all_or_none() {
        let fresh = repo("fresh");
        let mut stale = repo("stale");
        stale.use_sync_on_startup = false;
        let empty = repo("empty");
        let repos = vec![fresh, stale, empty];
        let notify = repos_to_notify(
            &repos,
            |dir| {
                if dir.ends_with("empty") {
                    (true, vec![])
                } else {
                    (
                        true,
                        vec![DirEntryProbe {
                            name: "pkg".into(),
                            is_dir: true,
                            has_manifest: true,
                        }],
                    )
                }
            },
            |dir| dir.ends_with("fresh"),
        );
        assert_eq!(notify.len(), 2);
        assert!(notify[0].1);
        assert!(!notify[1].1);
        assert_eq!(notify[0].0.source, "");
    }

    #[test]
    fn remote_sync_guards_in_order() {
        assert_eq!(
            remote_asset_library_sync_decision(true, "", false, 0, false, false),
            RemoteSyncDecision::SkipBackground
        );
        assert!(matches!(
            remote_asset_library_sync_decision(false, "ftp://x", true, 0, false, true),
            RemoteSyncDecision::SkipUnsupportedSchema(_)
        ));
        assert_eq!(
            remote_asset_library_sync_decision(false, "https://x", true, 10, true, true),
            RemoteSyncDecision::SkipRecent
        );
        assert_eq!(
            remote_asset_library_sync_decision(false, "https://x", true, 0, false, true),
            RemoteSyncDecision::Start
        );
    }

    #[test]
    fn manifest_wheel_check_warnings_not_errors() {
        let manifest = ManifestFields {
            wheels: vec!["pkg-1.0-cp311-none-any.whl".into()],
            ..Default::default()
        };
        let check = manifest_compatible_with_wheel_data_or_error(
            "/tmp/blender_manifest.toml",
            "repo",
            "pkg",
            "/repos/repo",
            Ok(manifest),
            |_| None,
            |_| Err("bad wheel".to_string()),
            |_, _, _, versions| {
                assert!(versions.is_empty());
                None
            },
            |_, _, _, _| Ok(vec!["/abs/pkg.whl".to_string()]),
        );
        assert_eq!(check.error, None);
        assert_eq!(check.warnings.len(), 1);
        assert_eq!(check.wheels_abs, Some(vec!["/abs/pkg.whl".to_string()]));
    }

    #[test]
    fn monkeypatch_state_and_handler_swap() {
        let mut state = MonkeypatchUpdateState::default();
        let mut before = repo("a");
        before.pointer = 7;
        state.pre_impl(&[before]);
        let mut after = repo("a");
        after.pointer = 7;
        let (refresh, modules) = state.post_impl_new_directories(&[after, repo("b")], |_| true);
        assert_eq!(refresh, vec!["/repos/b".to_string()]);
        assert_eq!(modules.get(&7).map(String::as_str), Some("a"));

        let mut handlers = vec!["orig".to_string(), "other".to_string()];
        assert_eq!(
            monkeypatch_install_in(&mut handlers, "orig", "wrap"),
            Some("orig".to_string())
        );
        assert!(monkeypatch_uninstall_in(&mut handlers, "wrap", "orig"));
        assert_eq!(handlers[0], "orig");
    }

    #[test]
    fn register_plan_background_skips_ui_steps() {
        let plan = register_plan(true, true);
        assert!(!plan.contains(&RegisterStep::NotifyUpdatesNonBlocking));
        assert!(!plan.contains(&RegisterStep::RemoteAssetLibrarySyncAllPeriodic));
        assert_eq!(register_plan(false, true).len(), plan.len() + 2);
        assert!(!WINDOW_MANAGER_PROPERTIES_DELETED.contains(&"addon_tags"));
    }

    #[test]
    fn auth_token_only_from_repository() {
        let base = AssetLibraryRepoMatch {
            repo_directory: "/repos/a".into(),
            repo_access_token: "tok".into(),
            auth_requested: true,
            auth_method: "FROM_REPOSITORY".into(),
        };
        assert_eq!(asset_auth_token_from_url(Some(base.clone())), Some("tok".into()));
        let mut no_auth = base;
        no_auth.auth_requested = false;
        assert_eq!(asset_auth_token_from_url(Some(no_auth)), None);
        assert_eq!(asset_auth_token_from_url(None), None);
    }
}
