//! Rust port of `scripts/addons_core/bl_pkg/bl_extension_cli.py`.
//! Command-line access for extension operations
//! (`blender --command extension --help`): package/repo sub-commands,
//! package-id expansion, list formatting, and the complete argparse
//! argument table. Logic is ported over stand-ins; executing `bpy`
//! operators / preferences mutation and the `cli.blender_ext` main
//! driver is the named omission.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub const ORIGINAL_PATH: &str = "scripts/addons_core/bl_pkg/bl_extension_cli.py";
pub const ORIGINAL_LINES: u32 = 1001;
pub const STATUS: &str = "written-partial: bpy execution (extensions operators, preferences read/write, repo collection mutation) and cli.blender_ext main/validation delegation omitted";

pub const ALL: &[&str] = &["cli_extension_handler"];

/// Colour is shown unless `NO_COLOR` is set (to anything, even empty in
/// the original's truthiness check a non-empty value) or stdout is not a
/// TTY. `no_color_env` is the variable's value when present.
pub fn show_color(no_color_env: Option<&str>, stdout_isatty: bool) -> bool {
    match no_color_env {
        Some(value) if !value.is_empty() => false,
        _ => stdout_isatty,
    }
}

/// ANSI colour codes, extracted in full (including the non-colours).
pub const COLOR_CODES: &[(&str, &str)] = &[
    ("bold", "\u{1b}[0;1m"),
    ("faint", "\u{1b}[0;2m"),
    ("black", "\u{1b}[0;30m"),
    ("bright_gray", "\u{1b}[0;37m"),
    ("blue", "\u{1b}[0;34m"),
    ("white", "\u{1b}[1;37m"),
    ("green", "\u{1b}[0;32m"),
    ("bright_blue", "\u{1b}[1;34m"),
    ("cyan", "\u{1b}[0;36m"),
    ("bright_green", "\u{1b}[1;32m"),
    ("red", "\u{1b}[0;31m"),
    ("bright_cyan", "\u{1b}[1;36m"),
    ("purple", "\u{1b}[0;35m"),
    ("bright_red", "\u{1b}[1;31m"),
    ("yellow", "\u{1b}[0;33m"),
    ("bright_purple", "\u{1b}[1;35m"),
    ("dark_gray", "\u{1b}[1;30m"),
    ("bright_yellow", "\u{1b}[1;33m"),
    ("normal", "\u{1b}[0m"),
];

pub fn color_code(color: &str) -> Option<&'static str> {
    COLOR_CODES
        .iter()
        .find(|(name, _)| *name == color)
        .map(|(_, code)| *code)
}

/// Wrap `text` in `color` + reset when colour is shown; identity
/// otherwise. Unknown colours are a programming error upstream
/// (`KeyError`); here they fall back to uncoloured text.
pub fn colorize(show_color: bool, text: &str, color: &str) -> String {
    if !show_color {
        return text.to_string();
    }
    match (color_code(color), color_code("normal")) {
        (Some(code), Some(normal)) => format!("{code}{text}{normal}"),
        _ => text.to_string(),
    }
}

// -----------------------------------------------------------------------------
// Wrap Operators

/// Outcome of `bpy.ops.wm.save_userpref()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveUserprefResult {
    /// Operator result set, e.g. `{"FINISHED"}`.
    Finished(bool),
    /// `RuntimeError` text.
    RuntimeError(String),
}

/// `blender_preferences_write`: `(ok, message_to_print)`.
pub fn blender_preferences_write(result: SaveUserprefResult) -> (bool, Option<String>) {
    match result {
        SaveUserprefResult::Finished(finished) => (finished, None),
        SaveUserprefResult::RuntimeError(ex) => {
            (false, Some(format!("Failed to write preferences: {ex:?}")))
        }
    }
}

/// Whether preferences should be written after an operation: never with
/// `--no-prefs`; some operations only when preferences are dirty, others
/// unconditionally.
pub fn should_write_prefs(no_prefs: bool, prefs_dirty: bool, only_when_dirty: bool) -> bool {
    !no_prefs && (!only_when_dirty || prefs_dirty)
}

// -----------------------------------------------------------------------------
// Argument Implementation (Utilities)

/// Result of the `repo_sync_all` operator behind `subcmd_utils.sync`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SyncResult {
    Ok,
    /// Exception text; a traceback is printed upstream.
    Error(String),
}

/// `subcmd_utils.sync`: `(ok, stdout_text, stderr_text)`. The "Done..."
/// line is printed only on success and when `show_done`.
pub fn subcmd_sync(result: SyncResult, show_done: bool) -> (bool, String, String) {
    match result {
        SyncResult::Ok => (
            true,
            if show_done {
                "Done...\n\n".to_string()
            } else {
                String::new()
            },
            String::new(),
        ),
        SyncResult::Error(ex) => (false, String::new(), format!("Error synchronizing\n{ex}\n")),
    }
}

/// One repository as package-id expansion sees it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepoPackages {
    pub module: String,
    pub remote_url: String,
    /// Package ids in the local or remote manifest; `None` = no data.
    pub packages: Option<BTreeSet<String>>,
}

