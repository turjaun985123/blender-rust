//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_appdir.hh` (commit 7d892b4e).
//! Application directories: config, datafiles, scripts, temp dir.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_appdir.hh";
pub const ORIGINAL_LINES: u32 = 201;
pub const STATUS: &str = "written-partial: platform folders resolved from HOME/XDG/program path instead of per-OS APIs; app templates scanned from the user config dir";

use std::cell::RefCell;
use std::path::{Path, PathBuf};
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
/// Architecture-dependent libraries, mirroring the system path
/// (typically `/usr/lib/...` instead of `/usr/share/...`).
pub const BLENDER_RESOURCE_PATH_SYSTEM_LIBS: i32 = 3;
pub const BLENDER_STARTUP_FILE: &str = "startup.blend";
pub const BLENDER_USERPREF_FILE: &str = "userpref.blend";
pub const BLENDER_QUIT_FILE: &str = "quit.blend";
pub const BLENDER_BOOKMARK_FILE: &str = "bookmarks.txt";
pub const BLENDER_HISTORY_FILE: &str = "recent-files.txt";
pub const BLENDER_RECENT_SEARCHES_FILE: &str = "recent-searches.txt";
pub const BLENDER_PLATFORM_SUPPORT_FILE: &str = "platform_support.txt";
pub const BLENDER_RECENTS_FILE: &str = "recents.toml";
/// Blender version folder name, e.g. `5.4`.
pub const BLENDER_VERSION_FOLDER: &str = "5.4";

struct AppDirState {
    program_path: String,
    tempdir_base: String,
    tempdir_session: String,
}
thread_local! {
    static STATE: RefCell<AppDirState> = const { RefCell::new(AppDirState {
        program_path: String::new(), tempdir_base: String::new(), tempdir_session: String::new(),
    }) };
}
fn home_dir() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}
fn config_home() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".config"))
}
fn data_home() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME").map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".local/share"))
}
fn user_config() -> PathBuf { config_home().join("blender").join(BLENDER_VERSION_FOLDER) }
fn user_data() -> PathBuf { data_home().join("blender").join(BLENDER_VERSION_FOLDER) }
fn program_dir_path() -> PathBuf {
    let path = bke_appdir_program_path();
    Path::new(&path).parent().map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("."))
}
fn system_data() -> PathBuf {
    // Local install layout: <program_dir>/<version>/ next to the binary,
    // falling back to the FHS location.
    let local = program_dir_path().join(BLENDER_VERSION_FOLDER);
    if local.is_dir() { local } else { PathBuf::from("/usr/share/blender").join(BLENDER_VERSION_FOLDER) }
}

