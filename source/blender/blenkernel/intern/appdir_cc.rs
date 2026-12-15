//! Rust port of upstream Blender `source/blender/blenkernel/intern/appdir.cc`.
//!
//! Upstream commit: 7d892b4e. Application directory resolution: folder-id
//! lookup with the upstream search order (environment override, user area,
//! system area, local/portable area next to the executable), user-folder
//! creation, resource paths with version, program path discovery via
//! `argv[0]`/PATH search, Python search, app-template directories, and the
//! session temp directory lifecycle (create `blender_XXXXXX`, purge only
//! when Blender created it).
//!
//! Omissions (written-partial): GHOST system-path queries are approximated
//! with the conventional Linux layout (`$XDG_CONFIG_HOME`/`~/.config/blender`,
//! `/usr/share/blender`, XDG caches/documents); Windows/macOS special
//! folders, binreloc, `PATHEXT`/8.3 handling and the Python-module build
//! variant are not ported. Paths are `PathBuf` instead of fixed buffers.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/appdir.cc";
pub const ORIGINAL_LINES: u32 = 1257;
pub const STATUS: &str = "written-partial";

use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const BLENDER_DATAFILES: i32 = 2;
pub const BLENDER_USER_CONFIG: i32 = 31;
pub const BLENDER_USER_DATAFILES: i32 = 32;
pub const BLENDER_USER_SCRIPTS: i32 = 33;
pub const BLENDER_USER_EXTENSIONS: i32 = 34;
pub const BLENDER_SYSTEM_DATAFILES: i32 = 52;
pub const BLENDER_SYSTEM_SCRIPTS: i32 = 53;
pub const BLENDER_SYSTEM_EXTENSIONS: i32 = 54;
pub const BLENDER_SYSTEM_PYTHON: i32 = 55;

pub const BLENDER_RESOURCE_PATH_USER: i32 = 0;
pub const BLENDER_RESOURCE_PATH_LOCAL: i32 = 1;
pub const BLENDER_RESOURCE_PATH_SYSTEM: i32 = 2;
pub const BLENDER_RESOURCE_PATH_SYSTEM_LIBS: i32 = 3;

pub const BLENDER_USERPREF_FILE: &str = "userpref.blend";
/// Assumed current version when callers do not pass one (upstream
/// `BLENDER_VERSION`, e.g. 405 for 4.5).
pub const BLENDER_VERSION: i32 = 405;

#[derive(Default)]
struct AppDirState {
    program_filepath: PathBuf,
    program_dirname: PathBuf,
    temp_dirname_base: PathBuf,
    temp_dirname_session: PathBuf,
    temp_session_can_be_deleted: bool,
    initialized: bool,
}

static STATE: Mutex<AppDirState> = Mutex::new(AppDirState {
    program_filepath: PathBuf::new(),
    program_dirname: PathBuf::new(),
    temp_dirname_base: PathBuf::new(),
    temp_dirname_session: PathBuf::new(),
    temp_session_can_be_deleted: false,
    initialized: false,
});

pub fn bke_appdir_init() {
    STATE.lock().unwrap().initialized = true;
}
pub fn bke_appdir_exit() {
    STATE.lock().unwrap().initialized = false;
}

/// Upstream `blender_version_decimal`: 405 -> "4.5", 400 -> "4.0".
pub fn blender_version_decimal(version: i32) -> String {
    debug_assert!(version < 1000);
    format!("{}.{}", version / 100, version % 100)
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from).filter(|p| !p.as_os_str().is_empty())
}

pub fn bke_appdir_folder_default() -> Option<PathBuf> {
    home_dir()
}
pub fn bke_appdir_folder_root() -> PathBuf {
    PathBuf::from("/")
}
pub fn bke_appdir_folder_default_or_root() -> PathBuf {
    bke_appdir_folder_default().unwrap_or_else(bke_appdir_folder_root)
}

pub fn bke_appdir_folder_documents() -> Option<PathBuf> {
    if let Some(xdg) = std::env::var_os("XDG_DOCUMENTS_DIR") {
        let path = PathBuf::from(xdg);
        if path.is_dir() {
            return Some(path);
        }
    }
    let home = home_dir()?;
    if !home.is_dir() {
        return None;
    }
    let docs = home.join("Documents");
    docs.is_dir().then_some(docs)
}

