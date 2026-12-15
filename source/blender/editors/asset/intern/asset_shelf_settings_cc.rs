//! Shelf settings copy/blend IO, valid library ref, active/enabled catalogs incl. prefs storage.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_shelf_settings.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_shelf_settings.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 210;

/// Conversion status of this file.
pub const STATUS: &str = "written";
pub const ASSET_LIBRARY_CUSTOM: i32 = 100;
pub const ASSET_LIBRARY_ALL: i32 = 2;
pub const ASSET_SHELF_TYPE_FLAG_STORE_CATALOGS_IN_PREFS: u32 = 1 << 1;
pub const SEARCH_STRING_MAX: usize = 64;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetShelfSettings { pub library_ty: i32, pub custom_library_index: i32,
    pub enabled_catalog_paths: Vec<String>, pub active_catalog_path: Option<String>,
    pub search_string: String, pub preview_size: i16, pub display_flag: u32 }
impl AssetShelfSettings {
    /// Deep copy with UTF-8-safe truncation of the fixed-size search string.
    pub fn deep_copy(&self) -> Self {
        let mut search = self.search_string.clone();
        while search.len() >= SEARCH_STRING_MAX { search.pop(); }
        Self { search_string: search, ..self.clone() }
    }
    pub fn assign(&mut self, other: &Self) {
        *self = other.deep_copy();
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum BlendAction { WriteStruct, WriteCatalogPaths(Vec<String>),
    WriteString(Option<String>), ReadCatalogPaths, ReadString }
pub fn settings_blend_write(settings: &AssetShelfSettings) -> Vec<BlendAction> {
    vec![BlendAction::WriteStruct,
         BlendAction::WriteCatalogPaths(settings.enabled_catalog_paths.clone()),
         BlendAction::WriteString(settings.active_catalog_path.clone())]
}
pub fn settings_blend_read_data(paths: Vec<String>, active: Option<String>)
    -> AssetShelfSettings {
    AssetShelfSettings { enabled_catalog_paths: paths, active_catalog_path: active,
                         ..Default::default() }
}
#[derive(Clone, Debug, PartialEq)]
pub struct UserLibrary { pub available: bool }
pub fn settings_ensure_valid_library_ref(settings: &mut AssetShelfSettings,
                                         user_libraries: &[UserLibrary]) -> (i32, i32) {
    if settings.library_ty != ASSET_LIBRARY_CUSTOM {
        return (settings.library_ty, settings.custom_library_index);
    }
    let valid = user_libraries.get(settings.custom_library_index as usize)
        .map(|l| l.available).unwrap_or(false);
    if !valid {
        settings.library_ty = ASSET_LIBRARY_ALL;
        settings.custom_library_index = -1;
    }
    (settings.library_ty, settings.custom_library_index)
}
pub fn settings_set_active_catalog(settings: &mut AssetShelfSettings, path: &str) {
    settings.active_catalog_path = Some(path.into());
}
pub fn settings_set_all_catalog_active(settings: &mut AssetShelfSettings) {
    settings.active_catalog_path = None;
}
pub fn settings_is_active_catalog(settings: &AssetShelfSettings, path: &str) -> bool {
    settings.active_catalog_path.as_deref() == Some(path)
}
pub fn settings_is_all_catalog_active(settings: &AssetShelfSettings) -> bool {
    settings.active_catalog_path.as_deref().map(|p| p.is_empty()).unwrap_or(true)
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetShelf { pub idname: String, pub type_flag: u32,
    pub settings: AssetShelfSettings }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Preferences { pub shelf_enabled_catalogs: Vec<(String, Vec<String>)>,
    pub is_dirty: bool }
pub fn use_enabled_catalogs_from_prefs(shelf: &AssetShelf) -> bool {
    shelf.type_flag & ASSET_SHELF_TYPE_FLAG_STORE_CATALOGS_IN_PREFS != 0
}
pub fn enabled_catalog_paths<'a>(shelf: &'a AssetShelf, prefs: &'a Preferences)
    -> Option<&'a Vec<String>> {
    if use_enabled_catalogs_from_prefs(shelf) {
        prefs.shelf_enabled_catalogs.iter()
            .find(|(id, _)| id == &shelf.idname).map(|(_, paths)| paths)
    } else {
        Some(&shelf.settings.enabled_catalog_paths)
    }
}
pub fn settings_clear_enabled_catalogs(shelf: &mut AssetShelf, prefs: &mut Preferences) {
    if use_enabled_catalogs_from_prefs(shelf) {
        if let Some((_, paths)) = prefs.shelf_enabled_catalogs.iter_mut()
            .find(|(id, _)| id == &shelf.idname) {
            paths.clear();
        }
    } else {
        shelf.settings.enabled_catalog_paths.clear();
    }
}
pub fn settings_is_catalog_path_enabled(shelf: &AssetShelf, prefs: &Preferences,
                                        path: &str) -> bool {
    enabled_catalog_paths(shelf, prefs)
        .map(|paths| paths.iter().any(|p| p == path)).unwrap_or(false)
}
pub fn settings_set_catalog_path_enabled(shelf: &mut AssetShelf, prefs: &mut Preferences,
                                         path: &str) {
    if use_enabled_catalogs_from_prefs(shelf) {
        let entry = match prefs.shelf_enabled_catalogs.iter_mut()
            .find(|(id, _)| id == &shelf.idname) {
            Some(e) => e,
            None => { prefs.shelf_enabled_catalogs.push((shelf.idname.clone(), Vec::new()));
                      prefs.shelf_enabled_catalogs.last_mut().unwrap() }
        };
        if !entry.1.iter().any(|p| p == path) {
            entry.1.push(path.into());
            prefs.is_dirty = true;
        }
    } else if !shelf.settings.enabled_catalog_paths.iter().any(|p| p == path) {
        shelf.settings.enabled_catalog_paths.push(path.into());
    }
}
pub fn settings_foreach_enabled_catalog_path(shelf: &AssetShelf, prefs: &Preferences,
                                             mut f: impl FnMut(&str)) {
    if let Some(paths) = enabled_catalog_paths(shelf, prefs) {
        for p in paths { f(p); }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn valid_ref_fallback() {
        let mut s = AssetShelfSettings { library_ty: ASSET_LIBRARY_CUSTOM,
            custom_library_index: 3, ..Default::default() };
        assert_eq!(settings_ensure_valid_library_ref(&mut s, &[]), (ASSET_LIBRARY_ALL, -1));
    }
    #[test] fn prefs_backed_enabled_catalogs() {
        let mut shelf = AssetShelf { idname: "brushes".into(),
            type_flag: ASSET_SHELF_TYPE_FLAG_STORE_CATALOGS_IN_PREFS,
            settings: AssetShelfSettings::default() };
        let mut prefs = Preferences::default();
        settings_set_catalog_path_enabled(&mut shelf, &mut prefs, "Props");
        assert!(settings_is_catalog_path_enabled(&shelf, &prefs, "Props"));
        assert!(prefs.is_dirty);
        assert!(shelf.settings.enabled_catalog_paths.is_empty());
        settings_clear_enabled_catalogs(&mut shelf, &mut prefs);
        assert!(!settings_is_catalog_path_enabled(&shelf, &prefs, "Props"));
    }
}
