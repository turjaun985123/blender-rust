//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_preferences.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! User preferences: asset libraries (local/project/remote/extension),
//! extension repositories and asset-shelf settings.
//! Omissions: UserDef DNA storage and blend read/write; records and
//! lookup/validation logic are ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_preferences.h";
pub const ORIGINAL_LINES: u32 = 293;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BUserAssetLibraryOwner { User = 0, Project = 1, Extension = 2 }
#[derive(Clone, Debug, Default)]
pub struct BUserAssetLibrary {
    pub name: String,
    pub dirpath: String,
    pub owner: Option<BUserAssetLibraryOwner>,
    pub remote_url: Option<String>,
    pub has_auth_token: bool,
    pub import_method: i32,
    pub use_relative_path: bool,
}
impl BUserAssetLibrary {
    pub fn is_valid(&self) -> bool {
        !self.name.is_empty() && (!self.dirpath.is_empty() || self.remote_url.is_some())
    }
    pub fn is_remote(&self) -> bool { self.remote_url.is_some() }
}
#[derive(Clone, Debug, Default)]
pub struct BUserExtensionRepo {
    pub name: String,
    pub module: String,
    pub custom_dirpath: Option<String>,
    pub remote_url: Option<String>,
    pub enabled: bool,
}
impl BUserExtensionRepo {
    pub fn module_is_valid(module: &str) -> bool {
        !module.is_empty() && module.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !module.chars().next().unwrap().is_ascii_digit()
    }
    pub fn dirpath_get(&self, user_dir: &str) -> String {
        self.custom_dirpath.clone()
            .unwrap_or_else(|| format!("{user_dir}/extensions/{}", self.module))
    }
}
#[derive(Clone, Debug, Default)]
pub struct BUserAssetShelfSettings {
    pub shelf_name: String,
    pub enabled_catalog_paths: Vec<String>,
}
impl BUserAssetShelfSettings {
    pub fn is_catalog_path_enabled(&self, path: &str) -> bool {
        self.enabled_catalog_paths.iter().any(|p| p == path)
    }
    pub fn ensure_catalog_path_enabled(&mut self, path: &str) {
        if !self.is_catalog_path_enabled(path) {
            self.enabled_catalog_paths.push(path.into());
        }
    }
    pub fn disable_catalog_path(&mut self, path: &str) {
        self.enabled_catalog_paths.retain(|p| p != path);
    }
}
#[derive(Default)]
pub struct Preferences {
    pub asset_libraries: Vec<BUserAssetLibrary>,
    pub extension_repos: Vec<BUserExtensionRepo>,
    pub asset_shelf_settings: Vec<BUserAssetShelfSettings>,
    pub active_section: i32,
}
impl Preferences {
    fn unique_library_name(&self, base: &str) -> String {
        if !self.asset_libraries.iter().any(|l| l.name == base) { return base.into(); }
        let mut i = 1;
        loop {
            let candidate = format!("{base}.{i:03}");
            if !self.asset_libraries.iter().any(|l| l.name == candidate) { return candidate; }
            i += 1;
        }
    }
    pub fn asset_library_add(&mut self, name: &str, dirpath: &str) -> usize {
        let name = self.unique_library_name(name);
        self.asset_libraries.push(BUserAssetLibrary {
            name, dirpath: dirpath.into(), owner: Some(BUserAssetLibraryOwner::User),
            ..Default::default() });
        self.asset_libraries.len() - 1
    }
    pub fn project_asset_library_add(&mut self, name: &str, dirpath: &str) -> usize {
        let index = self.asset_library_add(name, dirpath);
        self.asset_libraries[index].owner = Some(BUserAssetLibraryOwner::Project);
        index
    }
    pub fn remote_asset_library_add(&mut self, name: &str, url: &str) -> usize {
        let index = self.asset_library_add(name, "");
        self.asset_libraries[index].remote_url = Some(url.into());
        index
    }
    pub fn asset_library_owner_get(&self, index: usize) -> Option<BUserAssetLibraryOwner> {
        self.asset_libraries.get(index).and_then(|l| l.owner)
    }
    pub fn remote_asset_library_url_set(&mut self, index: usize, url: &str) -> bool {
        match self.asset_libraries.get_mut(index) {
            Some(lib) => { lib.remote_url = Some(url.into()); true }
            None => false,
        }
    }
    pub fn remote_asset_library_auth_token_set(&mut self, index: usize, has_token: bool) -> bool {
        match self.asset_libraries.get_mut(index) {
            Some(lib) => { lib.has_auth_token = has_token; true }
            None => false,
        }
    }
    pub fn asset_library_remove(&mut self, index: usize) -> bool {
        if index < self.asset_libraries.len() { self.asset_libraries.remove(index); true }
        else { false }
    }
    pub fn asset_library_name_set(&mut self, index: usize, name: &str) -> bool {
        if self.asset_libraries.iter().enumerate()
            .any(|(i, l)| i != index && l.name == name) { return false; }
        match self.asset_libraries.get_mut(index) {
            Some(lib) => { lib.name = name.into(); true } None => false,
        }
    }
    pub fn asset_library_path_set(&mut self, index: usize, dirpath: &str) -> bool {
        match self.asset_libraries.get_mut(index) {
            Some(lib) => { lib.dirpath = dirpath.into(); true } None => false,
        }
    }
    pub fn asset_library_find_index(&self, index: usize) -> Option<&BUserAssetLibrary> {
        self.asset_libraries.get(index)
    }
    pub fn asset_library_find_by_name(&self, name: &str) -> Option<&BUserAssetLibrary> {
        self.asset_libraries.iter().find(|l| l.name == name)
    }
    pub fn asset_library_containing_path(&self, path: &str) -> Option<&BUserAssetLibrary> {
        self.asset_libraries.iter()
            .filter(|l| !l.dirpath.is_empty() && path.starts_with(&l.dirpath))
            .max_by_key(|l| l.dirpath.len())
    }
    pub fn asset_library_default_add(&mut self) -> usize {
        self.asset_library_add("User Library", "")
    }
    pub fn extension_repo_add(&mut self, name: &str, module: &str) -> Option<usize> {
        if !BUserExtensionRepo::module_is_valid(module) { return None; }
        self.extension_repos.push(BUserExtensionRepo {
            name: name.into(), module: module.into(), enabled: true, ..Default::default() });
        Some(self.extension_repos.len() - 1)
    }
    pub fn extension_repo_remove(&mut self, index: usize) -> bool {
        if index < self.extension_repos.len() { self.extension_repos.remove(index); true }
        else { false }
    }
    pub fn extension_repo_add_default_remote(&mut self) -> Option<usize> {
        let mut repo = BUserExtensionRepo { name: "extensions.blender.org".into(),
            module: "blender_org".into(), enabled: true, ..Default::default() };
        repo.remote_url = Some("https://extensions.blender.org/api/v1/extensions/".into());
        self.extension_repos.push(repo);
        Some(self.extension_repos.len() - 1)
    }
    pub fn extension_repo_add_default_user(&mut self) -> Option<usize> {
        self.extension_repo_add("User Default", "user_default")
    }
    pub fn extension_repo_add_default_system(&mut self) -> Option<usize> {
        self.extension_repo_add("System", "system")
    }
    pub fn extension_repo_add_defaults_all(&mut self) {
        self.extension_repo_add_default_remote();
        self.extension_repo_add_default_user();
        self.extension_repo_add_default_system();
    }
    pub fn extension_repo_find_index(&self, index: usize) -> Option<&BUserExtensionRepo> {
        self.extension_repos.get(index)
    }
    pub fn extension_repo_find_by_module(&self, module: &str) -> Option<&BUserExtensionRepo> {
        self.extension_repos.iter().find(|r| r.module == module)
    }
    pub fn extension_repo_find_by_remote_url_prefix(&self, url: &str)
        -> Option<&BUserExtensionRepo> {
        self.extension_repos.iter()
            .filter(|r| r.remote_url.as_deref().map(|u| url.starts_with(u)).unwrap_or(false))
            .max_by_key(|r| r.remote_url.as_ref().unwrap().len())
    }
    pub fn extension_repo_get_index(&self, module: &str) -> Option<usize> {
        self.extension_repos.iter().position(|r| r.module == module)
    }
    pub fn asset_shelf_settings_get(&mut self, shelf_name: &str)
        -> &mut BUserAssetShelfSettings {
        if let Some(i) = self.asset_shelf_settings.iter()
            .position(|s| s.shelf_name == shelf_name) {
            return &mut self.asset_shelf_settings[i];
        }
        self.asset_shelf_settings.push(BUserAssetShelfSettings {
            shelf_name: shelf_name.into(), enabled_catalog_paths: Vec::new() });
        self.asset_shelf_settings.last_mut().unwrap()
    }
}
/// End index of the remote scheme in a URL ("https://" -> 8), if any.
pub fn preferences_remote_scheme_end(url: &str) -> Option<usize> {
    url.find("://").map(|i| i + 3)
}
/// Derive a display name from a remote URL host.
pub fn preferences_remote_to_name(url: &str) -> String {
    let rest = match preferences_remote_scheme_end(url) {
        Some(end) => &url[end..], None => url,
    };
    rest.split('/').next().unwrap_or(rest).to_string()
}
#[cfg(test)]
mod tests { use super::*; #[test] fn preferences_ops() {
    let mut prefs = Preferences::default();
    let a = prefs.asset_library_add("Lib", "/assets");
    let b = prefs.asset_library_add("Lib", "/other");
    assert_eq!(prefs.asset_libraries[b].name, "Lib.001");
    assert_eq!(prefs.asset_library_containing_path("/assets/models/x.blend").unwrap().name, "Lib");
    assert!(prefs.asset_library_name_set(a, "Main"));
    assert!(!prefs.asset_library_name_set(b, "Main"));
    prefs.extension_repo_add_defaults_all();
    assert_eq!(prefs.extension_repos.len(), 3);
    assert_eq!(preferences_remote_to_name("https://extensions.blender.org/api"),
               "extensions.blender.org");
    assert!(BUserExtensionRepo::module_is_valid("my_repo"));
    assert!(!BUserExtensionRepo::module_is_valid("1bad"));
} }