pub fn bke_appdir_folder_caches() -> PathBuf {
    let root = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .or_else(|| home_dir().map(|h| h.join(".cache")));
    match root {
        Some(root) => root.join("blender"),
        None => bke_tempdir_session().join(".cache"),
    }
}

pub fn bke_appdir_font_folder_default() -> Option<PathBuf> {
    let dir = PathBuf::from("/usr/share/fonts");
    dir.exists().then_some(dir)
}

// ---- internal path helpers -------------------------------------------------

fn test_path(check_is_dir: bool, base: &Path, folder: Option<&str>, subfolder: Option<&str>) -> Option<PathBuf> {
    let mut path = base.to_path_buf();
    if let Some(folder) = folder {
        path.push(folder);
    }
    if let Some(subfolder) = subfolder {
        path.push(subfolder);
    }
    if !check_is_dir || path.is_dir() {
        Some(path)
    } else {
        None
    }
}

fn test_env_path(envvar: &str, check_is_dir: bool) -> Option<PathBuf> {
    let value = std::env::var_os(envvar)?;
    if value.is_empty() {
        return None;
    }
    let path = PathBuf::from(value);
    if !check_is_dir || path.is_dir() {
        Some(path)
    } else {
        None
    }
}

fn program_dirname() -> PathBuf {
    STATE.lock().unwrap().program_dirname.clone()
}

fn get_path_local_ex(folder: Option<&str>, subfolder: Option<&str>, version: i32, check_is_dir: bool) -> Option<PathBuf> {
    let relfolder: Option<PathBuf> = folder.map(|f| {
        let mut p = PathBuf::from(f);
        if let Some(s) = subfolder {
            p.push(s);
        }
        p
    });
    let base = program_dirname();
    if version != 0 {
        let versioned = base.join(blender_version_decimal(version));
        match &relfolder {
            Some(rel) => test_path(check_is_dir, &versioned, Some(&rel.to_string_lossy()), None),
            None => test_path(check_is_dir, &versioned, None, None),
        }
    } else {
        match &relfolder {
            Some(rel) => test_path(check_is_dir, &base, Some(&rel.to_string_lossy()), None),
            None => test_path(check_is_dir, &base, None, None),
        }
    }
}

fn get_path_local(folder: Option<&str>, subfolder: Option<&str>) -> Option<PathBuf> {
    get_path_local_ex(folder, subfolder, BLENDER_VERSION, true)
}

fn get_path_environment_ex(subfolder: Option<&str>, envvar: &str, check_is_dir: bool) -> Option<PathBuf> {
    let base = test_env_path(envvar, check_is_dir)?;
    test_path(check_is_dir, &base, subfolder, None)
}

fn get_path_environment(subfolder: Option<&str>, envvar: &str) -> Option<PathBuf> {
    get_path_environment_ex(subfolder, envvar, true)
}

fn get_path_environment_multiple(subfolder: Option<&str>, envvar: &str, check_is_dir: bool) -> Vec<PathBuf> {
    let Some(value) = std::env::var_os(envvar) else { return Vec::new() };
    std::env::split_paths(&value)
        .filter(|p| !p.as_os_str().is_empty())
        .filter_map(|base| test_path(check_is_dir, &base, subfolder, None))
        .collect()
}

/// GHOST `getUserDir` approximation: `$XDG_CONFIG_HOME/blender/<version>`
/// or `~/.config/blender/<version>`.
fn ghost_user_dir(version: i32) -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .or_else(|| home_dir().map(|h| h.join(".config")))?;
    Some(config.join("blender").join(blender_version_decimal(version)))
}

/// GHOST `getSystemDir` approximation.
fn ghost_system_dir(version: i32) -> Option<PathBuf> {
    Some(PathBuf::from("/usr/share/blender").join(blender_version_decimal(version)))
}

fn get_path_user_ex(folder: Option<&str>, subfolder: Option<&str>, version: i32, check_is_dir: bool) -> Option<PathBuf> {
    let user_path = test_env_path("BLENDER_USER_RESOURCES", check_is_dir)
        .or_else(|| get_path_local_ex(Some("portable"), None, 0, true))
        .or_else(|| ghost_user_dir(version))?;
    test_path(check_is_dir, &user_path, folder, subfolder)
}

fn get_path_user(folder: Option<&str>, subfolder: Option<&str>) -> Option<PathBuf> {
    get_path_user_ex(folder, subfolder, BLENDER_VERSION, true)
}