pub fn bke_appdir_init() {}
pub fn bke_appdir_exit() {}
/// Default folder for file dialogs (home directory).
pub fn bke_appdir_folder_default() -> Option<String> {
    Some(home_dir().to_string_lossy().into_owned())
}
/// Root folder (filesystem root on POSIX).
pub fn bke_appdir_folder_root() -> String { "/".to_owned() }
pub fn bke_appdir_folder_default_or_root() -> String {
    bke_appdir_folder_default().unwrap_or_else(bke_appdir_folder_root)
}
pub fn bke_appdir_folder_documents() -> Option<String> {
    let docs = home_dir().join("Documents");
    Some(if docs.is_dir() { docs } else { home_dir() }.to_string_lossy().into_owned())
}
pub fn bke_appdir_folder_caches() -> String {
    std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".cache"))
        .join("blender").to_string_lossy().into_owned()
}
fn folder_for_id(folder_id: i32) -> Option<PathBuf> {
    Some(match folder_id {
        BLENDER_DATAFILES => {
            let user = user_data();
            if user.is_dir() { user } else { system_data() }
        }
        BLENDER_USER_CONFIG => user_config(),
        BLENDER_USER_DATAFILES => user_data(),
        BLENDER_USER_SCRIPTS => user_config().join("scripts"),
        BLENDER_USER_EXTENSIONS => user_data().join("extensions"),
        BLENDER_SYSTEM_DATAFILES => system_data(),
        BLENDER_SYSTEM_SCRIPTS => system_data().join("scripts"),
        BLENDER_SYSTEM_EXTENSIONS => system_data().join("extensions"),
        BLENDER_SYSTEM_PYTHON => system_data().join("python"),
        _ => return None,
    })
}
/// Resolve folder `folder_id` plus optional `subfolder`; succeeds only
/// when the folder exists.
pub fn bke_appdir_folder_id_ex(folder_id: i32, subfolder: Option<&str>) -> Option<String> {
    let mut path = folder_for_id(folder_id)?;
    if let Some(sub) = subfolder { path.push(sub); }
    if path.is_dir() { Some(path.to_string_lossy().into_owned()) } else { None }
}
pub fn bke_appdir_folder_id(folder_id: i32, subfolder: Option<&str>) -> Option<String> {
    bke_appdir_folder_id_ex(folder_id, subfolder)
}
/// Like `bke_appdir_folder_id`, creating the folder when missing.
pub fn bke_appdir_folder_id_create(folder_id: i32, subfolder: Option<&str>) -> Option<String> {
    let mut path = folder_for_id(folder_id)?;
    if let Some(sub) = subfolder { path.push(sub); }
    std::fs::create_dir_all(&path).ok()?;
    Some(path.to_string_lossy().into_owned())
}
/// User folder path without testing existence.
pub fn bke_appdir_folder_id_user_notest(folder_id: i32, subfolder: Option<&str>) -> Option<String> {
    let mut path = folder_for_id(folder_id)?;
    if let Some(sub) = subfolder { path.push(sub); }
    Some(path.to_string_lossy().into_owned())
}
pub fn bke_appdir_resource_path_id_with_version(
    folder_id: i32, check_is_dir: bool, version: i32,
) -> Option<String> {
    let base = match folder_id {
        BLENDER_RESOURCE_PATH_USER => config_home().join("blender"),
        BLENDER_RESOURCE_PATH_LOCAL => program_dir_path(),
        BLENDER_RESOURCE_PATH_SYSTEM => PathBuf::from("/usr/share/blender"),
        BLENDER_RESOURCE_PATH_SYSTEM_LIBS => PathBuf::from("/usr/lib/blender"),
        _ => return None,
    };
    let path = base.join(format!("{}.{}", version / 100, version % 100));
    if check_is_dir && !path.is_dir() { None } else { Some(path.to_string_lossy().into_owned()) }
}
pub fn bke_appdir_resource_path_id(folder_id: i32, check_is_dir: bool) -> Option<String> {
    bke_appdir_resource_path_id_with_version(folder_id, check_is_dir, 504)
}
fn app_templates_dir() -> PathBuf { user_config().join("app_templates") }
pub fn bke_appdir_app_template_any() -> bool {
    !bke_appdir_app_templates().is_empty()
}
pub fn bke_appdir_app_template_id_search(app_template: &str) -> Option<String> {
    let path = app_templates_dir().join(app_template);
    if path.is_dir() { Some(path.to_string_lossy().into_owned()) } else { None }
}
pub fn bke_appdir_app_template_has_userpref(app_template: &str) -> bool {
    app_templates_dir().join(app_template).join(BLENDER_USERPREF_FILE).is_file()
}
/// Names of installed app templates.
pub fn bke_appdir_app_templates() -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(app_templates_dir()) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                out.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
    }
    out.sort();
    out
}
pub fn bke_appdir_program_path_init(argv0: &str) {
    let resolved = std::fs::canonicalize(argv0)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| argv0.to_owned());
    STATE.with(|s| s.borrow_mut().program_path = resolved);
}
pub fn bke_appdir_program_path() -> String {
    STATE.with(|s| {
        let path = s.borrow().program_path.clone();
        if path.is_empty() {
            std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
        } else { path }
    })
}
pub fn bke_appdir_program_dir() -> String {
    program_dir_path().to_string_lossy().into_owned()
}
pub fn bke_appdir_font_folder_default() -> Option<String> {
    for candidate in ["/usr/share/fonts", "/usr/local/share/fonts"] {
        if Path::new(candidate).is_dir() { return Some(candidate.to_owned()); }
    }
    None
}
/// Find the bundled Python executable for the given version.
pub fn bke_appdir_program_python_search(version_major: i32, version_minor: i32) -> Option<String> {
    let name = format!("python{version_major}.{version_minor}");
    let bundled = system_data().join("python/bin").join(&name);
    if bundled.is_file() { return Some(bundled.to_string_lossy().into_owned()); }
    let system = PathBuf::from("/usr/bin").join(&name);
    if system.is_file() { Some(system.to_string_lossy().into_owned()) } else { None }
}
pub fn bke_tempdir_init(userdir: Option<&str>) {
    let base = userdir.map(str::to_owned)
        .unwrap_or_else(|| std::env::temp_dir().to_string_lossy().into_owned());
    let session = format!("{}/blender_{}", base.trim_end_matches('/'), std::process::id());
    let _ = std::fs::create_dir_all(&session);
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.tempdir_base = base;
        s.tempdir_session = session;
    });
}
pub fn bke_tempdir_base() -> String {
    STATE.with(|s| {
        let base = s.borrow().tempdir_base.clone();
        if base.is_empty() { std::env::temp_dir().to_string_lossy().into_owned() } else { base }
    })
}
pub fn bke_tempdir_session() -> String {
    STATE.with(|s| {
        let session = s.borrow().tempdir_session.clone();
        if session.is_empty() { bke_tempdir_base() } else { session }
    })
}
pub fn bke_tempdir_session_purge() {
    let session = bke_tempdir_session();
    if session != bke_tempdir_base() {
        let _ = std::fs::remove_dir_all(&session);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn folders_and_tempdir() {
        assert_eq!(BLENDER_USER_CONFIG, 31);
        assert!(bke_appdir_folder_id_user_notest(BLENDER_USER_CONFIG, Some("scripts"))
            .unwrap().ends_with("scripts"));
        assert_eq!(bke_appdir_folder_id(9999, None), None);
        assert_eq!(bke_appdir_folder_root(), "/");
        bke_tempdir_init(Some("/tmp"));
        assert!(bke_tempdir_session().starts_with("/tmp/blender_"));
        bke_tempdir_session_purge();
    }
}
