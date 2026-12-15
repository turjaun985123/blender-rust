//! User preferences data: asset libraries, extension repositories, asset
//! shelf settings and the active-section enum filtering.
//!
//! Lists upstream are intrusive DNA lists; here they are owned vectors and
//! entries are addressed by index. App-directory lookup, path variable
//! expansion and remote-library cache locations come from an [`Env`] the
//! caller supplies, since those belong to the appdir/asset-system layers.

use std::path::{Path, PathBuf};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/preferences.cc";
pub const ORIGINAL_LINES: u32 = 869;
pub const STATUS: &str = "written-partial: appdir folder lookup, asset path variable expansion, online-essentials/remote cache paths, UUID generation and blend read/write of token strings are caller-supplied via Env; library/repo/shelf logic is implemented";

pub const MAX_NAME: usize = 64;
pub const USERPREF_FILE: &str = "userpref.blend";
pub const ASSET_LIBRARY_DEFAULT_NAME: &str = "User Library";

/// `eAssetImportMethod` (DNA_asset_types.h).
pub mod asset_import {
    pub const LINK: i16 = 0;
    pub const APPEND: i16 = 1;
    pub const APPEND_REUSE: i16 = 2;
    pub const PACK: i16 = 3;
}

/// `eAssetLibrary_Flag`.
pub mod asset_library_flag {
    pub const RELATIVE_PATH: i16 = 1 << 0;
    pub const DISABLED: i16 = 1 << 1;
    pub const USE_REMOTE_URL: i16 = 1 << 2;
    pub const USE_AUTH_TOKEN: i16 = 1 << 3;
    pub const PROJECT_DEFINED: i16 = 1 << 4;
}

/// `eUserExtensionRepo_Flag` / source (DNA_userdef_types.h).
pub mod extension_repo_flag {
    pub const NO_CACHE: i32 = 1 << 0;
    pub const DISABLED: i32 = 1 << 1;
    pub const USE_CUSTOM_DIRECTORY: i32 = 1 << 2;
    pub const USE_REMOTE_URL: i32 = 1 << 3;
    pub const SYNC_ON_STARTUP: i32 = 1 << 4;
    pub const USE_ACCESS_TOKEN: i32 = 1 << 5;
    pub const ASSET_LIBRARIES_COLLAPSED: i32 = 1 << 6;
    pub const USE_ACCESS_TOKEN_ASSET_LIBRARIES: i32 = 1 << 7;
}
pub const EXTENSION_REPO_SOURCE_USER: u8 = 0;
pub const EXTENSION_REPO_SOURCE_SYSTEM: u8 = 1;

pub const USER_DEVELOPER_UI: i32 = 1 << 10;

/// `eUserPref_Section` values.
pub mod user_section {
    pub const INTERFACE: i32 = 0;
    pub const EDITING: i32 = 1;
    pub const SAVE_LOAD: i32 = 2;
    pub const SYSTEM: i32 = 3;
    pub const THEME: i32 = 4;
    pub const INPUT: i32 = 5;
    pub const ADDONS: i32 = 6;
    pub const LIGHT: i32 = 7;
    pub const KEYMAP: i32 = 8;
    pub const WORKSPACE_CONFIG: i32 = 9;
    pub const WORKSPACE_ADDONS: i32 = 10;
    pub const WORKSPACE_KEYMAPS: i32 = 11;
    pub const VIEWPORT: i32 = 12;
    pub const ANIMATION: i32 = 13;
    pub const NAVIGATION: i32 = 14;
    pub const FILE_PATHS: i32 = 15;
    pub const EXPERIMENTAL: i32 = 16;
    pub const EXTENSIONS: i32 = 17;
    pub const DEVELOPER_TOOLS: i32 = 18;
    pub const ASSETS: i32 = 19;
}

/// External services this module needs from the rest of Blender.
#[derive(Debug, Clone, Default)]
pub struct Env {
    pub user_config_dir: Option<PathBuf>,
    pub documents_dir: Option<PathBuf>,
    pub user_extensions_dir: Option<PathBuf>,
    pub system_extensions_dir: Option<PathBuf>,
    pub online_essentials_url: String,
    pub online_essentials_cache_dir: String,
    pub is_alpha: bool,
}

impl Env {
    /// Resolve a library path (variable expansion + normalisation upstream;
    /// here: lexical normalisation only).
    pub fn resolve_path(&self, path: &str) -> String {
        normalize_path(path)
    }