fn get_path_system_ex(folder: Option<&str>, subfolder: Option<&str>, version: i32, check_is_dir: bool) -> Option<PathBuf> {
    let system_path = test_env_path("BLENDER_SYSTEM_RESOURCES", check_is_dir)
        .or_else(|| ghost_system_dir(version))?;
    test_path(check_is_dir, &system_path, folder, subfolder)
}

fn get_path_system(folder: Option<&str>, subfolder: Option<&str>) -> Option<PathBuf> {
    get_path_system_ex(folder, subfolder, BLENDER_VERSION, true)
}

fn get_path_system_libs_ex(folder: Option<&str>, subfolder: Option<&str>, version: i32, check_is_dir: bool) -> Option<PathBuf> {
    // FHS lib tree; bundled-library platforms return None upstream.
    let base = PathBuf::from("/usr/lib/blender").join(blender_version_decimal(version));
    test_path(check_is_dir, &base, folder, subfolder)
}

// ---- folder-id API ----------------------------------------------------------

pub fn bke_appdir_folder_id_ex(folder_id: i32, subfolder: Option<&str>) -> Option<PathBuf> {
    match folder_id {
        BLENDER_DATAFILES => get_path_environment(subfolder, "BLENDER_USER_DATAFILES")
            .or_else(|| get_path_user(Some("datafiles"), subfolder))
            .or_else(|| get_path_environment(subfolder, "BLENDER_SYSTEM_DATAFILES"))
            .or_else(|| get_path_system(Some("datafiles"), subfolder))
            .or_else(|| get_path_local(Some("datafiles"), subfolder)),
        BLENDER_USER_DATAFILES => get_path_environment(subfolder, "BLENDER_USER_DATAFILES")
            .or_else(|| get_path_user(Some("datafiles"), subfolder)),
        BLENDER_SYSTEM_DATAFILES => get_path_environment(subfolder, "BLENDER_SYSTEM_DATAFILES")
            .or_else(|| get_path_system(Some("datafiles"), subfolder))
            .or_else(|| get_path_local(Some("datafiles"), subfolder)),
        BLENDER_USER_CONFIG => get_path_environment(subfolder, "BLENDER_USER_CONFIG")
            .or_else(|| get_path_user(Some("config"), subfolder)),
        BLENDER_USER_SCRIPTS => get_path_environment(subfolder, "BLENDER_USER_SCRIPTS")
            .or_else(|| get_path_user(Some("scripts"), subfolder)),
        BLENDER_SYSTEM_SCRIPTS => get_path_system(Some("scripts"), subfolder)
            .or_else(|| get_path_local(Some("scripts"), subfolder)),
        BLENDER_USER_EXTENSIONS => get_path_environment(subfolder, "BLENDER_USER_EXTENSIONS")
            .or_else(|| get_path_user(Some("extensions"), subfolder)),
        BLENDER_SYSTEM_EXTENSIONS => get_path_environment(subfolder, "BLENDER_SYSTEM_EXTENSIONS")
            .or_else(|| get_path_system(Some("extensions"), subfolder))
            .or_else(|| get_path_local(Some("extensions"), subfolder)),
        BLENDER_SYSTEM_PYTHON => get_path_environment(subfolder, "BLENDER_SYSTEM_PYTHON")
            .or_else(|| get_path_system(Some("python"), subfolder))
            .or_else(|| get_path_local(Some("python"), subfolder)),
        _ => None,
    }
}

pub fn bke_appdir_folder_id(folder_id: i32, subfolder: Option<&str>) -> Option<PathBuf> {
    bke_appdir_folder_id_ex(folder_id, subfolder)
}

pub fn bke_appdir_folder_id_user_notest(folder_id: i32, subfolder: Option<&str>) -> Option<PathBuf> {
    let (envvar, folder) = match folder_id {
        BLENDER_USER_DATAFILES => ("BLENDER_USER_DATAFILES", "datafiles"),
        BLENDER_USER_CONFIG => ("BLENDER_USER_CONFIG", "config"),
        BLENDER_USER_SCRIPTS => ("BLENDER_USER_SCRIPTS", "scripts"),
        BLENDER_USER_EXTENSIONS => ("BLENDER_USER_EXTENSIONS", "extensions"),
        _ => return None,
    };
    get_path_environment_ex(subfolder, envvar, false)
        .or_else(|| get_path_user_ex(Some(folder), subfolder, BLENDER_VERSION, false))
        .filter(|p| !p.as_os_str().is_empty())
}