/// Expand terse `repo_id.pkg_id` / bare `pkg_id` names to
/// `(repo_index, pkg_id)` pairs, or return all resolution errors joined
/// by newlines. Bare ids resolve to the first repository containing
/// them. A local repository with no data is itself an error (sync may
/// be needed); a remote one silently contributes no packages.
pub fn expand_package_ids(
    packages: &[String],
    repos: &[RepoPackages],
    use_local: bool,
) -> Result<Vec<(usize, String)>, String> {
    // module -> (index, package set), insertion-ordered by repo index.
    let mut repo_map: Vec<(&str, usize, BTreeSet<&str>)> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    for (repo_index, repo) in repos.iter().enumerate() {
        let repo_packages: BTreeSet<&str> = match &repo.packages {
            None => {
                if use_local && repo.remote_url.is_empty() {
                    errors.push(format!(
                        "Repository \"{}\" has no data, sync may be needed!",
                        repo.module
                    ));
                }
                BTreeSet::new()
            }
            Some(packages) => packages.iter().map(String::as_str).collect(),
        };
        repo_map.push((repo.module.as_str(), repo_index, repo_packages));
    }

    let mut repos_and_packages: Vec<(usize, String)> = Vec::new();
    for pkg_id_full in packages {
        let (repo_id, pkg_id) = match pkg_id_full.rsplit_once('.') {
            Some((repo_id, pkg_id)) => (repo_id, pkg_id),
            None => ("", pkg_id_full.as_str()),
        };
        if pkg_id.is_empty() {
            errors.push(format!(
                "Malformed package name \"{pkg_id_full}\", expected \"repo_id.pkg_id\"!"
            ));
            continue;
        }
        let repo_index = if !repo_id.is_empty() {
            match repo_map.iter().find(|(module, _, _)| *module == repo_id) {
                Some((_, index, _)) => *index,
                None => {
                    let mut known: Vec<String> =
                        repo_map.iter().map(|(m, _, _)| format!("\"{m}\"")).collect();
                    known.sort();
                    errors.push(format!(
                        "Repository \"{repo_id}\" not found in [{}]!",
                        known.join(", ")
                    ));
                    continue;
                }
            }
        } else {
            match repo_map
                .iter()
                .find(|(_, _, pkgs)| pkgs.contains(pkg_id))
                .map(|(_, index, _)| *index)
            {
                Some(index) => index,
                None => {
                    errors.push(if use_local {
                        format!("Package \"{pkg_id}\" not installed in local repositories!")
                    } else {
                        format!("Package \"{pkg_id}\" not found in remote repositories!")
                    });
                    continue;
                }
            }
        };
        repos_and_packages.push((repo_index, pkg_id.to_string()));
    }

    if errors.is_empty() {
        Ok(repos_and_packages)
    } else {
        Err(errors.join("\n"))
    }
}

pub fn expand_package_ids_from_remote(
    packages: &[String],
    repos: &[RepoPackages],
) -> Result<Vec<(usize, String)>, String> {
    expand_package_ids(packages, repos, false)
}

pub fn expand_package_ids_from_local(
    packages: &[String],
    repos: &[RepoPackages],
) -> Result<Vec<(usize, String)>, String> {
    expand_package_ids(packages, repos, true)
}

// -----------------------------------------------------------------------------
// Argument Implementation (Queries)

/// Package manifest entry as `list` displays it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PkgListItem {
    pub version: String,
    pub name: String,
    pub tagline: String,
    /// Block reason, when the remote entry is blocked.
    pub block_reason: Option<String>,
}

/// Format one `list` row (plus blocked/warning lines). At least one of
/// local/remote must be present. Status: outdated (red), installed
/// (green), orphan (yellow, local-only in a remote repository), or none
/// for not-installed remote packages.
pub fn list_item_lines(
    show_color: bool,
    pkg_id: &str,
    item_local: Option<&PkgListItem>,
    item_remote: Option<&PkgListItem>,
    has_remote: bool,
    item_warnings: &[String],
) -> Vec<String> {
    debug_assert!(item_remote.is_some() || item_local.is_some());
    let (status_info, item) = match item_remote {
        Some(remote) => {
            let status = match item_local {
                Some(local) if local.version != remote.version => format!(
                    " [{}]",
                    colorize(
                        show_color,
                        &format!("outdated: {} -> {}", local.version, remote.version),
                        "red"
                    )
                ),
                Some(_) => format!(" [{}]", colorize(show_color, "installed", "green")),
                None => String::new(),
            };
            (status, remote)
        }
        None => {
            let local = item_local.expect("both local and remote are None");
            let status = format!(
                " [{}]",
                if has_remote {
                    colorize(show_color, "orphan", "yellow")
                } else {
                    colorize(show_color, "installed", "green")
                }
            );
            (status, local)
        }
    };
    let tagline = if item.tagline.is_empty() {
        "<no tagline>"
    } else {
        &item.tagline
    };
    let mut lines = vec![format!(
        "  {}{}: \"{}\", {}",
        colorize(show_color, pkg_id, "bold"),
        status_info,
        item.name,
        colorize(show_color, tagline, "faint")
    )];
    if let Some(reason) = item_remote.and_then(|r| r.block_reason.as_ref()) {
        lines.push(format!("    Blocked: {}", colorize(show_color, reason, "red")));
    }
    for warning in item_warnings {
        lines.push(format!("    {}", colorize(show_color, warning, "red")));
    }
    lines
}

/// One repository's local/remote manifests for `list`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepoListData {
    pub name: String,
    pub module: String,
    pub remote_url: String,
    pub local: Option<BTreeMap<String, PkgListItem>>,
    pub remote: Option<BTreeMap<String, PkgListItem>>,
}

/// Rendered `list` output.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListOutput {
    pub stdout_lines: Vec<String>,
    pub stderr_text: String,
    pub blocked_and_installed_count: usize,
}

