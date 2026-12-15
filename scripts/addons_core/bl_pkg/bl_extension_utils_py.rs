//! Rust port of `scripts/addons_core/bl_pkg/bl_extension_utils.py`.
//! Non-blocking package management with no `bpy` use upstream: command
//! argv builders, `CommandBatch` pooling, normalized manifests, repo data
//! sources/cache, and directory locking. Sub-process JSON streaming and
//! delegation to `cli.blender_ext` validation are the named omissions;
//! manifest values arrive as the small [`Value`] tree a JSON/TOML parser
//! would produce.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const ORIGINAL_PATH: &str = "scripts/addons_core/bl_pkg/bl_extension_utils.py";
pub const ORIGINAL_LINES: u32 = 2512;
pub const STATUS: &str = "written-partial: sub-process JSON streaming (command_output_from_json_0), JSON/TOML parsing, and cli.blender_ext validation/platform delegation omitted";

pub const ALL: &[&str] = &[
    "repo_sync",
    "repo_upgrade",
    "repo_listing",
    "pkg_install_files",
    "pkg_install",
    "pkg_uninstall",
    "pkg_make_obsolete_for_testing",
    "pkg_theme_file_list",
    "pkg_manifest_params_compatible_or_error",
    "platform_from_this_system",
    "url_append_query_for_blender",
    "url_parse_for_blender",
    "seconds_as_human_readable_text",
    "file_mtime_or_none",
    "scandir_with_demoted_errors",
    "rmtree_with_fallback_or_error",
    "json_from_filepath",
    "toml_from_filepath",
    "json_to_filepath",
    "pkg_manifest_dict_is_valid_or_error",
    "pkg_manifest_dict_from_archive_or_error",
    "pkg_manifest_archive_url_abs_from_remote_url",
    "python_versions_from_wheel_python_tag",
    "CommandBatch",
    "RepoCacheStore",
    "RepoLock",
    "RepoLockContext",
    "repo_lock_directory_query",
];

pub const REPO_LOCAL_PRIVATE_DIR: &str = ".blender_ext";
pub const REPO_LOCAL_PRIVATE_LOCK: &str = "index.lock";
pub const PKG_REPO_LIST_FILENAME: &str = "index.json";
pub const PKG_MANIFEST_FILENAME_TOML: &str = "blender_manifest.toml";
pub const PKG_EXT: &str = ".zip";
pub const PKG_TEMP_PREFIX_AND_SUFFIX: (&str, &str) = (".", ".~temp~");
pub const REPO_LOCAL_JSON: &str = ".blender_ext/index.json";
pub const ASSETLIB_AUTH_METHOD_DEFAULT: &str = "PER_LIBRARY";
pub const ASSETLIB_AUTH_METHOD_VALID: &[&str] = &["PER_LIBRARY", "FROM_REPOSITORY"];
pub const IDLE_WAIT_ON_READ: f64 = 0.05;
const REPO_LOCK_SIZE_LIMIT: usize = 16384;

pub type InfoItem = (String, String);
pub const COMPLETE_ITEM: (&str, &str) = ("DONE", "");

/// Minimal parsed JSON/TOML value tree.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Str(String),
    List(Vec<Value>),
    Map(BTreeMap<String, Value>),
}
impl Value {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_list(&self) -> Option<&[Value]> {
        match self {
            Value::List(l) => Some(l),
            _ => None,
        }
    }
    pub fn as_map(&self) -> Option<&BTreeMap<String, Value>> {
        match self {
            Value::Map(m) => Some(m),
            _ => None,
        }
    }
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Value::Int(i) => Some(*i),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }
}
pub type Dict = BTreeMap<String, Value>;

pub fn rpt_(text: &str) -> &str {
    text
}

pub fn file_mtime_or_none(filepath: &Path) -> Option<i64> {
    let modified = std::fs::metadata(filepath).ok()?.modified().ok()?;
    match modified.duration_since(UNIX_EPOCH) {
        Ok(d) => Some(d.as_secs() as i64),
        Err(e) => Some(-(e.duration().as_secs() as i64)),
    }
}

pub fn file_mtime_or_none_with_error_fn(
    filepath: &Path,
    error_fn: &mut dyn FnMut(String),
) -> Option<i64> {
    match std::fs::metadata(filepath) {
        Ok(md) => md
            .modified()
            .ok()
            .and_then(|m| m.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => {
            error_fn(e.to_string());
            None
        }
    }
}

/// Directory entries, demoting scan errors to an empty list + message.
pub fn scandir_with_demoted_errors(path: &Path) -> (Vec<PathBuf>, Option<String>) {
    match std::fs::read_dir(path) {
        Ok(entries) => (
            entries.filter_map(|e| e.ok().map(|e| e.path())).collect(),
            None,
        ),
        Err(ex) => (Vec::new(), Some(format!("Error: scandir {ex}"))),
    }
}

/// Remove a tree/file/link, returning an error string on failure.
pub fn rmtree_with_fallback_or_error(
    path: &Path,
    remove_file: bool,
    remove_link: bool,
) -> Option<String> {
    let md = match std::fs::symlink_metadata(path) {
        Ok(md) => md,
        Err(e) => return Some(e.to_string()),
    };
    let result = if md.file_type().is_symlink() {
        if remove_link {
            std::fs::remove_file(path)
        } else {
            return None;
        }
    } else if md.is_dir() {
        std::fs::remove_dir_all(path)
    } else if remove_file {
        std::fs::remove_file(path)
    } else {
        return None;
    };
    result.err().map(|e| e.to_string())
}

/// Command line that runs the extension CLI in a sub-process.
pub fn blender_ext_cmd(python_args: &[String], base_dir: &Path) -> Vec<String> {
    let mut cmd: Vec<String> = python_args.to_vec();
    cmd.push(
        base_dir
            .join("cli")
            .join("blender_ext.py")
            .to_string_lossy()
            .into_owned(),
    );
    cmd
}

pub fn repositories_validate_or_errors(_repos: &[String]) -> Option<Vec<InfoItem>> {
    None
}

fn is_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_alphanumeric() || c == '_')
}

/// Package directories in a repository: skips dot/underscore dirs, reports
/// non-identifier names.
pub fn repository_iter_package_dirs(
    directory: &Path,
    ignore_missing: bool,
    error_fn: &mut dyn FnMut(String),
) -> Vec<PathBuf> {
    let entries = match std::fs::read_dir(directory) {
        Ok(e) => e,
        Err(ex) => {
            if !(ignore_missing && ex.kind() == std::io::ErrorKind::NotFound) {
                error_fn(ex.to_string());
            }
            return Vec::new();
        }
    };
    let mut result = Vec::new();
    for entry in entries.flatten() {
        if !entry.path().is_dir() {
            continue;
        }
        let dirname = entry.file_name().to_string_lossy().into_owned();
        if dirname.starts_with('.') || dirname.starts_with('_') {
            continue;
        }
        if !is_identifier(&dirname) {
            error_fn(format!(
                "\"{}\" is not a supported module name, skipping",
                entry.path().display()
            ));
            continue;
        }
        result.push(entry.path());
    }
    result.sort();
    result
}

pub fn license_info_to_text(license_list: &[String]) -> String {
    let spdx = [
        ("GPL-2.0-only", "GNU General Public License v2.0 only"),
        ("GPL-2.0-or-later", "GNU General Public License v2.0 or later"),
        ("GPL-3.0-only", "GNU General Public License v3.0 only"),
        ("GPL-3.0-or-later", "GNU General Public License v3.0 or later"),
    ];
    license_list
        .iter()
        .map(|item| match item.strip_prefix("SPDX:") {
            Some(id) => spdx
                .iter()
                .find(|(k, _)| *k == id)
                .map(|(_, v)| v.to_string())
                .unwrap_or_else(|| id.to_string()),
            None => item.clone(),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn pkg_theme_file_list(directory: &Path, pkg_idname: &str) -> (PathBuf, Vec<String>) {
    let theme_dir = directory.join(pkg_idname);
    let mut theme_files: Vec<String> = std::fs::read_dir(&theme_dir)
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| !e.path().is_dir())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|name| !name.starts_with('.') && name.to_lowercase().ends_with(".xml"))
                .collect()
        })
        .unwrap_or_default();
    theme_files.sort();
    (theme_dir, theme_files)
}