pub fn bke_appdir_folder_id_create(folder_id: i32, subfolder: Option<&str>) -> Option<PathBuf> {
    if !matches!(
        folder_id,
        BLENDER_USER_DATAFILES | BLENDER_USER_CONFIG | BLENDER_USER_SCRIPTS | BLENDER_USER_EXTENSIONS
    ) {
        return None;
    }
    if let Some(path) = bke_appdir_folder_id(folder_id, subfolder) {
        return Some(path);
    }
    let path = bke_appdir_folder_id_user_notest(folder_id, subfolder)?;
    let _ = std::fs::create_dir_all(&path);
    Some(path)
}

pub fn bke_appdir_resource_path_id_with_version(folder_id: i32, check_is_dir: bool, version: i32) -> Option<PathBuf> {
    match folder_id {
        BLENDER_RESOURCE_PATH_USER => get_path_user_ex(None, None, version, check_is_dir),
        BLENDER_RESOURCE_PATH_LOCAL => get_path_local_ex(None, None, version, check_is_dir),
        BLENDER_RESOURCE_PATH_SYSTEM => get_path_system_ex(None, None, version, check_is_dir),
        BLENDER_RESOURCE_PATH_SYSTEM_LIBS => get_path_system_libs_ex(None, None, version, check_is_dir),
        _ => None,
    }
}

pub fn bke_appdir_resource_path_id(folder_id: i32, check_is_dir: bool) -> Option<PathBuf> {
    bke_appdir_resource_path_id_with_version(folder_id, check_is_dir, BLENDER_VERSION)
}

// ---- program path -----------------------------------------------------------