/// `subcmd_query.list` rendering (sync handled by caller): repositories
/// in order, package ids sorted across the local/remote union, warnings
/// keyed `bl_ext.<module>.<pkg_id>`, and a trailing stderr warning when
/// blocked packages are installed.
pub fn subcmd_query_list(
    show_color: bool,
    repos: &[RepoListData],
    extensions_warnings: &BTreeMap<String, Vec<String>>,
) -> ListOutput {
    let mut output = ListOutput::default();
    for repo in repos {
        output
            .stdout_lines
            .push(format!("Repository: \"{}\" (id={})", repo.name, repo.module));
        let has_remote = !repo.remote_url.is_empty() && repo.remote.is_some();
        let mut pkg_id_set: BTreeSet<&str> = BTreeSet::new();
        if let Some(local) = &repo.local {
            pkg_id_set.extend(local.keys().map(String::as_str));
        }
        if let Some(remote) = &repo.remote {
            pkg_id_set.extend(remote.keys().map(String::as_str));
        }
        for pkg_id in pkg_id_set {
            let item_local = repo.local.as_ref().and_then(|m| m.get(pkg_id));
            let item_remote = repo.remote.as_ref().and_then(|m| m.get(pkg_id));
            let warnings = extensions_warnings
                .get(&format!("bl_ext.{}.{}", repo.module, pkg_id))
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            output.stdout_lines.extend(list_item_lines(
                show_color,
                pkg_id,
                item_local,
                item_remote,
                has_remote,
                warnings,
            ));
            if item_local.is_some()
                && item_remote.is_some_and(|r| r.block_reason.is_some())
            {
                output.blocked_and_installed_count += 1;
            }
        }
    }
    if output.blocked_and_installed_count > 0 {
        output.stderr_text = format!(
            "\n  Warning: {}\n           {}\n\n",
            colorize(
                show_color,
                &format!(
                    "{} installed extension(s) are blocked!\n",
                    output.blocked_and_installed_count
                ),
                "red"
            ),
            colorize(show_color, "Uninstall them to remove this message!\n", "red")
        );
    }
    output
}

// -----------------------------------------------------------------------------
// Argument Implementation (Packages)

/// Ordered operator steps a package sub-command performs. `RuntimeError`
/// from the marked install/uninstall/upgrade operators means failure
/// (already reported by the operator); marking happens before it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PkgStep {
    Sync,
    MarkSet { repo_index: usize, pkg_id: String },
    PackageUpgradeAll,
    PackageInstallMarked { enable_on_install: bool },
    PackageUninstallMarked,
    PackageInstallFiles {
        filepath: PathBuf,
        repo: String,
        enable_on_install: bool,
    },
    WritePreferences,
}

/// Plan for `update`: optional sync, then upgrade-all. No prefs write.
pub fn subcmd_pkg_update_plan(sync: bool) -> Vec<PkgStep> {
    let mut steps = Vec::new();
    if sync {
        steps.push(PkgStep::Sync);
    }
    steps.push(PkgStep::PackageUpgradeAll);
    steps
}

/// Plan for `install` after successful remote expansion. Preferences are
/// written only when dirty (enabling add-ons / registering asset
/// libraries is what dirties them).
pub fn subcmd_pkg_install_plan(
    sync: bool,
    repos_and_packages: &[(usize, String)],
    enable_on_install: bool,
    no_prefs: bool,
    prefs_dirty: bool,
) -> Vec<PkgStep> {
    let mut steps = Vec::new();
    if sync {
        steps.push(PkgStep::Sync);
    }
    steps.extend(repos_and_packages.iter().map(|(repo_index, pkg_id)| {
        PkgStep::MarkSet {
            repo_index: *repo_index,
            pkg_id: pkg_id.clone(),
        }
    }));
    steps.push(PkgStep::PackageInstallMarked { enable_on_install });
    if should_write_prefs(no_prefs, prefs_dirty, true) {
        steps.push(PkgStep::WritePreferences);
    }
    steps
}

/// Plan for `remove` after successful local expansion. Preferences are
/// written unconditionally unless `--no-prefs` (unlike install).
pub fn subcmd_pkg_remove_plan(
    repos_and_packages: &[(usize, String)],
    no_prefs: bool,
) -> Vec<PkgStep> {
    let mut steps: Vec<PkgStep> = repos_and_packages
        .iter()
        .map(|(repo_index, pkg_id)| PkgStep::MarkSet {
            repo_index: *repo_index,
            pkg_id: pkg_id.clone(),
        })
        .collect();
    steps.push(PkgStep::PackageUninstallMarked);
    if should_write_prefs(no_prefs, false, false) {
        steps.push(PkgStep::WritePreferences);
    }
    steps
}

/// Plan for `install-file`: the operator requires an absolute path.
/// A non-`RuntimeError` exception is printed but the command still
/// succeeds and may write preferences, matching the original.
pub fn subcmd_pkg_install_file_plan(
    filepath: &Path,
    cwd: &Path,
    repo_id: &str,
    enable_on_install: bool,
    no_prefs: bool,
    prefs_dirty: bool,
) -> Vec<PkgStep> {
    let absolute = if filepath.is_absolute() {
        filepath.to_path_buf()
    } else {
        cwd.join(filepath)
    };
    let mut steps = vec![PkgStep::PackageInstallFiles {
        filepath: absolute,
        repo: repo_id.to_string(),
        enable_on_install,
    }];
    if should_write_prefs(no_prefs, prefs_dirty, true) {
        steps.push(PkgStep::WritePreferences);
    }
    steps
}