pub fn repo_index_outdated(directory: &Path, now_secs: f64) -> bool {
    let filepath_json = directory.join(REPO_LOCAL_JSON);
    match file_mtime_or_none(&filepath_json) {
        None => true,
        Some(mtime) => (now_secs - mtime as f64).abs() > 3600.0 * 24.0,
    }
}

pub fn now_secs() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

// --- URL query handling ----------------------------------------------------

fn percent_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(v) => {
                        out.push(v);
                        i += 3;
                    }
                    Err(_) => {
                        out.push(bytes[i]);
                        i += 1;
                    }
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

struct UrlParts {
    scheme: String,
    netloc: String,
    path: String,
    query: String,
    fragment: String,
}

fn url_parse(url: &str) -> UrlParts {
    let (rest, fragment) = match url.split_once('#') {
        Some((r, f)) => (r, f.to_string()),
        None => (url, String::new()),
    };
    let (rest, query) = match rest.split_once('?') {
        Some((r, q)) => (r, q.to_string()),
        None => (rest, String::new()),
    };
    let (scheme, rest) = match rest.split_once("://") {
        Some((s, r)) => (s.to_string(), r),
        None => (String::new(), rest),
    };
    let (netloc, path) = if scheme.is_empty() {
        (String::new(), rest.to_string())
    } else {
        match rest.find('/') {
            Some(i) => (rest[..i].to_string(), rest[i..].to_string()),
            None => (rest.to_string(), String::new()),
        }
    };
    UrlParts {
        scheme,
        netloc,
        path,
        query,
        fragment,
    }
}

fn url_unparse(parts: &UrlParts) -> String {
    let mut out = String::new();
    if !parts.scheme.is_empty() {
        out.push_str(&parts.scheme);
        out.push_str("://");
        out.push_str(&parts.netloc);
    }
    out.push_str(&parts.path);
    if !parts.query.is_empty() {
        out.push('?');
        out.push_str(&parts.query);
    }
    if !parts.fragment.is_empty() {
        out.push('#');
        out.push_str(&parts.fragment);
    }
    out
}

fn parse_qsl(query: &str) -> Vec<(String, String)> {
    query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| match pair.split_once('=') {
            Some((k, v)) => (percent_decode(k), percent_decode(v)),
            None => (percent_decode(pair), String::new()),
        })
        .collect()
}

pub fn url_append_query(url: &str, query: &[(&str, &str)]) -> String {
    let query: Vec<(&str, &str)> = query
        .iter()
        .copied()
        .filter(|(_, v)| !v.is_empty())
        .collect();
    if query.is_empty() {
        return url.to_string();
    }
    let mut parts = url_parse(url);
    let mut all: Vec<(String, String)> = parse_qsl(&parts.query);
    for (key, value) in query {
        if let Some(existing) = all.iter_mut().find(|(k, _)| k == key) {
            existing.1 = value.to_string();
        } else {
            all.push((key.to_string(), value.to_string()));
        }
    }
    parts.query = all
        .iter()
        .map(|(k, v)| format!("{}={}", percent_encode(k), percent_encode(v)))
        .collect::<Vec<_>>()
        .join("&");
    url_unparse(&parts)
}

pub fn url_append_query_for_blender(
    url: &str,
    platform: &str,
    blender_version: (u32, u32, u32),
    python_version: (u32, u32, u32),
) -> String {
    if url.starts_with("file://") {
        return url.to_string();
    }
    let bv = format!("{}.{}.{}", blender_version.0, blender_version.1, blender_version.2);
    let pv = format!("{}.{}.{}", python_version.0, python_version.1, python_version.2);
    url_append_query(
        url,
        &[
            ("platform", platform),
            ("blender_version", &bv),
            ("python_version", &pv),
        ],
    )
}

/// Strip query/fragment; return known query values, resolving a relative
/// `repository` against the base URL.
pub fn url_parse_for_blender(url: &str) -> (String, BTreeMap<String, String>) {
    let parts = url_parse(url);
    let stripped = url_unparse(&UrlParts {
        scheme: parts.scheme.clone(),
        netloc: parts.netloc.clone(),
        path: parts.path.clone(),
        query: String::new(),
        fragment: String::new(),
    });
    let mut known = BTreeMap::new();
    for (key, value) in parse_qsl(&parts.query) {
        if value.is_empty() {
            continue;
        }
        let resolved = match key.as_str() {
            "blender_version_min" | "blender_version_max" | "python_versions" | "platforms" => {
                Some(value)
            }
            "repository" => {
                if let Some(rest) = value.strip_prefix('/') {
                    Some(url_unparse(&UrlParts {
                        scheme: parts.scheme.clone(),
                        netloc: parts.netloc.clone(),
                        path: rest.to_string(),
                        query: String::new(),
                        fragment: String::new(),
                    }))
                } else if let Some(rest) = value.strip_prefix("./") {
                    let base = parts
                        .path
                        .rsplit_once('/')
                        .map(|(b, _)| b)
                        .unwrap_or("");
                    Some(url_unparse(&UrlParts {
                        scheme: parts.scheme.clone(),
                        netloc: parts.netloc.clone(),
                        path: format!("{base}/{rest}"),
                        query: String::new(),
                        fragment: String::new(),
                    }))
                } else {
                    Some(value)
                }
            }
            _ => None,
        };
        if let Some(v) = resolved {
            known.insert(key, v);
        }
    }
    (stripped, known)
}

pub fn seconds_as_human_readable_text(mut seconds: f64, unit_num: usize) -> String {
    let units = [
        ("year", "years", 31_556_952.0),
        ("week", "weeks", 604_800.0),
        ("day", "days", 86_400.0),
        ("hour", "hours", 3_600.0),
        ("minute", "minutes", 60.0),
        ("second", "seconds", 1.0),
    ];
    let mut result = Vec::new();
    for (unit, plural, value) in units {
        if seconds >= value {
            let count = (seconds / value) as i64;
            seconds -= count as f64 * value;
            result.push(format!("{count} {}", if count > 1 { plural } else { unit }));
            if result.len() == unit_num {
                break;
            }
        }
    }
    if result.is_empty() {
        result.push(format!("{seconds:.2} seconds"));
    }
    result.join(", ")
}

// --- Command argv builders (sub-process execution omitted) ------------------

fn temp_arg() -> String {
    format!("{}/{}", PKG_TEMP_PREFIX_AND_SUFFIX.0, PKG_TEMP_PREFIX_AND_SUFFIX.1)
}
fn version_arg(v: (u32, u32, u32)) -> String {
    format!("{}.{}.{}", v.0, v.1, v.2)
}

#[derive(Clone, Debug, Default)]
pub struct RepoSyncArgs {
    pub directory: String,
    pub remote_name: String,
    pub remote_url: String,
    pub online_user_agent: String,
    pub access_token: String,
    pub timeout: f64,
    pub force_exit_ok: bool,
    pub dry_run: bool,
    pub demote_connection_errors_to_status: bool,
    pub extension_override: String,
}

/// `None` argv when `dry_run` (only the DONE item is yielded upstream).
pub fn repo_sync_argv(args: &RepoSyncArgs) -> Option<Vec<String>> {
    if args.dry_run {
        return None;
    }
    let mut argv = vec![
        "sync".into(),
        "--local-dir".into(),
        args.directory.clone(),
        "--remote-name".into(),
        args.remote_name.clone(),
        "--remote-url".into(),
        args.remote_url.clone(),
        "--online-user-agent".into(),
        args.online_user_agent.clone(),
        "--access-token".into(),
        args.access_token.clone(),
        "--timeout".into(),
        format!("{}", args.timeout),
    ];
    if args.force_exit_ok {
        argv.push("--force-exit-ok".into());
    }
    if args.demote_connection_errors_to_status {
        argv.push("--demote-connection-errors-to-status".into());
    }
    if !args.extension_override.is_empty() {
        argv.push("--extension-override".into());
        argv.push(args.extension_override.clone());
    }
    Some(argv)
}