fn normalize_path(path: &Path) -> PathBuf {
    // Lexical removal of `.` and resolvable `..` components.
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn program_search(name: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Upstream `where_am_i` (Unix path): relative-with-dot made absolute from
/// cwd, slash-containing names taken as-is, bare names searched on PATH.
pub fn where_am_i(program_name: &str) -> PathBuf {
    if program_name.is_empty() {
        return PathBuf::new();
    }
    let resolved = if program_name.starts_with('.') {
        let cwd = std::env::current_dir().unwrap_or_default();
        cwd.join(program_name)
    } else if program_name.contains('/') {
        PathBuf::from(program_name)
    } else {
        program_search(program_name).unwrap_or_else(|| PathBuf::from(program_name))
    };
    normalize_path(&resolved)
}

pub fn bke_appdir_program_path_init(argv0: &str) {
    let filepath = where_am_i(argv0);
    let dirname = filepath.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut state = STATE.lock().unwrap();
    state.program_filepath = filepath;
    state.program_dirname = dirname;
}

pub fn bke_appdir_program_path() -> PathBuf {
    STATE.lock().unwrap().program_filepath.clone()
}
pub fn bke_appdir_program_dir() -> PathBuf {
    STATE.lock().unwrap().program_dirname.clone()
}

pub fn bke_appdir_program_python_search(version_major: i32, version_minor: i32) -> Option<PathBuf> {
    let names = [format!("python{version_major}.{version_minor}"), "python".to_string()];
    if let Some(bin_dir) = bke_appdir_folder_id(BLENDER_SYSTEM_PYTHON, Some("bin")) {
        for name in &names {
            let candidate = bin_dir.join(name);
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    for name in &names {
        if let Some(found) = program_search(name) {
            return Some(found);
        }
    }
    None
}

// ---- app templates ----------------------------------------------------------

fn appdir_app_template_directories() -> Vec<PathBuf> {
    let mut directories = Vec::new();
    if let Some(dir) = bke_appdir_folder_id_ex(BLENDER_USER_SCRIPTS, Some("startup/bl_app_templates_user")) {
        directories.push(dir);
    }
    directories.extend(get_path_environment_multiple(
        Some("startup/bl_app_templates_system"),
        "BLENDER_SYSTEM_SCRIPTS",
        true,
    ));
    if let Some(dir) = bke_appdir_folder_id_ex(BLENDER_SYSTEM_SCRIPTS, Some("startup/bl_app_templates_system")) {
        directories.push(dir);
    }
    directories
}

pub fn bke_appdir_app_template_any() -> bool {
    !appdir_app_template_directories().is_empty()
}

pub fn bke_appdir_app_template_id_search(app_template: &str) -> Option<PathBuf> {
    for directory in appdir_app_template_directories() {
        let candidate = directory.join(app_template);
        if candidate.is_dir() {
            return Some(candidate);
        }
    }
    None
}

pub fn bke_appdir_app_template_has_userpref(app_template: &str) -> bool {
    if app_template.is_empty() {
        return false;
    }
    match bke_appdir_app_template_id_search(app_template) {
        Some(path) => path.join(BLENDER_USERPREF_FILE).exists(),
        None => false,
    }
}

pub fn bke_appdir_app_templates() -> Vec<String> {
    let mut templates = Vec::new();
    for directory in appdir_app_template_directories() {
        if let Ok(entries) = std::fs::read_dir(&directory) {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    if let Some(name) = entry.file_name().to_str() {
                        if name != "." && name != ".." {
                            templates.push(name.to_string());
                        }
                    }
                }
            }
        }
    }
    templates
}

// ---- temp directories -------------------------------------------------------

fn where_is_temp(userdir: Option<&str>) -> Option<PathBuf> {
    if let Some(userdir) = userdir {
        if userdir.is_empty() {
            return None;
        }
        let path = PathBuf::from(userdir);
        return path.is_dir().then_some(path);
    }
    Some(std::env::temp_dir())
}

fn tempdir_session_create(tempdir: &Path) -> Option<PathBuf> {
    // `blender_XXXXXX` with a unique suffix, like mkdtemp.
    for attempt in 0..100u32 {
        let suffix = format!("{:06}", (std::process::id() * 31 + attempt * 7919) % 1_000_000);
        let candidate = tempdir.join(format!("blender_{suffix}"));
        if std::fs::create_dir(&candidate).is_ok() {
            return Some(candidate);
        }
    }
    None
}

pub fn bke_tempdir_init(userdir: Option<&str>) {
    bke_tempdir_session_purge();
    let mut base = PathBuf::new();
    let mut session = PathBuf::new();
    let mut can_delete = false;
    let attempts: Vec<Option<&str>> = if userdir.is_some() {
        vec![userdir, None]
    } else {
        vec![None]
    };
    for attempt in attempts {
        if let Some(candidate_base) = where_is_temp(attempt) {
            base = candidate_base;
            if let Some(created) = tempdir_session_create(&base) {
                session = created;
                can_delete = true;
                break;
            }
        }
    }
    if !can_delete {
        session = base.clone();
    }
    let mut state = STATE.lock().unwrap();
    state.temp_dirname_base = base;
    state.temp_dirname_session = session;
    state.temp_session_can_be_deleted = can_delete;
}

pub fn bke_tempdir_session() -> PathBuf {
    let state = STATE.lock().unwrap();
    if state.temp_dirname_session.as_os_str().is_empty() {
        state.temp_dirname_base.clone()
    } else {
        state.temp_dirname_session.clone()
    }
}

pub fn bke_tempdir_base() -> PathBuf {
    STATE.lock().unwrap().temp_dirname_base.clone()
}

pub fn bke_tempdir_session_purge() {
    let (session, can_delete) = {
        let state = STATE.lock().unwrap();
        (state.temp_dirname_session.clone(), state.temp_session_can_be_deleted)
    };
    // Never recursively remove a directory Blender did not create.
    if can_delete && session.is_dir() {
        let _ = std::fs::remove_dir_all(&session);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn version_decimal() {
        assert_eq!(blender_version_decimal(405), "4.5");
        assert_eq!(blender_version_decimal(400), "4.0");
        assert_eq!(blender_version_decimal(293), "2.93");
    }
    #[test]
    fn env_override_and_notest() {
        // Notest still yields a path under the user area.
        assert!(bke_appdir_folder_id_user_notest(BLENDER_USER_SCRIPTS, Some("addons")).is_some());
        assert!(bke_appdir_folder_id_user_notest(BLENDER_SYSTEM_SCRIPTS, None).is_none());
        assert!(bke_appdir_folder_id_create(BLENDER_SYSTEM_SCRIPTS, None).is_none());
    }
    #[test]
    fn where_am_i_normalizes() {
        assert_eq!(where_am_i("/usr/bin/../bin/blender"), PathBuf::from("/usr/bin/blender"));
        assert_eq!(where_am_i(""), PathBuf::new());
    }
}