/// Expansion failure reporting shared by install/remove: error text plus
/// newline on stderr, command fails.
pub fn expansion_error_stderr(error: &str) -> String {
    format!("{error}\n")
}

// -----------------------------------------------------------------------------
// Argument Implementation (Repositories)

/// Repository as `repo-list` / `repo-info` / `repo-remove` see it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepoInfo {
    pub module: String,
    pub name: String,
    pub directory: String,
    pub remote_url: String,
    pub source: String,
    pub access_token: String,
}

/// `repo-list` lines. The access token is masked with `*` per character
/// (showing which repositories use one), or `None`.
pub fn subcmd_repo_list_lines(repos: &[RepoInfo]) -> Vec<String> {
    let mut lines = Vec::new();
    for repo in repos {
        lines.push(format!("{}:", repo.module));
        lines.push(format!("    name: \"{}\"", repo.name));
        lines.push(format!("    directory: \"{}\"", repo.directory));
        if !repo.remote_url.is_empty() {
            lines.push(format!("    url: \"{}\"", repo.remote_url));
            let token = if repo.access_token.is_empty() {
                "None".to_string()
            } else {
                format!("\"{}\"", "*".repeat(repo.access_token.len()))
            };
            lines.push(format!("    access_token: {token}"));
        } else {
            lines.push(format!("    source: \"{}\"", repo.source));
        }
    }
    lines
}

/// `"Repository: \"<id>\" not found in [\"a\", \"b\"]\n"` for unknown ids.
pub fn repo_not_found_stderr(repo_id: &str, known_modules: &[String]) -> String {
    let mut sorted: Vec<String> = known_modules.iter().map(|m| format!("\"{m}\"")).collect();
    sorted.sort();
    format!(
        "Repository: \"{repo_id}\" not found in [{}]\n",
        sorted.join(", ")
    )
}

/// `repo-info` validation after optional sync. `listing` is the cached
/// listing result: `Err` carries why it is unavailable (never network).
/// On success returns the info lines to print.
pub fn subcmd_repo_info(
    repo_id: &str,
    repos: &[RepoInfo],
    listing: Result<Vec<String>, String>,
) -> Result<Vec<String>, String> {
    let known: Vec<String> = repos.iter().map(|r| r.module.clone()).collect();
    let Some(repo) = repos.iter().find(|r| r.module == repo_id) else {
        return Err(repo_not_found_stderr(repo_id, &known));
    };
    if repo.remote_url.is_empty() {
        return Err(format!(
            "Repository: \"{repo_id}\" is local, it has no listing\n"
        ));
    }
    match listing {
        Ok(lines) => Ok(lines),
        Err(reason) => Err(format!(
            "Repository: \"{repo_id}\" listing unavailable, run \"sync\" first ({reason})\n"
        )),
    }
}

/// Arguments of `repo-add`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepoAddArgs {
    pub name: String,
    pub repo_id: String,
    pub directory: String,
    pub url: String,
    pub access_token: String,
    pub source: String,
    pub cache: bool,
    pub clear_all: bool,
    pub no_prefs: bool,
}

/// Steps of a validated `repo-add`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RepoAddStep {
    ClearAllRepositories,
    CreateRepository {
        name: String,
        module: String,
        custom_directory: String,
        remote_url: String,
        source: String,
        use_cache: bool,
        use_access_token: bool,
        access_token: String,
    },
    WritePreferences,
}

/// `repo-add` validation and plan: `--url` with `--source=SYSTEM`, and
/// `--access-token` without `--url`, are rejected (the Python API allows
/// them, but they would not do what the user expects).
pub fn subcmd_repo_add_plan(args: &RepoAddArgs) -> Result<Vec<RepoAddStep>, String> {
    if !args.url.is_empty() {
        if args.source == "SYSTEM" {
            return Err("Cannot use \"--url\" and \"--source=SYSTEM\" together.\n".to_string());
        }
    } else if !args.access_token.is_empty() {
        return Err("Cannot use \"--access-token\" without a \"--url\".\n".to_string());
    }
    let mut steps = Vec::new();
    if args.clear_all {
        steps.push(RepoAddStep::ClearAllRepositories);
    }
    steps.push(RepoAddStep::CreateRepository {
        name: args.name.clone(),
        module: args.repo_id.clone(),
        custom_directory: args.directory.clone(),
        remote_url: args.url.clone(),
        source: args.source.clone(),
        use_cache: args.cache,
        use_access_token: !args.access_token.is_empty(),
        access_token: args.access_token.clone(),
    });
    if !args.no_prefs {
        steps.push(RepoAddStep::WritePreferences);
    }
    Ok(steps)
}

/// `repo-remove`: `(stdout_line, write_prefs)` or the not-found error.
pub fn subcmd_repo_remove(
    repo_id: &str,
    repos: &[RepoInfo],
    no_prefs: bool,
) -> Result<(String, bool), String> {
    if !repos.iter().any(|r| r.module == repo_id) {
        let known: Vec<String> = repos.iter().map(|r| r.module.clone()).collect();
        return Err(repo_not_found_stderr(repo_id, &known));
    }
    Ok((format!("Removed repo \"{repo_id}\""), !no_prefs))
}

// -----------------------------------------------------------------------------
// Command Line Argument Definitions

/// `arg_handle_int_as_bool`: only `0` / `1` are accepted.
pub fn arg_handle_int_as_bool(value: &str) -> Result<bool, String> {
    match value.parse::<i64>() {
        Ok(0) => Ok(false),
        Ok(1) => Ok(true),
        _ => Err("Expected a 0 or 1".to_string()),
    }
}