pub fn repo_upgrade_argv(
    directory: &str,
    remote_url: &str,
    online_user_agent: &str,
    access_token: &str,
) -> Vec<String> {
    vec![
        "upgrade".into(),
        "--local-dir".into(),
        directory.into(),
        "--remote-url".into(),
        remote_url.into(),
        "--online-user-agent".into(),
        online_user_agent.into(),
        "--access-token".into(),
        access_token.into(),
        "--temp-prefix-and-suffix".into(),
        temp_arg(),
    ]
}

pub fn pkg_install_files_argv(
    directory: &str,
    files: &[String],
    blender_version: (u32, u32, u32),
    python_version: (u32, u32, u32),
) -> Vec<String> {
    let mut argv = vec!["install-files".to_string()];
    argv.extend(files.iter().cloned());
    argv.extend([
        "--local-dir".into(),
        directory.into(),
        "--blender-version".into(),
        version_arg(blender_version),
        "--python-version".into(),
        version_arg(python_version),
        "--temp-prefix-and-suffix".into(),
        temp_arg(),
    ]);
    argv
}

#[derive(Clone, Debug, Default)]
pub struct PkgInstallArgs {
    pub directory: String,
    pub remote_url: String,
    pub pkg_id_sequence: Vec<String>,
    pub blender_version: (u32, u32, u32),
    pub python_version: (u32, u32, u32),
    pub online_user_agent: String,
    pub access_token: String,
    pub timeout: f64,
    pub use_cache: bool,
}

pub fn pkg_install_argv(args: &PkgInstallArgs) -> Vec<String> {
    vec![
        "install".into(),
        args.pkg_id_sequence.join(","),
        "--local-dir".into(),
        args.directory.clone(),
        "--remote-url".into(),
        args.remote_url.clone(),
        "--blender-version".into(),
        version_arg(args.blender_version),
        "--python-version".into(),
        version_arg(args.python_version),
        "--online-user-agent".into(),
        args.online_user_agent.clone(),
        "--access-token".into(),
        args.access_token.clone(),
        "--local-cache".into(),
        if args.use_cache { "1".into() } else { "0".into() },
        "--timeout".into(),
        format!("{}", args.timeout),
        "--temp-prefix-and-suffix".into(),
        temp_arg(),
    ]
}

pub fn pkg_uninstall_argv(
    directory: &str,
    user_directory: &str,
    pkg_id_sequence: &[String],
) -> Vec<String> {
    vec![
        "uninstall".into(),
        pkg_id_sequence.join(","),
        "--local-dir".into(),
        directory.into(),
        "--user-dir".into(),
        user_directory.into(),
        "--temp-prefix-and-suffix".into(),
        temp_arg(),
    ]
}

/// Rewrite the manifest version to 0.0.0 (testing helper; weak matching
/// upstream, kept line-based here).
pub fn pkg_make_obsolete_for_testing(local_dir: &Path, pkg_id: &str) -> Result<(), String> {
    let filepath = local_dir.join(pkg_id).join(PKG_MANIFEST_FILENAME_TOML);
    let data = std::fs::read_to_string(&filepath).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for line in data.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("version")
            && trimmed[7..].trim_start().starts_with('=')
        {
            out.push("version = \"0.0.0\"".to_string());
        } else {
            out.push(line.to_string());
        }
    }
    std::fs::write(&filepath, out.join("\n") + "\n").map_err(|e| e.to_string())
}

pub fn pkg_manifest_archive_url_abs_from_remote_url(
    remote_url: &str,
    archive_url: &str,
) -> String {
    if let Some(rest) = archive_url.strip_prefix("./") {
        if remote_url.ends_with(PKG_REPO_LIST_FILENAME) {
            return format!(
                "{}{}",
                &remote_url[..remote_url.len() - PKG_REPO_LIST_FILENAME.len()],
                rest
            );
        }
        return format!("{}/{}", remote_url.trim_end_matches('/'), rest);
    }
    archive_url.to_string()
}

pub fn pkg_repo_cache_clear(local_dir: &Path) {
    let cache_dir = local_dir.join(REPO_LOCAL_PRIVATE_DIR).join("cache");
    if !cache_dir.is_dir() {
        return;
    }
    let (entries, _) = scandir_with_demoted_errors(&cache_dir);
    for entry in entries {
        if entry.is_dir() {
            continue;
        }
        if entry.extension().is_some_and(|e| e == "zip") {
            let _ = std::fs::remove_file(entry);
        }
    }
}

// --- Wheel tag parsing -------------------------------------------------------

/// `cp311`/`py3` style tags -> version set, or an error string. Dotted
/// tags (`cp311.cp312`) union their versions.
pub fn python_versions_from_wheel_python_tag(
    python_tag: &str,
) -> Result<BTreeSet<Vec<u32>>, String> {
    let mut result = BTreeSet::new();
    for tag in python_tag.split('.') {
        let digits: String = tag.chars().skip_while(|c| c.is_alphabetic()).collect();
        if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
            return Err(format!("unable to parse python tag {tag:?}"));
        }
        if digits.len() == 1 {
            result.insert(vec![digits.parse().map_err(|_| "bad version".to_string())?]);
        } else {
            let major: u32 = digits[..1].parse().map_err(|_| "bad version".to_string())?;
            let minor: u32 = digits[1..].parse().map_err(|_| "bad version".to_string())?;
            result.insert(vec![major, minor]);
        }
    }
    Ok(result)
}

pub fn python_versions_from_wheel_abi_tag(
    abi_tag: &str,
    stable_only: bool,
) -> Result<BTreeSet<Vec<u32>>, String> {
    if stable_only && !abi_tag.starts_with("abi") {
        return Ok(BTreeSet::new());
    }
    // `abi3` is the stable ABI for Python 3; `cp311` mirrors the python tag.
    if abi_tag == "abi3" {
        return Ok(BTreeSet::from([vec![3]]));
    }
    python_versions_from_wheel_python_tag(abi_tag)
}

pub fn python_versions_from_wheels(
    wheel_files: &[String],
) -> Result<BTreeSet<Vec<u32>>, String> {
    let mut result = BTreeSet::new();
    for wheel in wheel_files {
        let filename = wheel.rsplit('/').next().unwrap_or(wheel);
        let stem = filename.strip_suffix(".whl").unwrap_or(filename);
        let parts: Vec<&str> = stem.split('-').collect();
        if parts.len() < 3 {
            return Err(format!("wheel doesn't follow naming spec {filename:?}"));
        }
        result.extend(python_versions_from_wheel_python_tag(parts[parts.len() - 3])?);
    }
    Ok(result)
}

// --- CommandBatch ------------------------------------------------------------

pub const STATUS_NOT_YET_STARTED: u32 = 0;
pub const STATUS_RUNNING: u32 = 1;
pub const STATUS_COMPLETE: u32 = 2;

/// One command: a queue of message batches stands in for the generator.
#[derive(Clone, Debug)]
pub struct CommandBatchItem {
    pub batches: VecDeque<Vec<InfoItem>>,
    pub started: bool,
    pub status: u32,
    pub has_fatal_error: bool,
    pub has_error: bool,
    pub has_warning: bool,
    pub msg_log: Vec<InfoItem>,
    pub msg_log_len_last: usize,
    pub msg_type: String,
    pub msg_info: String,
}