    fn remote_cache_dir(&self, url: &str) -> String {
        // Deterministic stand-in for the asset system's URL hashing: keep
        // the host/path readable under a cache prefix.
        let stripped = url
            .trim()
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .trim_end_matches('/');
        format!("remote-cache/{}", stripped.replace('/', "_"))
    }
}

/// Lexically normalise a path: collapse `.`/`..` and duplicate separators,
/// strip a trailing separator (except for the root).
pub fn normalize_path(path: &str) -> String {
    let is_absolute = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." => {
                if parts.last().map_or(false, |p| *p != "..") {
                    parts.pop();
                } else if !is_absolute {
                    parts.push("..");
                }
            }
            _ => parts.push(part),
        }
    }
    let joined = parts.join("/");
    if is_absolute {
        format!("/{joined}")
    } else {
        joined
    }
}

fn parent_dir(path: &str) -> String {
    let trimmed = path.trim_end_matches(['/', '\\']);
    match trimmed.rfind(['/', '\\']) {
        Some(index) => trimmed[..index].to_owned(),
        None => String::new(),
    }
}

/// True when `path` is `dir` itself or inside it (component-wise).
pub fn path_contains(dir: &str, path: &str) -> bool {
    let dir = normalize_path(dir);
    let path = normalize_path(path);
    path == dir || path.starts_with(&format!("{dir}/"))
}