/// One argparse argument, extracted as data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArgSpec {
    pub flags: &'static [&'static str],
    pub dest: &'static str,
    pub metavar: &'static str,
    /// `"store_true"`, `"str"` or `"int_as_bool"`.
    pub action: &'static str,
    pub default: &'static str,
    pub required: bool,
    pub choices: &'static [&'static str],
    pub help: &'static str,
}

const fn flag_arg(
    flags: &'static [&'static str],
    dest: &'static str,
    help: &'static str,
) -> ArgSpec {
    ArgSpec {
        flags,
        dest,
        metavar: "",
        action: "store_true",
        default: "False",
        required: false,
        choices: &[],
        help,
    }
}

pub const ARG_SYNC: ArgSpec = flag_arg(
    &["-s", "--sync"],
    "sync",
    "Sync the remote directory before performing the action.",
);
pub const ARG_ENABLE: ArgSpec = flag_arg(
    &["-e", "--enable"],
    "enable",
    "Enable the extension after installation.",
);
pub const ARG_NO_PREFS: ArgSpec = flag_arg(
    &["--no-prefs"],
    "no_prefs",
    "Treat the user-preferences as read-only,\npreventing updates for operations that would otherwise modify them.\nThis means removing extensions or repositories for example, won't update the user-preferences.",
);
pub const ARG_PACKAGES: ArgSpec = ArgSpec {
    flags: &[],
    dest: "packages",
    metavar: "PACKAGES",
    action: "str",
    default: "",
    required: true,
    choices: &[],
    help: "The packages to operate on (separated by ``,`` without spaces).",
};
pub const ARG_FILE: ArgSpec = ArgSpec {
    flags: &[],
    dest: "file",
    metavar: "FILE",
    action: "str",
    default: "",
    required: true,
    choices: &[],
    help: "The packages file.",
};
pub const ARG_REPO: ArgSpec = ArgSpec {
    flags: &["-r", "--repo"],
    dest: "repo",
    metavar: "",
    action: "str",
    default: "",
    required: true,
    choices: &[],
    help: "The repository identifier.",
};
pub const ARG_REPO_ID: ArgSpec = ArgSpec {
    flags: &[],
    dest: "repo_id",
    metavar: "ID",
    action: "str",
    default: "",
    required: true,
    choices: &[],
    help: "The repository identifier.",
};

/// `repo-add` optional arguments, in definition order.
pub const REPO_ADD_ARGS: &[ArgSpec] = &[
    ArgSpec {
        flags: &["--name"],
        dest: "name",
        metavar: "NAME",
        action: "str",
        default: "",
        required: false,
        choices: &[],
        help: "The name to display in the interface (optional).",
    },
    ArgSpec {
        flags: &["--directory"],
        dest: "directory",
        metavar: "",
        action: "str",
        default: "",
        required: false,
        choices: &[],
        help: "The directory where the repository stores local files (optional).\nWhen omitted a directory in the user's directory is automatically selected.",
    },
    ArgSpec {
        flags: &["--url"],
        dest: "url",
        metavar: "URL",
        action: "str",
        default: "",
        required: false,
        choices: &[],
        help: "The URL, for remote repositories (optional).\nWhen omitted the repository is considered \"local\"\nas it is not connected to an external repository,\nwhere packages may be installed by file or managed manually.",
    },
    ArgSpec {
        flags: &["--access-token"],
        dest: "access_token",
        metavar: "ACCESS_TOKEN",
        action: "str",
        default: "",
        required: false,
        choices: &[],
        help: "The access token to use for remote repositories which require a token.",
    },
    ArgSpec {
        flags: &["--source"],
        dest: "source",
        metavar: "SOURCE",
        action: "str",
        default: "USER",
        required: false,
        choices: &["USER", "SYSTEM"],
        help: "The type of source in ('USER', 'SYSTEM').\nSystem repositories are managed outside of Blender and are considered read-only.",
    },
    ArgSpec {
        flags: &["--cache"],
        dest: "cache",
        metavar: "BOOLEAN",
        action: "int_as_bool",
        default: "True",
        required: false,
        choices: &[],
        help: "Use package cache (default=1).",
    },
    ArgSpec {
        flags: &["--clear-all"],
        dest: "clear_all",
        metavar: "",
        action: "store_true",
        default: "False",
        required: false,
        choices: &[],
        help: "Clear all repositories before adding, simplifies test setup.",
    },
];

// -----------------------------------------------------------------------------
// Sub-commands (cli_extension_args_* / cli_extension_args_extra)

/// One sub-parser: name, help, description, arguments in definition
/// order, and the `set_defaults(func=...)` dispatch target. All use
/// `argparse.RawTextHelpFormatter`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubcommandSpec {
    pub name: &'static str,
    pub help: &'static str,
    /// Empty when the original passes no `description=`.
    pub description: &'static str,
    pub args: &'static [ArgSpec],
    /// Dispatch target with its argument mapping.
    pub func: &'static str,
}

const REPO_ADD_ALL_ARGS: &[ArgSpec] = &[
    ARG_REPO_ID,
    REPO_ADD_ARGS[0],
    REPO_ADD_ARGS[1],
    REPO_ADD_ARGS[2],
    REPO_ADD_ARGS[3],
    REPO_ADD_ARGS[4],
    REPO_ADD_ARGS[5],
    REPO_ADD_ARGS[6],
    ARG_NO_PREFS,
];