impl CommandBatchItem {
    pub fn new(batches: Vec<Vec<InfoItem>>) -> Self {
        Self {
            batches: batches.into(),
            started: false,
            status: STATUS_NOT_YET_STARTED,
            has_fatal_error: false,
            has_error: false,
            has_warning: false,
            msg_log: Vec::new(),
            msg_log_len_last: 0,
            msg_type: String::new(),
            msg_info: String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandBatchExecNonBlockingResult {
    pub messages: Vec<Vec<InfoItem>>,
    pub all_complete: bool,
    pub status_data_changed: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CommandBatchStatusFlag {
    pub flag: u32,
    pub failure_count: usize,
    pub count: usize,
}

#[derive(Clone, Debug)]
pub struct CommandBatch {
    pub title: String,
    pub batch: Vec<CommandBatchItem>,
    pub batch_job_limit: usize,
    request_exit: bool,
    log_added_since_accessed: bool,
}

impl CommandBatch {
    pub fn new(title: &str, batch: Vec<CommandBatchItem>, batch_job_limit: usize) -> Self {
        Self {
            title: title.to_string(),
            batch,
            batch_job_limit,
            request_exit: false,
            log_added_since_accessed: true,
        }
    }

    /// Blocking execution; returns whether exit was requested.
    pub fn exec_blocking(
        &mut self,
        report_fn: &mut dyn FnMut(&str, &str),
        request_exit_fn: &dyn Fn() -> bool,
    ) -> bool {
        let mut request_exit: Option<bool> = None;
        for cmd in &mut self.batch {
            cmd.started = true;
            while let Some(messages) = cmd.batches.pop_front() {
                for (ty, msg) in &messages {
                    report_fn(ty, msg);
                }
                if request_exit.is_none() {
                    request_exit = Some(false);
                }
                if request_exit_fn() {
                    request_exit = Some(true);
                    break;
                }
            }
            if request_exit == Some(true) {
                break;
            }
        }
        request_exit.unwrap_or(true)
    }

    pub fn exec_non_blocking(
        &mut self,
        request_exit: bool,
    ) -> CommandBatchExecNonBlockingResult {
        if request_exit {
            self.request_exit = true;
        }
        let mut command_output: Vec<Vec<InfoItem>> =
            (0..self.batch.len()).map(|_| Vec::new()).collect();
        let mut status_data_changed = false;
        let mut running_count = 0usize;
        let mut complete_count = 0usize;

        for cmd_index in (0..self.batch.len()).rev() {
            let cmd = &mut self.batch[cmd_index];
            if cmd.status == STATUS_COMPLETE {
                complete_count += 1;
                continue;
            }
            if !cmd.started {
                if self.batch_job_limit != 0 && running_count >= self.batch_job_limit {
                    continue;
                }
                cmd.started = true;
                cmd.status = STATUS_RUNNING;
                status_data_changed = true;
            }
            let Some(messages) = cmd.batches.pop_front() else {
                cmd.status = STATUS_COMPLETE;
                complete_count += 1;
                status_data_changed = true;
                continue;
            };
            for (ty, msg) in messages {
                self.log_added_since_accessed = true;
                cmd.msg_type = ty.clone();
                cmd.msg_info = msg.clone();
                if ty == "DONE" {
                    cmd.status = STATUS_COMPLETE;
                    complete_count += 1;
                    status_data_changed = true;
                    break;
                }
                command_output[cmd_index].push((ty.clone(), msg.clone()));
                if ty != "PROGRESS" {
                    match ty.as_str() {
                        "FATAL_ERROR" if !cmd.has_fatal_error => {
                            cmd.has_fatal_error = true;
                            status_data_changed = true;
                        }
                        "ERROR" if !cmd.has_error => {
                            cmd.has_error = true;
                            status_data_changed = true;
                        }
                        "WARNING" if !cmd.has_warning => {
                            cmd.has_warning = true;
                            status_data_changed = true;
                        }
                        _ => {}
                    }
                    cmd.msg_log.push((ty, msg));
                }
            }
            if cmd.status == STATUS_RUNNING {
                running_count += 1;
            }
        }
        CommandBatchExecNonBlockingResult {
            messages: command_output,
            all_complete: complete_count == self.batch.len(),
            status_data_changed,
        }
    }

    pub fn calc_status_string(&self) -> Vec<String> {
        self.batch
            .iter()
            .filter(|c| !c.msg_type.is_empty() || !c.msg_info.is_empty())
            .map(|c| format!("{}: {}", c.msg_type, c.msg_info))
            .collect()
    }

    pub fn calc_status_data(&self) -> CommandBatchStatusFlag {
        let mut flag = 0;
        let mut failure_count = 0;
        for cmd in &self.batch {
            flag |= 1 << cmd.status;
            if cmd.has_fatal_error || cmd.has_error || cmd.has_warning {
                failure_count += 1;
            }
        }
        CommandBatchStatusFlag {
            flag,
            failure_count,
            count: self.batch.len(),
        }
    }

    pub fn calc_status_text_icon_from_data(
        status_data: CommandBatchStatusFlag,
        update_count: i32,
    ) -> (String, &'static str) {
        let fail_text = if status_data.failure_count == 0 {
            ""
        } else if status_data.failure_count == status_data.count {
            ", failed"
        } else {
            ", some actions failed"
        };
        if status_data.flag == (1 << STATUS_NOT_YET_STARTED)
            || status_data.flag & (1 << STATUS_RUNNING) != 0
        {
            return (format!("Checking for Extension Updates{fail_text}"), "SORTTIME");
        }
        if status_data.flag == (1 << STATUS_COMPLETE) {
            if update_count > 0 {
                let noun = if update_count == 1 {
                    "Extension Update Available"
                } else {
                    "Extension Updates Available"
                };
                return (format!("{noun} ({update_count}){fail_text}"), "INTERNET");
            }
            return (format!("All Extensions Up-to-date{fail_text}"), "CHECKMARK");
        }
        (format!("Internal error, unknown state!{fail_text}"), "ERROR")
    }

    pub fn calc_status_log_or_none(&mut self) -> Option<Vec<InfoItem>> {
        if !self.log_added_since_accessed {
            return None;
        }
        self.log_added_since_accessed = false;
        let mut result = Vec::new();
        for cmd in &self.batch {
            result.extend(cmd.msg_log.iter().cloned());
            if cmd.msg_type == "PROGRESS" {
                result.push((cmd.msg_type.clone(), cmd.msg_info.clone()));
            }
        }
        Some(result)
    }

    pub fn calc_status_log_since_last_request_or_none(
        &mut self,
    ) -> Option<Vec<Vec<InfoItem>>> {
        let mut result: Vec<Vec<InfoItem>> = Vec::new();
        let mut found = false;
        for cmd in &mut self.batch {
            if cmd.msg_log_len_last == cmd.msg_log.len() {
                result.push(Vec::new());
                continue;
            }
            result.push(cmd.msg_log[cmd.msg_log_len_last..].to_vec());
            cmd.msg_log_len_last = cmd.msg_log.len();
            found = true;
        }
        if found {
            Some(result)
        } else {
            None
        }
    }
}

// --- Normalized manifests ----------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PkgBlockNormalized {
    pub reason: String,
}
impl PkgBlockNormalized {
    pub fn from_dict_with_error_fn(
        block_dict: &Dict,
        pkg_idname: &str,
        error_fn: &mut dyn FnMut(String),
    ) -> Option<Self> {
        match block_dict.get("reason").and_then(Value::as_str) {
            Some(reason) => Some(Self {
                reason: reason.to_string(),
            }),
            None => {
                error_fn(format!("{pkg_idname}: missing key 'reason'"));
                None
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PkgAssetLibraryAuthNormalized {
    pub required: bool,
    pub auth_method: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PkgAssetLibraryNormalized {
    pub remote_url: String,
    pub auth: Option<PkgAssetLibraryAuthNormalized>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PkgManifestNormalized {
    pub name: String,
    pub tagline: String,
    pub version: String,
    pub pkg_type: String,
    pub maintainer: String,
    pub license: String,
    pub website: String,
    pub permissions: BTreeMap<String, String>,
    pub tags: Vec<String>,
    pub wheels: Vec<String>,
    pub archive_size: i64,
    pub archive_url: String,
    pub block: Option<PkgBlockNormalized>,
    pub asset_library: Option<PkgAssetLibraryNormalized>,
}

fn strip_maintainer_email(maintainer: &str) -> String {
    match maintainer.find('<') {
        Some(i) => maintainer[..i].trim_end().to_string(),
        None => maintainer.to_string(),
    }
}

impl PkgManifestNormalized {
    pub fn from_dict_with_error_fn(
        manifest: &Dict,
        pkg_idname: &str,
        pkg_block: Option<PkgBlockNormalized>,
        from_repo: bool,
        error_fn: &mut dyn FnMut(String),
    ) -> Option<Self> {
        let required = ["name", "tagline", "version", "type", "maintainer", "license"];
        for key in required {
            if !manifest.contains_key(key) {
                error_fn(format!("{pkg_idname}: missing key '{key}'"));
                return None;
            }
        }
        let get_str = |key: &str| manifest.get(key).and_then(Value::as_str);
        let mut fail = |msg: &str| -> Option<Self> {
            error_fn(format!("{pkg_idname}: {msg}"));
            None
        };
        let name = match get_str("name") {
            Some(s) if !s.is_empty() => s.to_string(),
            _ => return fail("\"name\" must be a non-empty string"),
        };
        let tagline = match get_str("tagline") {
            Some(s) => s.to_string(),
            None => return fail("\"tagline\" must be a string"),
        };
        let version = match get_str("version") {
            Some(s) if !s.is_empty() => s.to_string(),
            _ => return fail("\"version\" must be a non-empty string"),
        };
        let pkg_type = match get_str("type") {
            Some(s) if !s.is_empty() => s.to_string(),
            _ => return fail("\"type\" must be a non-empty string"),
        };
        let maintainer = match get_str("maintainer") {
            Some(s) if !s.is_empty() => strip_maintainer_email(s),
            _ => return fail("\"maintainer\" must be a non-empty string"),
        };
        let license_list: Vec<String> = match manifest.get("license") {
            Some(Value::List(items)) if !items.is_empty() => {
                let mut out = Vec::new();
                for item in items {
                    match item.as_str() {
                        Some(s) => out.push(s.to_string()),
                        None => {
                            return fail("\"license\" must be a non-empty list of strings")
                        }
                    }
                }
                out
            }
            _ => return fail("\"license\" must be a non-empty list of strings"),
        };
        let website = match manifest.get("website") {
            None => String::new(),
            Some(v) => match v.as_str() {
                Some(s) => s.to_string(),
                None => return fail("\"website\" must be a string"),
            },
        };
        // Old list format converts to a dict of "Undefined" reasons.
        let permissions: BTreeMap<String, String> = match manifest.get("permissions") {
            None => BTreeMap::new(),
            Some(Value::List(items)) => {
                let mut out = BTreeMap::new();
                for item in items {
                    match item.as_str() {
                        Some(s) => {
                            out.insert(s.to_string(), "Undefined".to_string());
                        }
                        None => return fail("\"permissions\" must be a table of strings"),
                    }
                }
                out
            }
            Some(Value::Map(map)) => {
                let mut out = BTreeMap::new();
                for (k, v) in map {
                    match v.as_str() {
                        Some(s) => {
                            out.insert(k.clone(), s.to_string());
                        }
                        None => return fail("\"permissions\" must be a table of strings"),
                    }
                }
                out
            }
            Some(_) => return fail("\"permissions\" must be a table of strings"),
        };
        let str_list = |key: &str| -> Option<Vec<String>> {
            match manifest.get(key) {
                None => Some(Vec::new()),
                Some(Value::List(items)) => {
                    let mut out = Vec::new();
                    for item in items {
                        out.push(item.as_str()?.to_string());
                    }
                    Some(out)
                }
                Some(_) => None,
            }
        };
        let tags = match str_list("tags") {
            Some(t) => t,
            None => return fail("\"tags\" must be a non-empty list of strings"),
        };
        let wheels = match str_list("wheels") {
            Some(w) => w,
            None => return fail("\"wheels\" must be a non-empty list of strings"),
        };
        let archive_size = match manifest.get("archive_size") {
            None => 0,
            Some(v) => match v.as_int() {
                Some(i) => i,
                None => return fail("\"archive_size\" must be an int"),
            },
        };
        let archive_url = match manifest.get("archive_url") {
            None => String::new(),
            Some(v) => match v.as_str() {
                Some(s) => s.to_string(),
                None => return fail("\"archive_url\" must be a string"),
            },
        };
        // Asset-library sub-table: local TOML only, type must match.
        let asset_library = if from_repo || pkg_type != "asset-library" {
            None
        } else {
            match manifest.get("asset_library") {
                None => None,
                Some(Value::Map(table)) => {
                    let remote_url = table
                        .get("remote_url")
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty());
                    let remote_url = match remote_url {
                        Some(s) => s.to_string(),
                        None => {
                            return fail(
                                "\"asset_library.remote_url\" must be a non-empty string",
                            )
                        }
                    };
                    let auth = match table.get("auth") {
                        None => None,
                        Some(Value::Map(auth_table)) => {
                            let required = auth_table.get("required").and_then(Value::as_bool);
                            let required = match required {
                                Some(b) => b,
                                None => {
                                    return fail(
                                        "\"asset_library.auth.required\" must be a boolean",
                                    )
                                }
                            };
                            let method = auth_table
                                .get("auth_method")
                                .and_then(Value::as_str)
                                .filter(|s| !s.is_empty());
                            let method = match method {
                                Some(s) => s.to_string(),
                                None => {
                                    return fail(
                                        "\"asset_library.auth.auth_method\" must be a non-empty string",
                                    )
                                }
                            };
                            Some(PkgAssetLibraryAuthNormalized {
                                required,
                                auth_method: method,
                            })
                        }
                        Some(_) => {
                            return fail("\"asset_library.auth\" must be a table")
                        }
                    };
                    Some(PkgAssetLibraryNormalized { remote_url, auth })
                }
                Some(_) => return fail("\"asset_library\" must be a table"),
            }
        };
        Some(Self {
            name,
            tagline,
            version,
            pkg_type,
            maintainer,
            license: license_info_to_text(&license_list),
            website,
            permissions,
            tags,
            wheels,
            archive_size,
            archive_url,
            block: pkg_block,
            asset_library,
        })
    }
}

pub fn repository_id_with_error_fn(
    item: &Dict,
    repo_directory: &str,
    error_fn: &mut dyn FnMut(String),
) -> Option<String> {
    match item.get("id") {
        None => {
            error_fn(format!("{repo_directory}: \"id\" missing"));
            None
        }
        Some(Value::Str(s)) if !s.is_empty() => Some(s.clone()),
        Some(Value::Str(_)) => {
            error_fn(format!("{repo_directory}: \"id\" missing"));
            None
        }
        Some(_) => {
            error_fn(format!("{repo_directory}: \"id\" must be a string"));
            None
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PkgManifestFilterParams {
    pub platform: String,
    pub blender_version: (u32, u32, u32),
    pub python_version: (u32, u32, u32),
}

fn parse_version(s: &str) -> Option<Vec<u32>> {
    s.split('.').map(|p| p.parse().ok()).collect()
}

fn version_cmp(a: &[u32], b: &[u32]) -> std::cmp::Ordering {
    for i in 0..a.len().max(b.len()) {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        if x != y {
            return x.cmp(&y);
        }
    }
    std::cmp::Ordering::Equal
}

/// Compatibility check (the `cli` filter, reimplemented): returns skip
/// reasons; empty means compatible.
pub fn pkg_manifest_params_skip_reasons(
    blender_version_min: &str,
    blender_version_max: &str,
    platforms: &[String],
    python_versions: &[String],
    this_platform: &str,
    this_blender_version: (u32, u32, u32),
    this_python_version: (u32, u32, u32),
) -> Vec<String> {
    let mut reasons = Vec::new();
    let blender = vec![
        this_blender_version.0,
        this_blender_version.1,
        this_blender_version.2,
    ];
    if !blender_version_min.is_empty() {
        if let Some(min) = parse_version(blender_version_min) {
            if version_cmp(&blender, &min) == std::cmp::Ordering::Less {
                reasons.push(format!(
                    "Blender version {} is older than the minimum {blender_version_min}",
                    version_arg(this_blender_version)
                ));
            }
        }
    }
    if !blender_version_max.is_empty() {
        if let Some(max) = parse_version(blender_version_max) {
            if version_cmp(&blender, &max) == std::cmp::Ordering::Greater {
                reasons.push(format!(
                    "Blender version {} is newer than the maximum {blender_version_max}",
                    version_arg(this_blender_version)
                ));
            }
        }
    }
    if !platforms.is_empty() && !platforms.iter().any(|p| p == this_platform) {
        reasons.push(format!("Platform {this_platform} is not supported"));
    }
    if !python_versions.is_empty() {
        let python = vec![
            this_python_version.0,
            this_python_version.1,
            this_python_version.2,
        ];
        let compatible = python_versions.iter().any(|v| {
            parse_version(v).is_some_and(|parsed| {
                version_cmp(&python[..parsed.len().min(3)], &parsed)
                    == std::cmp::Ordering::Equal
            })
        });
        if !compatible {
            reasons.push(format!(
                "Python version {} is not supported",
                version_arg(this_python_version)
            ));
        }
    }
    reasons
}

pub fn pkg_manifest_params_compatible_or_error(
    blender_version_min: &str,
    blender_version_max: &str,
    platforms: &[String],
    python_versions: &[String],
    this_platform: &str,
    this_blender_version: (u32, u32, u32),
    this_python_version: (u32, u32, u32),
) -> Option<String> {
    let reasons = pkg_manifest_params_skip_reasons(
        blender_version_min,
        blender_version_max,
        platforms,
        python_versions,
        this_platform,
        this_blender_version,
        this_python_version,
    );
    if reasons.is_empty() {
        None
    } else {
        Some(reasons.join("\n"))
    }
}

pub fn repository_filter_skip(
    item: &Dict,
    filter_params: &PkgManifestFilterParams,
) -> bool {
    let str_list = |key: &str| -> Vec<String> {
        item.get(key)
            .and_then(Value::as_list)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    };
    !pkg_manifest_params_skip_reasons(
        item.get("blender_version_min")
            .and_then(Value::as_str)
            .unwrap_or(""),
        item.get("blender_version_max")
            .and_then(Value::as_str)
            .unwrap_or(""),
        &str_list("platforms"),
        &str_list("python_versions"),
        &filter_params.platform,
        filter_params.blender_version,
        filter_params.python_version,
    )
    .is_empty()
}

pub fn repository_parse_blocklist(
    data: &[Value],
    repo_directory: &str,
    error_fn: &mut dyn FnMut(String),
) -> BTreeMap<String, PkgBlockNormalized> {
    let mut map = BTreeMap::new();
    for item in data {
        let Some(item) = item.as_map() else {
            error_fn("found a non-dict item in repository \"blocklist\"".into());
            continue;
        };
        let Some(pkg_idname) = repository_id_with_error_fn(item, repo_directory, error_fn)
        else {
            continue;
        };
        let value = PkgBlockNormalized::from_dict_with_error_fn(item, &pkg_idname, error_fn)
            .unwrap_or(PkgBlockNormalized {
                reason: "Unknown (parse error)".into(),
            });
        map.insert(pkg_idname, value);
    }
    map
}

pub fn repository_parse_data_filtered(
    data: &[Value],
    repo_directory: &str,
    filter_params: &PkgManifestFilterParams,
    pkg_block_map: &BTreeMap<String, PkgBlockNormalized>,
    error_fn: &mut dyn FnMut(String),
) -> BTreeMap<String, PkgManifestNormalized> {
    let mut map = BTreeMap::new();
    for item in data {
        let Some(item) = item.as_map() else {
            error_fn("found a non-dict item in repository \"data\"".into());
            continue;
        };
        let Some(pkg_idname) = repository_id_with_error_fn(item, repo_directory, error_fn)
        else {
            continue;
        };
        if repository_filter_skip(item, filter_params) {
            continue;
        }
        if let Some(value) = PkgManifestNormalized::from_dict_with_error_fn(
            item,
            &pkg_idname,
            pkg_block_map.get(&pkg_idname).cloned(),
            true,
            error_fn,
        ) {
            map.insert(pkg_idname, value);
        }
    }
    map
}

// --- Repo data sources / cache ----------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepoRemoteData {
    pub version: String,
    pub pkg_manifest_map: BTreeMap<String, PkgManifestNormalized>,
}

/// Cache-validity state machine shared by JSON and TOML-files sources;
/// loading itself is injected (parsing omitted).
#[derive(Clone, Debug, Default)]
pub struct RepoDataSourceCache {
    pub data: Option<RepoRemoteData>,
    pub assetlib_auth_method: String,
}

impl RepoDataSourceCache {
    pub fn new() -> Self {
        Self {
            data: None,
            assetlib_auth_method: ASSETLIB_AUTH_METHOD_DEFAULT.into(),
        }
    }
    pub fn cache_clear(&mut self) {
        self.data = None;
    }
    /// `exists`/`cache_is_valid`/`load` stand in for the ABC methods.
    pub fn data(
        &mut self,
        exists: bool,
        cache_validate: bool,
        cache_is_valid: bool,
        force: bool,
        load: &mut dyn FnMut() -> Option<RepoRemoteData>,
    ) -> Option<&RepoRemoteData> {
        if !exists {
            self.cache_clear();
            return None;
        }
        if force || (cache_validate && !cache_is_valid) {
            self.cache_clear();
        }
        if self.data.is_none() {
            self.data = load();
        }
        self.data.as_ref()
    }
}

/// Parse a remote `index.json` dict into remote data + auth method.
pub fn repo_remote_data_from_json_dict(
    data_dict: &Dict,
    repo_directory: &str,
    filter_params: &PkgManifestFilterParams,
    error_fn: &mut dyn FnMut(String),
) -> (RepoRemoteData, String) {
    let empty: Vec<Value> = Vec::new();
    let blocklist = data_dict
        .get("blocklist")
        .and_then(Value::as_list)
        .unwrap_or(&empty);
    let pkg_block_map = repository_parse_blocklist(blocklist, repo_directory, error_fn);
    let data = data_dict
        .get("data")
        .and_then(Value::as_list)
        .unwrap_or(&empty);
    let pkg_manifest_map =
        repository_parse_data_filtered(data, repo_directory, filter_params, &pkg_block_map, error_fn);
    let version = data_dict
        .get("version")
        .and_then(Value::as_str)
        .unwrap_or("v1")
        .to_string();
    let auth = data_dict
        .get("assetlib_auth_method")
        .and_then(Value::as_str)
        .unwrap_or(ASSETLIB_AUTH_METHOD_DEFAULT);
    let auth = if ASSETLIB_AUTH_METHOD_VALID.contains(&auth) {
        auth.to_string()
    } else {
        error_fn(format!(
            "Remote repository data must have \"assetlib_auth_method\" set to one of ({}), found {auth:?}, using \"{ASSETLIB_AUTH_METHOD_DEFAULT}\"",
            ASSETLIB_AUTH_METHOD_VALID.join(", ")
        ));
        ASSETLIB_AUTH_METHOD_DEFAULT.to_string()
    };
    (
        RepoRemoteData {
            version,
            pkg_manifest_map,
        },
        auth,
    )
}

/// mtimes of each package manifest, for TOML-source cache validation.
pub fn mtime_for_each_package_create(
    directory: &Path,
    error_fn: &mut dyn FnMut(String),
) -> BTreeMap<String, i64> {
    let mut map = BTreeMap::new();
    for entry in repository_iter_package_dirs(directory, false, error_fn) {
        let dirname = entry
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let filepath = entry.join(PKG_MANIFEST_FILENAME_TOML);
        map.insert(
            dirname,
            file_mtime_or_none_with_error_fn(&filepath, error_fn).unwrap_or(0),
        );
    }
    map
}

pub fn mtime_for_each_package_changed(
    directory: &Path,
    mtime_for_each_package: &BTreeMap<String, i64>,
    error_fn: &mut dyn FnMut(String),
) -> bool {
    let current = mtime_for_each_package_create(directory, error_fn);
    &current != mtime_for_each_package
}

#[derive(Clone, Debug)]
pub struct RepoCacheEntry {
    pub directory: String,
    pub remote_url: String,
    pub pkg_manifest_local: Option<BTreeMap<String, PkgManifestNormalized>>,
    pub pkg_manifest_remote: Option<BTreeMap<String, PkgManifestNormalized>>,
    pub remote_warning_shown: bool,
}

impl RepoCacheEntry {
    pub fn new(directory: &str, remote_url: &str) -> Self {
        Self {
            directory: directory.to_string(),
            remote_url: remote_url.to_string(),
            pkg_manifest_local: None,
            pkg_manifest_remote: None,
            remote_warning_shown: false,
        }
    }
    pub fn force_local_refresh(&mut self) {
        self.pkg_manifest_local = None;
    }
    /// Accept loaded remote data; warn once when a remote repo has none.
    pub fn apply_remote_data(
        &mut self,
        data: Option<RepoRemoteData>,
        ignore_missing: bool,
    ) -> Option<String> {
        self.pkg_manifest_remote = data.map(|d| d.pkg_manifest_map);
        if self.pkg_manifest_remote.is_none()
            && !ignore_missing
            && !self.remote_url.is_empty()
            && !self.remote_warning_shown
        {
            self.remote_warning_shown = true;
            return Some(format!(
                "Repository data: {} not found, sync required!",
                self.directory
            ));
        }
        None
    }
    /// Build the local manifest map from parsed TOML dicts keyed by
    /// directory name, applying the id/directory consistency rules.
    pub fn apply_local_manifests(
        &mut self,
        manifests_by_dirname: &BTreeMap<String, Dict>,
        error_fn: &mut dyn FnMut(String),
    ) {
        let has_remote = !self.remote_url.is_empty();
        let mut local = BTreeMap::new();
        for (dirname, item_local) in manifests_by_dirname {
            let Some(mut pkg_idname) =
                repository_id_with_error_fn(item_local, &self.directory, error_fn)
            else {
                continue;
            };
            if has_remote {
                if pkg_idname != *dirname {
                    continue;
                }
            } else {
                pkg_idname = dirname.clone();
            }
            if let Some(value) = PkgManifestNormalized::from_dict_with_error_fn(
                item_local,
                &pkg_idname,
                None,
                false,
                error_fn,
            ) {
                local.insert(pkg_idname, value);
            }
        }
        self.pkg_manifest_local = Some(local);
    }
}

#[derive(Clone, Debug)]
pub struct RepoCacheStore {
    pub repos: Vec<RepoCacheEntry>,
    pub filter_params: PkgManifestFilterParams,
    is_init: bool,
    asset_libraries_dirty: bool,
}

impl RepoCacheStore {
    pub fn new(
        platform: &str,
        blender_version: (u32, u32, u32),
        python_version: (u32, u32, u32),
    ) -> Self {
        Self {
            repos: Vec::new(),
            filter_params: PkgManifestFilterParams {
                platform: platform.to_string(),
                blender_version,
                python_version,
            },
            is_init: false,
            asset_libraries_dirty: true,
        }
    }
    pub fn is_init(&self) -> bool {
        self.is_init
    }
    pub fn is_asset_libraries_dirty(&self) -> bool {
        self.asset_libraries_dirty
    }
    pub fn asset_libraries_dirty_clear(&mut self) {
        self.asset_libraries_dirty = false;
    }
    /// Reuse entries whose (directory, remote_url) is unchanged.
    pub fn refresh_from_repos(&mut self, repos: &[(String, String)], force: bool) {
        let mut prev: HashMap<(String, String), RepoCacheEntry> = HashMap::new();
        if !force {
            for entry in self.repos.drain(..) {
                prev.insert(
                    (entry.directory.clone(), entry.remote_url.clone()),
                    entry,
                );
            }
        } else {
            self.repos.clear();
        }
        self.repos = repos
            .iter()
            .map(|(directory, remote_url)| {
                prev.remove(&(directory.clone(), remote_url.clone()))
                    .unwrap_or_else(|| RepoCacheEntry::new(directory, remote_url))
            })
            .collect();
        self.is_init = true;
        self.asset_libraries_dirty = true;
    }
    pub fn entry_mut(&mut self, directory: &str) -> Result<&mut RepoCacheEntry, String> {
        self.repos
            .iter_mut()
            .find(|e| e.directory == directory)
            .ok_or_else(|| format!("Directory {directory} not a known repo"))
    }
    pub fn refresh_local_from_directory(
        &mut self,
        directory: &str,
    ) -> Result<(), String> {
        self.entry_mut(directory)?.force_local_refresh();
        self.asset_libraries_dirty = true;
        Ok(())
    }
    /// Remote manifests per repo; local-only repos yield `None`.
    pub fn pkg_manifest_from_remote_ensure(
        &self,
        directory_subset: Option<&HashSet<String>>,
    ) -> Vec<Option<BTreeMap<String, PkgManifestNormalized>>> {
        self.repos
            .iter()
            .filter(|e| directory_subset.is_none_or(|s| s.contains(&e.directory)))
            .map(|e| {
                if e.remote_url.is_empty() {
                    None
                } else {
                    e.pkg_manifest_remote.clone()
                }
            })
            .collect()
    }
    pub fn pkg_manifest_from_local_ensure(
        &mut self,
        check_files: bool,
        directory_subset: Option<&HashSet<String>>,
    ) -> Vec<Option<BTreeMap<String, PkgManifestNormalized>>> {
        let mut result = Vec::new();
        for entry in &mut self.repos {
            if directory_subset.is_some_and(|s| !s.contains(&entry.directory)) {
                continue;
            }
            if check_files {
                entry.force_local_refresh();
            }
            result.push(entry.pkg_manifest_local.clone());
        }
        result
    }
    pub fn clear(&mut self) {
        self.repos.clear();
        self.is_init = false;
        self.asset_libraries_dirty = true;
    }
}

// --- Repo lock ---------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct RepoLock {
    repo_directories: Vec<String>,
    repo_lock_files: Vec<(String, PathBuf)>,
    cookie: String,
    held: bool,
}

impl RepoLock {
    pub fn new(repo_directories: Vec<String>, cookie: &str) -> Self {
        assert!(cookie.len() <= REPO_LOCK_SIZE_LIMIT, "Unreachable");
        Self {
            repo_directories,
            repo_lock_files: Vec::new(),
            cookie: cookie.to_string(),
            held: false,
        }
    }

    fn is_locked_with_stale_cookie_removal(
        local_lock_file: &Path,
        cookie: &str,
    ) -> Option<String> {
        if local_lock_file.exists() {
            let data = match std::fs::read_to_string(local_lock_file) {
                Ok(d) => d.chars().take(REPO_LOCK_SIZE_LIMIT).collect::<String>(),
                Err(ex) => return Some(format!("lock file could not be read ({ex})")),
            };
            if Path::new(&data).exists() {
                if data == cookie {
                    return Some("lock is already held by this session".into());
                }
                return Some(format!("lock is held by other session \"{data}\""));
            }
            if let Err(ex) = std::fs::remove_file(local_lock_file) {
                return Some(format!("lock file could not be removed ({ex})"));
            }
        }
        None
    }

    /// Directory -> None (locked) or error message.
    pub fn acquire(&mut self) -> Result<BTreeMap<String, Option<String>>, String> {
        if self.held {
            return Err("acquire(): called with an existing lock!".into());
        }
        if !Path::new(&self.cookie).exists() {
            return Err("acquire(): cookie doesn't exist! (when it should)".into());
        }
        let mut result: BTreeMap<String, Option<String>> = self
            .repo_directories
            .iter()
            .map(|d| (d.clone(), None))
            .collect();
        for directory in self.repo_directories.clone() {
            let local_private_dir = Path::new(&directory).join(REPO_LOCAL_PRIVATE_DIR);
            if !local_private_dir.is_dir() {
                if let Err(ex) = std::fs::create_dir_all(&local_private_dir) {
                    result.insert(
                        directory,
                        Some(format!("lock directory could not be created ({ex})")),
                    );
                    continue;
                }
            }
            let local_lock_file = local_private_dir.join(REPO_LOCAL_PRIVATE_LOCK);
            if let Some(lock_msg) =
                Self::is_locked_with_stale_cookie_removal(&local_lock_file, &self.cookie)
            {
                result.insert(directory, Some(format!("lock exists ({lock_msg})")));
                continue;
            }
            if let Err(ex) = std::fs::write(&local_lock_file, &self.cookie) {
                result.insert(
                    directory,
                    Some(format!("lock could not be created ({ex})")),
                );
                let _ = std::fs::remove_file(&local_lock_file);
                continue;
            }
            self.repo_lock_files.push((directory, local_lock_file));
        }
        self.held = true;
        Ok(result)
    }

    pub fn release(&mut self) -> Result<BTreeMap<String, Option<String>>, String> {
        if !self.held {
            return Err("release(): called without a lock!".into());
        }
        let mut result: BTreeMap<String, Option<String>> = self
            .repo_directories
            .iter()
            .map(|d| (d.clone(), None))
            .collect();
        for (directory, local_lock_file) in std::mem::take(&mut self.repo_lock_files) {
            if !local_lock_file.exists() {
                result.insert(
                    directory,
                    Some("release(): lock missing when expected, continuing.".into()),
                );
                continue;
            }
            let data = match std::fs::read_to_string(&local_lock_file) {
                Ok(d) => d.chars().take(REPO_LOCK_SIZE_LIMIT).collect::<String>(),
                Err(ex) => {
                    result.insert(
                        directory,
                        Some(format!("release(): lock file could not be read ({ex})")),
                    );
                    continue;
                }
            };
            if data != self.cookie {
                result.insert(
                    directory,
                    Some(format!(
                        "release(): lock was unexpectedly stolen by another program ({data})"
                    )),
                );
                continue;
            }
            if let Err(ex) = std::fs::remove_file(&local_lock_file) {
                result.insert(
                    directory,
                    Some(format!("release(): failed to remove file ({ex})")),
                );
            }
        }
        self.held = false;
        Ok(result)
    }
}

/// RAII wrapper: acquire on construction, release on drop.
pub struct RepoLockContext {
    lock: RepoLock,
    pub acquire_result: BTreeMap<String, Option<String>>,
}
impl RepoLockContext {
    pub fn new(repo_directories: Vec<String>, cookie: &str) -> Result<Self, String> {
        let mut lock = RepoLock::new(repo_directories, cookie);
        let acquire_result = lock.acquire()?;
        Ok(Self {
            lock,
            acquire_result,
        })
    }
}
impl Drop for RepoLockContext {
    fn drop(&mut self) {
        let _ = self.lock.release();
    }
}

/// `(cookie_is_ours, cookie_mtime, cookie_error)`, or None if unlocked.
pub fn repo_lock_directory_query(
    directory: &Path,
    cookie: &str,
) -> Option<(bool, f64, String)> {
    let local_lock_file = directory
        .join(REPO_LOCAL_PRIVATE_DIR)
        .join(REPO_LOCAL_PRIVATE_LOCK);
    let metadata = match std::fs::metadata(&local_lock_file) {
        Ok(md) => md,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(ex) => {
            return Some((false, 0.0, format!("lock file could not stat: {ex}")));
        }
    };
    let mtime = metadata
        .modified()
        .ok()
        .and_then(|m| m.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);
    match std::fs::read_to_string(&local_lock_file) {
        Ok(data) => {
            let data: String = data.chars().take(REPO_LOCK_SIZE_LIMIT).collect();
            Some((cookie == data, mtime, String::new()))
        }
        Err(ex) => Some((false, mtime, format!("lock file could not be read: {ex}"))),
    }
}

pub fn repo_lock_directory_force_unlock(directory: &Path) -> Option<String> {
    let local_lock_file = directory
        .join(REPO_LOCAL_PRIVATE_DIR)
        .join(REPO_LOCAL_PRIVATE_LOCK);
    std::fs::remove_file(local_lock_file)
        .err()
        .map(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_query_roundtrip() {
        let url = url_append_query_for_blender(
            "https://example.com/index.json?foo=bar",
            "linux-x64",
            (4, 2, 0),
            (3, 11, 0),
        );
        assert!(url.contains("platform=linux-x64"));
        assert!(url.contains("foo=bar"));
        assert_eq!(
            url_append_query_for_blender("file:///tmp/x", "p", (1, 0, 0), (3, 0, 0)),
            "file:///tmp/x"
        );
        let (stripped, known) =
            url_parse_for_blender("https://example.com/a/b?repository=./repo&x=1");
        assert_eq!(stripped, "https://example.com/a/b");
        assert_eq!(known["repository"], "https://example.com/a/repo");
    }

    #[test]
    fn seconds_text() {
        assert_eq!(seconds_as_human_readable_text(3661.0, 2), "1 hour, 1 minute");
        assert_eq!(seconds_as_human_readable_text(0.5, 1), "0.50 seconds");
    }

    #[test]
    fn manifest_normalization() {
        let mut dict = Dict::new();
        for (k, v) in [
            ("name", "Foo"),
            ("tagline", "Does foo"),
            ("version", "1.0.0"),
            ("type", "add-on"),
            ("maintainer", "Jane <jane@example.com>"),
        ] {
            dict.insert(k.into(), Value::Str(v.into()));
        }
        dict.insert(
            "license".into(),
            Value::List(vec![Value::Str("SPDX:GPL-3.0-or-later".into())]),
        );
        dict.insert(
            "permissions".into(),
            Value::List(vec![Value::Str("network".into())]),
        );
        let mut errors = Vec::new();
        let manifest = PkgManifestNormalized::from_dict_with_error_fn(
            &dict,
            "foo",
            None,
            true,
            &mut |e| errors.push(e),
        )
        .unwrap();
        assert_eq!(manifest.maintainer, "Jane");
        assert_eq!(manifest.license, "GNU General Public License v3.0 or later");
        assert_eq!(manifest.permissions["network"], "Undefined");
        assert!(errors.is_empty());
    }

    #[test]
    fn command_batch_status() {
        let item = CommandBatchItem::new(vec![
            vec![("STATUS".into(), "working".into())],
            vec![("DONE".into(), "".into())],
        ]);
        let mut batch = CommandBatch::new("Sync", vec![item], 1);
        let first = batch.exec_non_blocking(false);
        assert!(!first.all_complete);
        let second = batch.exec_non_blocking(false);
        assert!(second.all_complete);
        assert_eq!(
            batch.calc_status_data().flag,
            1 << STATUS_COMPLETE
        );
    }

    #[test]
    fn wheel_tags() {
        assert!(python_versions_from_wheel_python_tag("cp311")
            .unwrap()
            .contains(&vec![3, 11]));
        assert!(python_versions_from_wheel_python_tag("bogus").is_err());
    }

    #[test]
    fn compat_reasons() {
        assert!(pkg_manifest_params_compatible_or_error(
            "5.0.0",
            "",
            &[],
            &[],
            "linux-x64",
            (4, 2, 0),
            (3, 11, 0),
        )
        .is_some());
        assert!(pkg_manifest_params_compatible_or_error(
            "4.0.0",
            "",
            &["linux-x64".into()],
            &["3.11".into()],
            "linux-x64",
            (4, 2, 0),
            (3, 11, 0),
        )
        .is_none());
    }
}