/// Make `name` unique among `existing` by appending `sep` + a number,
/// truncating to `max_len` bytes on a char boundary (BLI_uniquename shape:
/// "name", "name.001", "name.002", ...).
pub fn unique_name(existing: &[String], name: &str, sep: char, max_len: usize) -> String {
    let truncate = |s: &str, limit: usize| -> String {
        let mut out = String::new();
        for ch in s.chars() {
            if out.len() + ch.len_utf8() > limit {
                break;
            }
            out.push(ch);
        }
        out
    };
    let base = truncate(name, max_len);
    if !existing.iter().any(|e| e == &base) {
        return base;
    }
    for number in 1..1000 {
        let suffix = format!("{sep}{number:03}");
        let candidate = format!("{}{suffix}", truncate(name, max_len - suffix.len()));
        if !existing.iter().any(|e| e == &candidate) {
            return candidate;
        }
    }
    base
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserAssetLibrary {
    pub name: String,
    pub dirpath: String,
    pub resolved_dirpath: String,
    pub remote_url: String,
    pub auth_token: Option<String>,
    pub uuid: [u8; 16],
    pub invalid_uuid: Option<String>,
    pub extension_id: String,
    pub import_method: i16,
    pub flag: i16,
}

impl Default for UserAssetLibrary {
    fn default() -> Self {
        Self {
            name: String::new(),
            dirpath: String::new(),
            resolved_dirpath: String::new(),
            remote_url: String::new(),
            auth_token: None,
            uuid: [0; 16],
            invalid_uuid: None,
            extension_id: String::new(),
            import_method: asset_import::PACK,
            flag: asset_library_flag::RELATIVE_PATH,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetLibraryOwner {
    User,
    Project,
    Extension,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserExtensionRepo {
    pub name: String,
    pub module: String,
    pub access_token: Option<String>,
    pub custom_dirpath: String,
    pub remote_url: String,
    pub flag: i32,
    pub source: u8,
}

impl Default for UserExtensionRepo {
    fn default() -> Self {
        Self {
            name: String::new(),
            module: String::new(),
            access_token: None,
            custom_dirpath: String::new(),
            remote_url: String::new(),
            flag: 0,
            source: EXTENSION_REPO_SOURCE_USER,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserAssetShelfSettings {
    pub shelf_idname: String,
    pub enabled_catalog_paths: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct UserDef {
    pub flag: i32,
    pub asset_libraries: Vec<UserAssetLibrary>,
    pub extension_repos: Vec<UserExtensionRepo>,
    pub asset_shelves_settings: Vec<UserAssetShelfSettings>,
    pub experimental_no_data_block_packing: bool,
    pub experimental_use_remote_asset_libraries: bool,
}

/// Whether a userpref file exists in the config folder.
pub fn preferences_exists(env: &Env) -> bool {
    env.user_config_dir
        .as_ref()
        .map_or(false, |dir| dir.join(USERPREF_FILE).exists())
}

impl UserDef {
    // ---- Asset libraries ----

    pub fn asset_library_add(
        &mut self,
        env: &Env,
        name: Option<&str>,
        dirpath: Option<&str>,
    ) -> usize {
        let mut library = UserAssetLibrary::default();
        if self.experimental_no_data_block_packing {
            library.import_method = asset_import::APPEND_REUSE;
        }
        self.asset_libraries.push(library);
        let index = self.asset_libraries.len() - 1;
        if let Some(name) = name {
            self.asset_library_name_set(index, name);
        }
        if let Some(dirpath) = dirpath {
            self.asset_libraries[index].resolved_dirpath = env.resolve_path(dirpath);
            self.asset_libraries[index].dirpath = dirpath.to_owned();
        }
        index
    }

    pub fn project_asset_library_add(
        &mut self,
        env: &Env,
        name: Option<&str>,
        dirpath: Option<&str>,
        uuid: [u8; 16],
    ) -> usize {
        let index = self.asset_library_add(env, name, dirpath);
        self.asset_libraries[index].flag |= asset_library_flag::PROJECT_DEFINED;
        self.asset_libraries[index].uuid = uuid;
        index
    }

    pub fn asset_library_remove(&mut self, index: usize) {
        if index < self.asset_libraries.len() {
            self.asset_libraries.remove(index);
        }
    }

    pub fn asset_library_name_set(&mut self, index: usize, name: &str) {
        let existing: Vec<String> = self
            .asset_libraries
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != index)
            .map(|(_, lib)| lib.name.clone())
            .collect();
        self.asset_libraries[index].name = unique_name(&existing, name, '.', MAX_NAME - 1);
    }

    pub fn asset_library_path_set(&mut self, env: &Env, index: usize, path: &str) {
        let library = &mut self.asset_libraries[index];
        library.resolved_dirpath = env.resolve_path(path);
        library.dirpath = path.to_owned();
        if Path::new(&library.resolved_dirpath).is_file() {
            library.dirpath = parent_dir(&library.dirpath.clone());
            library.resolved_dirpath = parent_dir(&library.resolved_dirpath.clone());
        }
    }

    pub fn asset_library_find_index(&self, index: i32) -> Option<usize> {
        usize::try_from(index)
            .ok()
            .filter(|i| *i < self.asset_libraries.len())
    }

    pub fn asset_library_find_by_name(&self, name: &str) -> Option<usize> {
        self.asset_libraries.iter().position(|lib| lib.name == name)
    }

    pub fn asset_library_containing_path(&self, path: &str) -> Option<usize> {
        self.asset_libraries.iter().position(|lib| {
            !lib.resolved_dirpath.is_empty() && path_contains(&lib.resolved_dirpath, path)
        })
    }

    pub fn asset_library_is_available(&self, index: usize) -> bool {
        let library = &self.asset_libraries[index];
        if library.flag & asset_library_flag::DISABLED != 0 {
            return false;
        }
        if !library.extension_id.is_empty() {
            match self.extension_asset_library_repo(index) {
                None => return false,
                Some(repo) => {
                    if self.extension_repos[repo].flag & extension_repo_flag::DISABLED != 0 {
                        return false;
                    }
                }
            }
        }
        true
    }

    pub fn asset_library_is_valid(&self, index: usize, check_directory_exists: bool) -> bool {
        if !self.asset_library_is_available(index) {
            return false;
        }
        let library = &self.asset_libraries[index];
        let is_remote = library.flag & asset_library_flag::USE_REMOTE_URL != 0;
        if is_remote && !self.experimental_use_remote_asset_libraries {
            return false;
        }
        if is_remote && library.remote_url.is_empty() {
            return false;
        }
        if library.dirpath.is_empty() {
            return false;
        }
        if check_directory_exists && !Path::new(&library.resolved_dirpath).is_dir() {
            return false;
        }
        true
    }

    /// Add the default "User Library" under Documents/Blender/Assets.
    pub fn asset_library_default_add(&mut self, env: &Env) -> Option<usize> {
        let documents = env.documents_dir.as_ref()?;
        if documents.as_os_str().is_empty() {
            return None;
        }
        let index = self.asset_library_add(env, Some(ASSET_LIBRARY_DEFAULT_NAME), None);
        let dirpath = documents.join("Blender").join("Assets");
        let dirpath = dirpath.to_string_lossy().into_owned();
        self.asset_libraries[index].resolved_dirpath = env.resolve_path(&dirpath);
        self.asset_libraries[index].dirpath = dirpath;
        Some(index)
    }

    /// Refresh the resolved path after reading from a blend file.
    pub fn asset_library_read_data(&mut self, env: &Env, index: usize) {
        let dirpath = self.asset_libraries[index].dirpath.clone();
        self.asset_libraries[index].resolved_dirpath = env.resolve_path(&dirpath);
    }

    pub fn remote_asset_library_add(
        &mut self,
        env: &Env,
        name: Option<&str>,
        remote_url: &str,
        auth_token: Option<&str>,
    ) -> usize {
        let mut library = UserAssetLibrary::default();
        library.flag |= asset_library_flag::USE_REMOTE_URL;
        self.asset_libraries.push(library);
        let index = self.asset_libraries.len() - 1;
        if let Some(name) = name {
            self.asset_library_name_set(index, name);
        }
        self.remote_asset_library_url_set(env, index, remote_url);
        if let Some(token) = auth_token.filter(|t| !t.is_empty()) {
            self.asset_libraries[index].flag |= asset_library_flag::USE_AUTH_TOKEN;
            self.remote_asset_library_auth_token_set(index, token);
        }
        index
    }

    pub fn project_remote_asset_library_add(
        &mut self,
        env: &Env,
        name: Option<&str>,
        remote_url: &str,
        auth_token: Option<&str>,
    ) -> usize {
        let index = self.remote_asset_library_add(env, name, remote_url, auth_token);
        self.asset_libraries[index].flag |= asset_library_flag::PROJECT_DEFINED;
        index
    }

    pub fn asset_library_owner(&self, index: usize) -> AssetLibraryOwner {
        let library = &self.asset_libraries[index];
        if library.flag & asset_library_flag::PROJECT_DEFINED != 0 {
            AssetLibraryOwner::Project
        } else if !library.extension_id.is_empty() {
            AssetLibraryOwner::Extension
        } else {
            AssetLibraryOwner::User
        }
    }

    /// The repo that defined this library: module is the part of the
    /// extension id before the first dot.
    pub fn extension_asset_library_repo(&self, index: usize) -> Option<usize> {
        let extension_id = &self.asset_libraries[index].extension_id;
        let module = extension_id.split('.').next()?;
        if module.len() == extension_id.len() {
            return None; // No dot: not an extension library id.
        }
        self.extension_repo_find_by_module(module)
    }

    pub fn remote_asset_library_url_set(&mut self, env: &Env, index: usize, remote_url: &str) {
        let mut url = remote_url.trim().to_owned();
        if !url_ends_with_top_meta_file(&url) {
            url_ensure_trailing_slash(&mut url);
        }
        let dirpath = if !env.online_essentials_url.is_empty()
            && url.trim_end_matches('/') == env.online_essentials_url.trim_end_matches('/')
        {
            env.online_essentials_cache_dir.clone()
        } else {
            env.remote_cache_dir(remote_url)
        };
        let library = &mut self.asset_libraries[index];
        library.remote_url = url;
        library.resolved_dirpath = env.resolve_path(&dirpath);
        library.dirpath = dirpath;
    }

    pub fn remote_asset_library_auth_token_set(&mut self, index: usize, auth_token: &str) {
        self.asset_libraries[index].auth_token = Some(auth_token.trim().to_owned());
    }

    // ---- Extension repositories ----

    pub fn extension_repo_add(
        &mut self,
        name: &str,
        module: &str,
        custom_dirpath: &str,
    ) -> usize {
        self.extension_repos.push(UserExtensionRepo::default());
        let index = self.extension_repos.len() - 1;
        self.extension_repo_name_set(index, name);
        self.extension_repo_module_set(index, module);
        let mut dirpath = normalize_path(custom_dirpath);
        while dirpath.ends_with('/') && dirpath.len() > 1 {
            dirpath.pop();
        }
        // A custom path already used by another repo is dropped.
        let duplicate = self
            .extension_repos
            .iter()
            .enumerate()
            .any(|(i, repo)| i != index && repo.custom_dirpath == dirpath && !dirpath.is_empty());
        self.extension_repos[index].custom_dirpath = if duplicate {
            String::new()
        } else {
            dirpath
        };
        index
    }

    pub fn extension_repo_remove(&mut self, index: usize) {
        if index < self.extension_repos.len() {
            self.extension_repos.remove(index);
        }
    }

    pub fn extension_repo_add_default_remote(&mut self) -> usize {
        let index = self.extension_repo_add("extensions.blender.org", "blender_org", "");
        let repo = &mut self.extension_repos[index];
        repo.remote_url = "https://extensions.blender.org/api/v1/extensions/".to_owned();
        repo.flag |= extension_repo_flag::USE_REMOTE_URL | extension_repo_flag::SYNC_ON_STARTUP;
        index
    }

    pub fn extension_repo_add_default_user(&mut self) -> usize {
        self.extension_repo_add("User Default", "user_default", "")
    }

    pub fn extension_repo_add_default_system(&mut self) -> usize {
        let index = self.extension_repo_add("System", "system", "");
        self.extension_repos[index].source = EXTENSION_REPO_SOURCE_SYSTEM;
        index
    }

    pub fn extension_repo_add_defaults_all(&mut self) {
        debug_assert!(self.extension_repos.is_empty());
        self.extension_repo_add_default_remote();
        self.extension_repo_add_default_user();
        self.extension_repo_add_default_system();
    }

    pub fn extension_repo_name_set(&mut self, index: usize, name: &str) {
        let name = if name.is_empty() { "User Repository" } else { name };
        let existing: Vec<String> = self
            .extension_repos
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != index)
            .map(|(_, repo)| repo.name.clone())
            .collect();
        self.extension_repos[index].name = unique_name(&existing, name, '.', MAX_NAME - 1);
    }

    pub fn extension_repo_module_set(&mut self, index: usize, module: &str) {
        let cleaned = sanitize_py_module(module, MAX_NAME - 16 - 1);
        let cleaned = if cleaned.is_empty() {
            "repository".to_owned()
        } else {
            cleaned
        };
        let existing: Vec<String> = self
            .extension_repos
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != index)
            .map(|(_, repo)| repo.module.clone())
            .collect();
        self.extension_repos[index].module =
            unique_name(&existing, &cleaned, '_', MAX_NAME - 16 - 1);
    }

    pub fn extension_repo_custom_dirpath_set(&mut self, index: usize, path: &str) {
        self.extension_repos[index].custom_dirpath = path.to_owned();
    }

    pub fn extension_repo_dirpath(&self, env: &Env, index: usize) -> String {
        let repo = &self.extension_repos[index];
        if repo.flag & extension_repo_flag::USE_CUSTOM_DIRECTORY != 0 {
            return repo.custom_dirpath.clone();
        }
        let source = if repo.flag & extension_repo_flag::USE_REMOTE_URL != 0 {
            EXTENSION_REPO_SOURCE_USER
        } else {
            repo.source
        };
        let base = match source {
            EXTENSION_REPO_SOURCE_SYSTEM => &env.system_extensions_dir,
            _ => &env.user_extensions_dir,
        };
        match base {
            Some(base) => base.join(&repo.module).to_string_lossy().into_owned(),
            None => String::new(),
        }
    }

    pub fn extension_repo_user_dirpath(&self, env: &Env, index: usize) -> String {
        match &env.user_extensions_dir {
            Some(base) => base
                .join(".user")
                .join(&self.extension_repos[index].module)
                .to_string_lossy()
                .into_owned(),
            None => String::new(),
        }
    }

    pub fn extension_repo_find_index(&self, index: i32) -> Option<usize> {
        usize::try_from(index)
            .ok()
            .filter(|i| *i < self.extension_repos.len())
    }

    pub fn extension_repo_find_by_module(&self, module: &str) -> Option<usize> {
        self.extension_repos
            .iter()
            .position(|repo| repo.module == module)
    }

    /// Find a remote repo whose URL is a prefix of `remote_url_full`,
    /// ignoring http/https scheme differences and requiring a delimiter
    /// right after the matched prefix.
    pub fn extension_repo_find_by_remote_url_prefix(
        &self,
        remote_url_full: &str,
        only_enabled: bool,
    ) -> Option<usize> {
        let full_offset = remote_scheme_end(remote_url_full);
        for (index, repo) in self.extension_repos.iter().enumerate() {
            if only_enabled && repo.flag & extension_repo_flag::DISABLED != 0 {
                continue;
            }
            if repo.flag & extension_repo_flag::USE_REMOTE_URL == 0 || repo.remote_url.is_empty()
            {
                continue;
            }
            let mut path_repo = repo.remote_url.as_str();
            let mut path_test = remote_url_full;
            if full_offset > 0 {
                let repo_offset = remote_scheme_end(path_repo);
                if repo_offset > 0 {
                    path_repo = &path_repo[repo_offset..];
                    path_test = &path_test[full_offset..];
                }
            }
            let repo_len = path_repo.trim_end_matches(['/', '\\']).len();
            if path_test.len() <= repo_len {
                continue;
            }
            if &path_test[..repo_len] != &path_repo[..repo_len] {
                continue;
            }
            if !url_char_is_delimiter(path_test.as_bytes()[repo_len]) {
                continue;
            }
            return Some(index);
        }
        None
    }

    // ---- Asset shelf settings ----

    pub fn asset_shelf_settings_get(&self, shelf_idname: &str) -> Option<usize> {
        self.asset_shelves_settings
            .iter()
            .position(|s| s.shelf_idname == shelf_idname)
    }

    fn asset_shelf_settings_ensure(&mut self, shelf_idname: &str) -> usize {
        if let Some(index) = self.asset_shelf_settings_get(shelf_idname) {
            return index;
        }
        self.asset_shelves_settings.push(UserAssetShelfSettings {
            shelf_idname: shelf_idname.to_owned(),
            enabled_catalog_paths: Vec::new(),
        });
        self.asset_shelves_settings.len() - 1
    }

    pub fn asset_shelf_catalog_path_enabled(&self, shelf_idname: &str, catalog_path: &str) -> bool {
        self.asset_shelf_settings_get(shelf_idname).map_or(false, |index| {
            catalog_path_list_has(
                &self.asset_shelves_settings[index].enabled_catalog_paths,
                catalog_path,
            )
        })
    }

    /// Enable a catalog path; false when it was already enabled.
    pub fn asset_shelf_ensure_catalog_path_enabled(
        &mut self,
        shelf_idname: &str,
        catalog_path: &str,
    ) -> bool {
        if self.asset_shelf_catalog_path_enabled(shelf_idname, catalog_path) {
            return false;
        }
        let index = self.asset_shelf_settings_ensure(shelf_idname);
        catalog_path_list_add(
            &mut self.asset_shelves_settings[index].enabled_catalog_paths,
            catalog_path,
        );
        true
    }

    pub fn asset_shelf_disable_catalog_path(
        &mut self,
        shelf_idname: &str,
        catalog_path: &str,
    ) -> bool {
        let Some(index) = self.asset_shelf_settings_get(shelf_idname) else {
            return false;
        };
        catalog_path_list_remove(
            &mut self.asset_shelves_settings[index].enabled_catalog_paths,
            catalog_path,
        )
    }

    /// Preference sections visible for this user: experimental only in
    /// alpha builds, developer tools only with the developer UI flag.
    pub fn active_sections(&self, env: &Env, all_sections: &[i32]) -> Vec<i32> {
        let developer_ui = self.flag & USER_DEVELOPER_UI != 0;
        if developer_ui && env.is_alpha {
            return all_sections.to_vec();
        }
        all_sections
            .iter()
            .copied()
            .filter(|section| match *section {
                user_section::EXPERIMENTAL => env.is_alpha,
                user_section::DEVELOPER_TOOLS => developer_ui,
                _ => true,
            })
            .collect()
    }
}

/// Catalog paths are `/`-separated; enabling a path also covers its
/// children when testing membership.
pub fn catalog_path_list_has(paths: &[String], catalog_path: &str) -> bool {
    paths.iter().any(|p| {
        catalog_path == p || catalog_path.starts_with(&format!("{p}/"))
    })
}

pub fn catalog_path_list_add(paths: &mut Vec<String>, catalog_path: &str) {
    if !paths.iter().any(|p| p == catalog_path) {
        paths.push(catalog_path.to_owned());
    }
}

pub fn catalog_path_list_remove(paths: &mut Vec<String>, catalog_path: &str) -> bool {
    let before = paths.len();
    paths.retain(|p| p != catalog_path);
    paths.len() != before
}

pub fn url_ensure_trailing_slash(url: &mut String) {
    if !url.is_empty() && !url.ends_with('/') {
        url.push('/');
    }
}

/// Remote libraries are addressed by their top-level meta file; a URL
/// already ending in it gets no trailing slash appended.
pub fn url_ends_with_top_meta_file(url: &str) -> bool {
    url.trim_end_matches('/').ends_with(".json")
}

/// Keep only `[A-Za-z][A-Za-z0-9_]*` characters, dropping invalid ones
/// (including leading digits/underscores), truncated to `max_len`.
pub fn sanitize_py_module(src: &str, max_len: usize) -> String {
    let mut out = String::new();
    for ch in src.chars() {
        if out.len() >= max_len {
            break;
        }
        let is_alpha = ch.is_ascii_alphabetic();
        if out.is_empty() && !is_alpha {
            continue;
        }
        if is_alpha || ch.is_ascii_digit() || ch == '_' {
            out.push(ch);
        }
    }
    out
}

pub fn extension_repo_module_is_valid(module: &str) -> bool {
    let cleaned = sanitize_py_module(module, MAX_NAME - 16 - 1);
    !cleaned.is_empty() && cleaned.len() == module.len()
}

pub fn url_char_is_delimiter(ch: u8) -> bool {
    (32..=44).contains(&ch) || (58..=64).contains(&ch) || ch == b'/' || ch == b'\\'
}

/// Length of the scheme part (`http`, `https`, `file`) when the URL starts
/// with `scheme://`, else 0. The `://` itself is not counted.
pub fn remote_scheme_end(url: &str) -> usize {
    for scheme in ["http://", "https://", "file://"] {
        if url.starts_with(scheme) {
            return scheme.len() - 3;
        }
    }
    0
}

/// Derive a display name from a remote URL: the host for web URLs (without
/// `www.`), the parent path for `file://` URLs.
pub fn remote_to_name(remote_url: &str) -> String {
    let is_file = remote_url.starts_with("file://");
    let mut rest = remote_url;
    let offset = remote_scheme_end(rest);
    if offset > 0 {
        rest = &rest[offset + 3..];
        if !is_file {
            rest = rest.strip_prefix("www.").unwrap_or(rest);
        }
    }
    if rest.is_empty() {
        return String::new();
    }
    let name = if is_file {
        // Up to the basename, minus trailing delimiters.
        let base_start = rest.rfind('/').map_or(0, |i| i + 1);
        rest[..base_start].trim_end_matches(|c| url_char_is_delimiter(c as u8))
    } else {
        let trimmed = rest.trim_start_matches(|c| url_char_is_delimiter(c as u8));
        let end = trimmed
            .find(|c| url_char_is_delimiter(c as u8))
            .unwrap_or(trimmed.len());
        &trimmed[..end]
    };
    let mut out = String::new();
    for ch in name.chars() {
        if out.len() + ch.len_utf8() >= MAX_NAME {
            break;
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env() -> Env {
        Env {
            user_extensions_dir: Some(PathBuf::from("/home/u/extensions")),
            system_extensions_dir: Some(PathBuf::from("/opt/extensions")),
            ..Env::default()
        }
    }

    #[test]
    fn library_add_unique_names_and_lookup() {
        let mut userdef = UserDef::default();
        let env = env();
        let a = userdef.asset_library_add(&env, Some("Lib"), Some("/data/lib"));
        let b = userdef.asset_library_add(&env, Some("Lib"), Some("/data/other"));
        assert_eq!(userdef.asset_libraries[a].name, "Lib");
        assert_eq!(userdef.asset_libraries[b].name, "Lib.001");
        assert_eq!(userdef.asset_library_find_by_name("Lib.001"), Some(b));
        assert_eq!(
            userdef.asset_library_containing_path("/data/lib/sub/asset.blend"),
            Some(a)
        );
        assert_eq!(userdef.asset_library_containing_path("/data/library"), None);
    }

    #[test]
    fn library_validity_and_owner() {
        let mut userdef = UserDef {
            experimental_use_remote_asset_libraries: true,
            ..UserDef::default()
        };
        let env = env();
        let remote = userdef.remote_asset_library_add(
            &env,
            Some("Remote"),
            " https://example.org/assets ",
            Some("secret"),
        );
        assert_eq!(
            userdef.asset_libraries[remote].remote_url,
            "https://example.org/assets/"
        );
        assert!(userdef.asset_library_is_valid(remote, false));
        assert_eq!(userdef.asset_library_owner(remote), AssetLibraryOwner::User);
        userdef.asset_libraries[remote].flag |= asset_library_flag::DISABLED;
        assert!(!userdef.asset_library_is_valid(remote, false));
    }

    #[test]
    fn extension_library_needs_its_repo() {
        let mut userdef = UserDef::default();
        let env = env();
        let lib = userdef.asset_library_add(&env, Some("Ext"), Some("/data/ext"));
        userdef.asset_libraries[lib].extension_id = "my_repo.pack".into();
        assert!(!userdef.asset_library_is_available(lib)); // Repo missing.
        userdef.extension_repo_add("Mine", "my_repo", "");
        assert!(userdef.asset_library_is_available(lib));
        assert_eq!(
            userdef.asset_library_owner(lib),
            AssetLibraryOwner::Extension
        );
    }

    #[test]
    fn repo_defaults_and_dirpaths() {
        let mut userdef = UserDef::default();
        userdef.extension_repo_add_defaults_all();
        assert_eq!(userdef.extension_repos.len(), 3);
        let env = env();
        assert_eq!(
            userdef.extension_repo_dirpath(&env, 0),
            "/home/u/extensions/blender_org"
        );
        assert_eq!(
            userdef.extension_repo_dirpath(&env, 2),
            "/opt/extensions/system"
        );
        assert_eq!(
            userdef.extension_repo_user_dirpath(&env, 1),
            "/home/u/extensions/.user/user_default"
        );
    }

    #[test]
    fn module_sanitising() {
        assert_eq!(sanitize_py_module("9my-repo!", 47), "myrepo");
        assert_eq!(sanitize_py_module("___", 47), "");
        assert!(extension_repo_module_is_valid("blender_org"));
        assert!(!extension_repo_module_is_valid("blender-org"));
        let mut userdef = UserDef::default();
        let repo = userdef.extension_repo_add("", "!!!", "");
        assert_eq!(userdef.extension_repos[repo].name, "User Repository");
        assert_eq!(userdef.extension_repos[repo].module, "repository");
    }

    #[test]
    fn remote_url_prefix_matching() {
        let mut userdef = UserDef::default();
        userdef.extension_repo_add_default_remote();
        assert_eq!(
            userdef.extension_repo_find_by_remote_url_prefix(
                "http://extensions.blender.org/api/v1/extensions/pkg.zip",
                true
            ),
            Some(0)
        );
        // Longer host name must not match.
        assert_eq!(
            userdef.extension_repo_find_by_remote_url_prefix(
                "https://extensions.blender.org.evil/api/v1/extensions/x",
                true
            ),
            None
        );
    }

    #[test]
    fn remote_names_and_schemes() {
        assert_eq!(remote_scheme_end("https://x"), 5);
        assert_eq!(remote_scheme_end("ftp://x"), 0);
        assert_eq!(remote_to_name("https://www.example.org/api/"), "example.org");
        assert_eq!(remote_to_name("file:///path/to/repo/index.json"), "/path/to/repo");
    }

    #[test]
    fn shelf_catalog_paths() {
        let mut userdef = UserDef::default();
        assert!(userdef.asset_shelf_ensure_catalog_path_enabled("shelf", "Characters/Heroes"));
        assert!(!userdef.asset_shelf_ensure_catalog_path_enabled("shelf", "Characters/Heroes"));
        assert!(userdef.asset_shelf_catalog_path_enabled("shelf", "Characters/Heroes/Knight"));
        assert!(userdef.asset_shelf_disable_catalog_path("shelf", "Characters/Heroes"));
        assert!(!userdef.asset_shelf_catalog_path_enabled("shelf", "Characters/Heroes"));
    }

    #[test]
    fn active_section_filtering() {
        let all = [
            user_section::INTERFACE,
            user_section::EXPERIMENTAL,
            user_section::DEVELOPER_TOOLS,
        ];
        let userdef = UserDef::default();
        assert_eq!(
            userdef.active_sections(&env(), &all),
            vec![user_section::INTERFACE]
        );
        let dev = UserDef {
            flag: USER_DEVELOPER_UI,
            ..UserDef::default()
        };
        let alpha = Env {
            is_alpha: true,
            ..env()
        };
        assert_eq!(dev.active_sections(&alpha, &all), all.to_vec());
    }
}