/// Every sub-command added by `cli_extension_args_extra`, in order:
/// package commands first, then preference (repository) commands.
pub const SUBCOMMANDS: &[SubcommandSpec] = &[
    SubcommandSpec {
        name: "list",
        help: "List all packages.",
        description: "List packages from all enabled repositories.",
        args: &[ARG_SYNC],
        func: "subcmd_query.list(sync=args.sync)",
    },
    SubcommandSpec {
        name: "sync",
        help: "Synchronize with remote repositories.",
        description: "Download package information for remote repositories.",
        args: &[],
        func: "subcmd_utils.sync(show_done=False)",
    },
    SubcommandSpec {
        // `cli_extension_args_upgrade` registers the name "update".
        name: "update",
        help: "Upgrade any outdated packages.",
        description: "Download and update any outdated packages.",
        args: &[ARG_SYNC],
        func: "subcmd_pkg.update(sync=args.sync)",
    },
    SubcommandSpec {
        name: "install",
        help: "Install packages.",
        description: "",
        args: &[ARG_SYNC, ARG_PACKAGES, ARG_ENABLE, ARG_NO_PREFS],
        func: "subcmd_pkg.install(sync=args.sync, packages=args.packages.split(','), enable_on_install=args.enable, no_prefs=args.no_prefs)",
    },
    SubcommandSpec {
        name: "install-file",
        help: "Install package from file.",
        description: "Install a package file into a user repository.",
        args: &[ARG_FILE, ARG_REPO, ARG_ENABLE, ARG_NO_PREFS],
        func: "subcmd_pkg.install_file(filepath=args.file, repo_id=args.repo, enable_on_install=args.enable, no_prefs=args.no_prefs)",
    },
    SubcommandSpec {
        name: "remove",
        help: "Remove packages.",
        description: "Disable & remove package(s).",
        args: &[ARG_PACKAGES, ARG_NO_PREFS],
        func: "subcmd_pkg.remove(packages=args.packages.split(','), no_prefs=args.no_prefs)",
    },
    SubcommandSpec {
        name: "repo-list",
        help: "List repositories.",
        description: "List all repositories stored in Blender's preferences.",
        args: &[],
        func: "subcmd_repo.list()",
    },
    SubcommandSpec {
        name: "repo-info",
        help: "Show repository information.",
        description: "Show high level information about a repository,\nusing the listing downloaded by the last \"sync\".",
        args: &[ARG_SYNC, ARG_REPO_ID],
        func: "subcmd_repo.info(repo_id=args.repo_id, sync=args.sync)",
    },
    SubcommandSpec {
        name: "repo-add",
        help: "Add repository.",
        description: "Add a new local or remote repository.",
        args: REPO_ADD_ALL_ARGS,
        func: "subcmd_repo.add(repo_id=args.repo_id, name=args.name, directory=args.directory, url=args.url, access_token=args.access_token, source=args.source, cache=args.cache, clear_all=args.clear_all, no_prefs=args.no_prefs)",
    },
    SubcommandSpec {
        name: "repo-remove",
        help: "Remove repository.",
        description: "Remove a repository.",
        args: &[ARG_REPO_ID, ARG_NO_PREFS],
        func: "subcmd_repo.remove(repo_id=args.repo_id, no_prefs=args.no_prefs)",
    },
];

pub fn subcommand_spec(name: &str) -> Option<&'static SubcommandSpec> {
    SUBCOMMANDS.iter().find(|spec| spec.name == name)
}

/// Parsed argument value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArgValue {
    Bool(bool),
    Str(String),
}

impl ArgValue {
    pub fn as_bool(&self) -> bool {
        matches!(self, ArgValue::Bool(true))
    }
    pub fn as_str(&self) -> &str {
        match self {
            ArgValue::Str(s) => s,
            ArgValue::Bool(_) => "",
        }
    }
}

/// A parsed sub-command invocation with defaults applied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedCommand {
    pub spec: &'static SubcommandSpec,
    pub values: BTreeMap<&'static str, ArgValue>,
}

impl ParsedCommand {
    pub fn bool_arg(&self, dest: &str) -> bool {
        self.values.get(dest).is_some_and(ArgValue::as_bool)
    }
    pub fn str_arg(&self, dest: &str) -> &str {
        self.values.get(dest).map_or("", ArgValue::as_str)
    }
    /// `packages` positional split on commas, as the dispatch lambdas do.
    pub fn packages(&self) -> Vec<String> {
        self.str_arg("packages")
            .split(',')
            .map(str::to_string)
            .collect()
    }
    /// `repo-add` arguments in `subcmd_repo.add` shape.
    pub fn repo_add_args(&self) -> RepoAddArgs {
        RepoAddArgs {
            name: self.str_arg("name").to_string(),
            repo_id: self.str_arg("repo_id").to_string(),
            directory: self.str_arg("directory").to_string(),
            url: self.str_arg("url").to_string(),
            access_token: self.str_arg("access_token").to_string(),
            source: self.str_arg("source").to_string(),
            cache: self.bool_arg("cache"),
            clear_all: self.bool_arg("clear_all"),
            no_prefs: self.bool_arg("no_prefs"),
        }
    }
}

fn default_value(spec: &ArgSpec) -> ArgValue {
    match spec.action {
        "store_true" => ArgValue::Bool(false),
        "int_as_bool" => ArgValue::Bool(spec.default == "True"),
        _ => ArgValue::Str(spec.default.to_string()),
    }
}

