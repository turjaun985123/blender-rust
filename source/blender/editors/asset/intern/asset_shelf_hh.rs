//! Internal shelf declarations: panels, regiondata, settings helpers.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_shelf.hh` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_shelf.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 96;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Debug, PartialEq)]
pub struct PanelType { pub idname: &'static str, pub label: &'static str,
    pub region_type: &'static str }
pub fn catalog_selector_panel_register() -> PanelType {
    PanelType { idname: "ASSETSHELF_PT_catalog_selector", label: "Catalog Selector",
                region_type: "RGN_TYPE_ASSET_SHELF_HEADER" }
}
pub fn popover_panel_register() -> PanelType {
    PanelType { idname: "ASSETSHELF_PT_popover_panel", label: "Asset Shelf Panel",
                region_type: "RGN_TYPE_ASSET_SHELF" }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetShelfSettings { pub library_ty: i32, pub custom_library_index: i32,
    pub enabled_catalog_paths: Vec<String>, pub active_catalog_path: Option<String>,
    pub search_string: String, pub preview_size: i16, pub display_flag: u32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetShelf { pub type_idname: String, pub settings: AssetShelfSettings,
    pub preferred_row_count: i16 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegionAssetShelf { pub shelves: Vec<AssetShelf>, pub active_index: usize }
impl RegionAssetShelf {
    pub fn active_shelf(&self) -> Option<&AssetShelf> { self.shelves.get(self.active_index) }
}
pub fn regiondata_duplicate(data: &RegionAssetShelf) -> RegionAssetShelf { data.clone() }
pub fn regiondata_free(data: &mut Option<RegionAssetShelf>) { *data = None; }
#[derive(Clone, Debug, PartialEq)]
pub enum BlendAction { WriteString(String), WriteCatalogPaths(Vec<String>),
    ReadString, ReadCatalogPaths }
pub fn settings_blend_write(settings: &AssetShelfSettings) -> Vec<BlendAction> {
    vec![BlendAction::WriteCatalogPaths(settings.enabled_catalog_paths.clone()),
         BlendAction::WriteString(settings.active_catalog_path.clone().unwrap_or_default())]
}
pub fn settings_blend_read_data(paths: Vec<String>, active: String) -> AssetShelfSettings {
    AssetShelfSettings { enabled_catalog_paths: paths,
        active_catalog_path: if active.is_empty() { None } else { Some(active) },
        ..Default::default() }
}
pub fn regiondata_blend_write(data: &RegionAssetShelf) -> Vec<BlendAction> {
    data.shelves.iter().flat_map(|s| settings_blend_write(&s.settings)).collect()
}
/// Fall back to the "All" library when the reference points at a deleted one.
pub fn settings_ensure_valid_library_ref(settings: &mut AssetShelfSettings,
                                         custom_library_count: i32) -> (i32, i32) {
    if settings.library_ty == 100
        && (settings.custom_library_index < 0
            || settings.custom_library_index >= custom_library_count) {
        settings.library_ty = 2;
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
pub fn settings_is_catalog_path_enabled(settings: &AssetShelfSettings, path: &str) -> bool {
    settings.enabled_catalog_paths.iter().any(|p| p == path)
}
pub fn settings_set_catalog_path_enabled(settings: &mut AssetShelfSettings, path: &str,
                                         enabled: bool) {
    if enabled {
        if !settings_is_catalog_path_enabled(settings, path) {
            settings.enabled_catalog_paths.push(path.into());
        }
    } else {
        settings.enabled_catalog_paths.retain(|p| p != path);
    }
}
pub fn settings_clear_enabled_catalogs(settings: &mut AssetShelfSettings) {
    settings.enabled_catalog_paths.clear();
}
pub fn settings_foreach_enabled_catalog_path(settings: &AssetShelfSettings,
                                             mut f: impl FnMut(&str)) {
    for p in &settings.enabled_catalog_paths { f(p); }
}
#[derive(Clone, Debug, PartialEq)]
pub enum ShelfAction { SendRedrawNotifier, LibrarySelectorDraw, BuildAssetView }
pub fn send_redraw_notifier() -> ShelfAction { ShelfAction::SendRedrawNotifier }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn settings_helpers() {
        let mut s = AssetShelfSettings { library_ty: 100, custom_library_index: 5,
            ..Default::default() };
        assert_eq!(settings_ensure_valid_library_ref(&mut s, 2), (2, -1));
        settings_set_catalog_path_enabled(&mut s, "Props", true);
        settings_set_catalog_path_enabled(&mut s, "Props", true);
        assert_eq!(s.enabled_catalog_paths.len(), 1);
        settings_set_active_catalog(&mut s, "Props");
        assert!(settings_is_active_catalog(&s, "Props"));
        settings_set_all_catalog_active(&mut s);
        assert!(settings_is_all_catalog_active(&s));
    }
    #[test] fn panels() {
        assert_eq!(catalog_selector_panel_register().idname, "ASSETSHELF_PT_catalog_selector");
        assert_eq!(popover_panel_register().idname, "ASSETSHELF_PT_popover_panel");
    }
}
