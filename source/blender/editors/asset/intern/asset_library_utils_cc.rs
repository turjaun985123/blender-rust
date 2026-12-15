//! Ensure catalogs in path, user-library reference conversion, library refresh.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_library_utils.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_library_utils.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 85;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CatalogService { pub paths: Vec<String>, pub has_unsaved_changes: bool }
impl CatalogService {
    pub fn find_catalog_by_path(&self, path: &str) -> Option<&String> {
        self.paths.iter().find(|p| p.as_str() == path)
    }
    pub fn create_catalog(&mut self, path: &str) -> String {
        self.paths.push(path.into());
        path.into()
    }
    pub fn tag_has_unsaved_changes(&mut self) { self.has_unsaved_changes = true; }
}
fn library_ensure_catalog(service: &mut CatalogService, path: &str) -> String {
    if let Some(existing) = service.find_catalog_by_path(path) { return existing.clone(); }
    let created = service.create_catalog(path);
    service.tag_has_unsaved_changes();
    created
}
/// Create each hierarchy level manually; returns the deepest catalog path.
pub fn library_ensure_catalogs_in_path(service: &mut CatalogService, path: &str) -> String {
    let mut parent = String::new();
    for component in path.split('/').filter(|c| !c.is_empty()) {
        let full = if parent.is_empty() { component.to_string() }
                   else { format!("{parent}/{component}") };
        library_ensure_catalog(service, &full);
        parent = full;
    }
    parent
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AssetLibraryReference { pub ty: i32, pub custom_library_index: i32 }
pub const ASSET_LIBRARY_ALL: i32 = 2;
pub const ASSET_LIBRARY_CUSTOM: i32 = 100;
pub fn user_library_to_library_ref(user_libraries: &[String], name: &str)
    -> AssetLibraryReference {
    let index = user_libraries.iter().position(|n| n == name).map(|i| i as i32).unwrap_or(-1);
    AssetLibraryReference { ty: ASSET_LIBRARY_CUSTOM, custom_library_index: index }
}
#[derive(Clone, Debug, PartialEq)]
pub enum RefreshAction { ClearList(AssetLibraryReference) }
pub fn refresh_asset_library(library_ref: AssetLibraryReference) -> Vec<RefreshAction> {
    vec![RefreshAction::ClearList(library_ref),
         RefreshAction::ClearList(AssetLibraryReference {
             ty: ASSET_LIBRARY_ALL, custom_library_index: -1 })]
}
pub fn refresh_asset_library_from_asset(owner_ref: Option<AssetLibraryReference>)
    -> Vec<RefreshAction> {
    owner_ref.map(refresh_asset_library).unwrap_or_default()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ensure_hierarchy() {
        let mut s = CatalogService::default();
        let leaf = library_ensure_catalogs_in_path(&mut s, "Props/Chairs/Wood");
        assert_eq!(leaf, "Props/Chairs/Wood");
        assert_eq!(s.paths.len(), 3);
        library_ensure_catalogs_in_path(&mut s, "Props/Chairs/Wood");
        assert_eq!(s.paths.len(), 3);
        assert!(s.has_unsaved_changes);
    }
    #[test] fn refresh_clears_all_too() {
        assert_eq!(refresh_asset_library(AssetLibraryReference {
            ty: ASSET_LIBRARY_CUSTOM, custom_library_index: 0 }).len(), 2);
        assert!(refresh_asset_library_from_asset(None).is_empty());
    }
}