/// Parse `argv` (after `blender --command extension`) against
/// [`SUBCOMMANDS`], mirroring argparse behaviour for this table:
/// `--flag`, `--opt value`, `--opt=value`, `-s`/`-e`/`-r value`,
/// positionals in definition order, choices and `0`/`1` validation,
/// required-argument errors.
pub fn parse_extension_args(argv: &[String]) -> Result<ParsedCommand, String> {
    let Some((name, rest)) = argv.split_first() else {
        return Err("the following arguments are required: command".to_string());
    };
    let Some(spec) = subcommand_spec(name) else {
        let choices: Vec<&str> = SUBCOMMANDS.iter().map(|s| s.name).collect();
        return Err(format!(
            "invalid choice: '{name}' (choose from {})",
            choices
                .iter()
                .map(|c| format!("'{c}'"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    };
    let mut values: BTreeMap<&'static str, ArgValue> = spec
        .args
        .iter()
        .map(|arg| (arg.dest, default_value(arg)))
        .collect();
    let positionals: Vec<&ArgSpec> = spec.args.iter().filter(|a| a.flags.is_empty()).collect();
    let mut positional_index = 0;
    let mut i = 0;
    while i < rest.len() {
        let token = &rest[i];
        if let Some(flag) = token.strip_prefix('-').filter(|f| !f.is_empty()) {
            let (flag_name, inline_value) = match token.split_once('=') {
                Some((name, value)) if token.starts_with("--") => (name, Some(value)),
                _ => (token.as_str(), None),
            };
            let _ = flag;
            let Some(arg) = spec.args.iter().find(|a| a.flags.contains(&flag_name)) else {
                return Err(format!("unrecognized arguments: {token}"));
            };
            match arg.action {
                "store_true" => {
                    values.insert(arg.dest, ArgValue::Bool(true));
                }
                _ => {
                    let value = match inline_value {
                        Some(value) => value.to_string(),
                        None => {
                            i += 1;
                            rest.get(i)
                                .cloned()
                                .ok_or_else(|| format!("argument {flag_name}: expected one argument"))?
                        }
                    };
                    values.insert(arg.dest, convert_value(arg, &value)?);
                }
            }
        } else {
            let Some(arg) = positionals.get(positional_index) else {
                return Err(format!("unrecognized arguments: {token}"));
            };
            values.insert(arg.dest, convert_value(arg, token)?);
            positional_index += 1;
        }
        i += 1;
    }
    for arg in spec.args.iter().filter(|a| a.required) {
        let missing = match values.get(arg.dest) {
            Some(ArgValue::Str(s)) => s.is_empty() && arg.flags.is_empty(),
            _ => false,
        };
        // Required optionals (e.g. --repo) have no usable default either;
        // argparse tracks presence, approximated here by empty value for
        // positionals and by the sentinel check below for options.
        if missing {
            return Err(format!(
                "the following arguments are required: {}",
                if arg.metavar.is_empty() {
                    arg.dest
                } else {
                    arg.metavar
                }
            ));
        }
    }
    if spec.args.iter().any(|a| a.dest == "repo" && a.required)
        && values.get("repo").map_or("", ArgValue::as_str).is_empty()
    {
        return Err("the following arguments are required: -r/--repo".to_string());
    }
    Ok(ParsedCommand { spec, values })
}

fn convert_value(arg: &ArgSpec, value: &str) -> Result<ArgValue, String> {
    if !arg.choices.is_empty() && !arg.choices.contains(&value) {
        return Err(format!(
            "argument {}: invalid choice: '{value}' (choose from {})",
            arg.flags.first().copied().unwrap_or(arg.dest),
            arg.choices
                .iter()
                .map(|c| format!("'{c}'"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if arg.action == "int_as_bool" {
        return arg_handle_int_as_bool(value)
            .map(ArgValue::Bool)
            .map_err(|e| format!("argument {}: {e}", arg.flags.first().copied().unwrap_or(arg.dest)));
    }
    Ok(ArgValue::Str(value.to_string()))
}

// -----------------------------------------------------------------------------
// Handler

pub const CLI_PROG: &str = "blender --command extension";

/// Valid-tags file Blender ships, relative to this module's directory:
/// `../../modules/_bpy_internal/extensions/tags.py`. Overrides
/// `blender_ext.ARG_DEFAULTS_OVERRIDE.build_valid_tags`.
pub fn build_valid_tags_path(module_dir: &Path) -> PathBuf {
    module_dir
        .join("..")
        .join("..")
        .join("modules")
        .join("_bpy_internal")
        .join("extensions")
        .join("tags.py")
}

/// `cli_extension_handler`: delegate to `blender_ext.main` with
/// `args_internal=False`, this module's extra sub-commands and
/// [`CLI_PROG`]; the closure stands in for that driver.
pub fn cli_extension_handler<F>(args: &[String], module_dir: &Path, main: F) -> i32
where
    F: FnOnce(&[String], bool, &[SubcommandSpec], &str, &Path) -> i32,
{
    let tags_path = build_valid_tags_path(module_dir);
    main(args, false, SUBCOMMANDS, CLI_PROG, &tags_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn colorize_and_show_color() {
        assert!(!show_color(Some("1"), true));
        assert!(show_color(Some(""), true));
        assert!(!show_color(None, false));
        assert_eq!(colorize(false, "x", "red"), "x");
        assert_eq!(colorize(true, "x", "red"), "\u{1b}[0;31mx\u{1b}[0m");
        assert_eq!(COLOR_CODES.len(), 19);
    }

    #[test]
    fn expand_package_ids_cases() {
        let repos = vec![
            RepoPackages {
                module: "official".into(),
                remote_url: "https://x".into(),
                packages: Some(["a".into(), "b".into()].into_iter().collect()),
            },
            RepoPackages {
                module: "local".into(),
                remote_url: String::new(),
                packages: None,
            },
        ];
        assert_eq!(
            expand_package_ids_from_remote(&argv(&["official.a", "b"]), &repos),
            Ok(vec![(0, "a".into()), (0, "b".into())])
        );
        assert_eq!(
            expand_package_ids_from_remote(&argv(&["nope.a"]), &repos),
            Err("Repository \"nope\" not found in [\"local\", \"official\"]!".into())
        );
        assert_eq!(
            expand_package_ids_from_remote(&argv(&["official."]), &repos),
            Err("Malformed package name \"official.\", expected \"repo_id.pkg_id\"!".into())
        );
        // Local repo without data is an error even when ids resolve.
        let err = expand_package_ids_from_local(&argv(&["a"]), &repos).unwrap_err();
        assert!(err.contains("has no data, sync may be needed!"));
        assert!(err.contains("not installed in local repositories!"));
    }

    #[test]
    fn list_rendering_statuses_and_blocked_warning() {
        let item = |version: &str, block: Option<&str>| PkgListItem {
            version: version.into(),
            name: "Pkg".into(),
            tagline: String::new(),
            block_reason: block.map(str::to_string),
        };
        let repo = RepoListData {
            name: "Official".into(),
            module: "official".into(),
            remote_url: "https://x".into(),
            local: Some(
                [
                    ("old".into(), item("1.0", None)),
                    ("orphan".into(), item("1.0", None)),
                    ("bad".into(), item("1.0", Some("malware"))),
                ]
                .into_iter()
                .collect(),
            ),
            remote: Some(
                [
                    ("old".into(), item("1.1", None)),
                    ("new".into(), item("2.0", None)),
                    ("bad".into(), item("1.0", Some("malware"))),
                ]
                .into_iter()
                .collect(),
            ),
        };
        let out = subcmd_query_list(false, &[repo], &BTreeMap::new());
        let text = out.stdout_lines.join("\n");
        assert!(text.contains("old [outdated: 1.0 -> 1.1]"));
        assert!(text.contains("orphan [orphan]"));
        assert!(text.contains("new: \"Pkg\", <no tagline>"));
        assert!(text.contains("Blocked: malware"));
        assert_eq!(out.blocked_and_installed_count, 1);
        assert!(out.stderr_text.contains("1 installed extension(s) are blocked!"));
    }

    #[test]
    fn repo_list_masks_token() {
        let repos = vec![
            RepoInfo {
                module: "official".into(),
                name: "Official".into(),
                directory: "/r".into(),
                remote_url: "https://x".into(),
                access_token: "secret".into(),
                ..Default::default()
            },
            RepoInfo {
                module: "local".into(),
                name: "Local".into(),
                directory: "/l".into(),
                source: "USER".into(),
                ..Default::default()
            },
        ];
        let lines = subcmd_repo_list_lines(&repos);
        assert!(lines.contains(&"    access_token: \"******\"".to_string()));
        assert!(lines.contains(&"    source: \"USER\"".to_string()));
    }

    #[test]
    fn repo_add_validation() {
        let mut args = RepoAddArgs {
            repo_id: "r".into(),
            url: "https://x".into(),
            source: "SYSTEM".into(),
            cache: true,
            ..Default::default()
        };
        assert!(subcmd_repo_add_plan(&args).is_err());
        args.source = "USER".into();
        args.access_token = "tok".into();
        let plan = subcmd_repo_add_plan(&args).unwrap();
        assert!(matches!(
            plan[0],
            RepoAddStep::CreateRepository { use_access_token: true, .. }
        ));
        args.url.clear();
        assert!(subcmd_repo_add_plan(&args).is_err());
    }

    #[test]
    fn parse_subcommands() {
        let parsed = parse_extension_args(&argv(&["install", "-s", "a.b,c", "--enable"]))
            .unwrap();
        assert!(parsed.bool_arg("sync"));
        assert!(parsed.bool_arg("enable"));
        assert_eq!(parsed.packages(), vec!["a.b".to_string(), "c".to_string()]);

        let parsed = parse_extension_args(&argv(&[
            "repo-add",
            "myrepo",
            "--url=https://x",
            "--cache",
            "0",
            "--clear-all",
        ]))
        .unwrap();
        let add = parsed.repo_add_args();
        assert_eq!(add.repo_id, "myrepo");
        assert_eq!(add.source, "USER");
        assert!(!add.cache);
        assert!(add.clear_all);

        assert!(parse_extension_args(&argv(&["install-file", "f.zip"])).is_err());
        assert!(parse_extension_args(&argv(&["bogus"])).is_err());
        assert!(parse_extension_args(&argv(&["repo-add", "r", "--cache", "2"])).is_err());
        assert!(parse_extension_args(&argv(&["repo-add", "r", "--source", "X"])).is_err());
        assert_eq!(SUBCOMMANDS.len(), 10);
    }

    #[test]
    fn plans_write_prefs_rules() {
        let marked = vec![(0, "a".to_string())];
        // Install: only when dirty.
        assert!(!subcmd_pkg_install_plan(false, &marked, false, false, false)
            .contains(&PkgStep::WritePreferences));
        assert!(subcmd_pkg_install_plan(false, &marked, false, false, true)
            .contains(&PkgStep::WritePreferences));
        // Remove: unconditional unless --no-prefs.
        assert!(subcmd_pkg_remove_plan(&marked, false).contains(&PkgStep::WritePreferences));
        assert!(!subcmd_pkg_remove_plan(&marked, true).contains(&PkgStep::WritePreferences));
    }
}
