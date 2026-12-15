//! Asset shelf types, regions, header tabs, tile geometry, blend IO and context.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_shelf.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_shelf.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 999;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: region draw/layout, View2D and header widget rendering recorded as actions; type registry, region lifecycle, snapping and context modeled";
#[derive(Clone, Debug, PartialEq)]
pub struct AssetShelfType { pub idname: String, pub space_type: i32, pub flag: u32,
    pub poll_ok: bool, pub asset_id_types: Vec<String> }
pub const ASSET_SHELF_TYPE_FLAG_DEFAULT_VISIBLE: u32 = 1 << 0;
pub const ASSET_SHELF_TYPE_FLAG_STORE_CATALOGS_IN_PREFS: u32 = 1 << 1;
pub const ASSET_SHELF_PREVIEW_SIZE_DEFAULT: i32 = 64;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShelfTypeRegistry { pub types: Vec<AssetShelfType> }
impl ShelfTypeRegistry {
    pub fn type_register(&mut self, ty: AssetShelfType) {
        self.types.retain(|t| t.idname != ty.idname);
        self.types.push(ty);
    }
    pub fn type_unregister(&mut self, idname: &str) -> bool {
        let n = self.types.len(); self.types.retain(|t| t.idname != idname);
        self.types.len() != n
    }
    pub fn type_find_from_idname(&self, idname: &str) -> Option<&AssetShelfType> {
        self.types.iter().find(|t| t.idname == idname)
    }
}
pub fn type_poll_no_spacetype_check(ty: Option<&AssetShelfType>) -> bool {
    ty.map(|t| t.poll_ok).unwrap_or(false)
}
pub fn type_poll_for_popup(ty: Option<&AssetShelfType>) -> bool {
    type_poll_no_spacetype_check(ty)
}
pub fn type_asset_poll(ty: &AssetShelfType, asset_id_type: &str) -> bool {
    ty.asset_id_types.is_empty() || ty.asset_id_types.iter().any(|t| t == asset_id_type)
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetShelfSettings { pub preview_size: i32, pub show_labels: bool,
    pub active_catalog_path: Option<String>, pub enabled_catalog_paths: Vec<String>,
    pub search_filter: String }
#[derive(Clone, Debug, PartialEq)]
pub struct AssetShelf { pub type_idname: String, pub settings: AssetShelfSettings,
    pub preferred_row_count: i16, pub visible: bool }
pub fn create_shelf_from_type(ty: &AssetShelfType) -> AssetShelf {
    AssetShelf { type_idname: ty.idname.clone(),
        settings: AssetShelfSettings { preview_size: ASSET_SHELF_PREVIEW_SIZE_DEFAULT,
            show_labels: true, ..Default::default() },
        preferred_row_count: 1,
        visible: ty.flag & ASSET_SHELF_TYPE_FLAG_DEFAULT_VISIBLE != 0 }
}
pub fn ensure_shelf_has_type<'a>(shelf: &AssetShelf, registry: &'a ShelfTypeRegistry)
    -> Option<&'a AssetShelfType> {
    registry.type_find_from_idname(&shelf.type_idname)
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegionAssetShelf { pub shelves: Vec<AssetShelf>, pub active_index: usize }
impl RegionAssetShelf {
    pub fn active_shelf(&self) -> Option<&AssetShelf> { self.shelves.get(self.active_index) }
    pub fn activate_shelf(&mut self, type_idname: &str, registry: &ShelfTypeRegistry) -> bool {
        if let Some(i) = self.shelves.iter().position(|s| s.type_idname == type_idname) {
            self.active_index = i; return true;
        }
        match registry.type_find_from_idname(type_idname) {
            Some(ty) => { self.shelves.push(create_shelf_from_type(ty));
                          self.active_index = self.shelves.len() - 1; true }
            None => false,
        }
    }
}
pub fn region_duplicate(data: &RegionAssetShelf) -> RegionAssetShelf { data.clone() }
pub fn preview_tile_size_x(preview_size: i32) -> i32 { preview_size.max(16) + 8 }
pub fn preview_tile_size_y(preview_size: i32) -> i32 { preview_size.max(16) + 26 }
pub fn preview_tile_size_y_no_label(preview_size: i32) -> i32 { preview_size.max(16) + 8 }
pub fn tile_width(settings: &AssetShelfSettings) -> i32 {
    preview_tile_size_x(settings.preview_size)
}
pub fn tile_height(settings: &AssetShelfSettings) -> i32 {
    if settings.show_labels { preview_tile_size_y(settings.preview_size) }
    else { preview_tile_size_y_no_label(settings.preview_size) }
}
pub fn asset_shelf_default_tile_height() -> i32 {
    preview_tile_size_x(ASSET_SHELF_PREVIEW_SIZE_DEFAULT)
}
pub fn main_region_padding_y() -> i32 { 4 }
pub fn main_region_padding_x() -> i32 { main_region_padding_y() }
pub fn region_prefsizey() -> i32 { asset_shelf_default_tile_height() + 2 * main_region_padding_y() }
pub fn header_region_size() -> i32 { 28 }
pub fn calculate_row_count(region_height_scaled: i32, tile_draw_height: i32) -> i32 {
    if tile_draw_height <= 0 { return 1; }
    ((region_height_scaled - 2 * main_region_padding_y()) / tile_draw_height).max(1)
}
pub fn region_height_for_rows(row_count: i32, tile_draw_height: i32) -> i32 {
    row_count.max(1) * tile_draw_height + 2 * main_region_padding_y()
}
pub fn region_snap(size: i32, axis: i32, settings: &AssetShelfSettings, ui_scale: f32) -> i32 {
    if axis != 1 { return size; }
    let tile = (tile_height(settings) as f32 / ui_scale.max(0.01)) as i32;
    let rows = calculate_row_count((size as f32 * ui_scale) as i32, tile_height(settings));
    let _ = tile;
    region_height_for_rows(rows, tile_height(settings))
}
pub fn region_on_user_resize(shelf: &mut AssetShelf, region_height: i32) {
    shelf.preferred_row_count =
        calculate_row_count(region_height, tile_height(&shelf.settings)) as i16;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notifier { RegionsAssetShelf, SpaceAssetParams, Other }
#[derive(Clone, Debug, PartialEq)]
pub enum ShelfAction { SendRedrawNotifier, RegionInit, RegionFree, RegionLayout,
    RegionDraw, HeaderDraw, MessageSubscribe, BlendRead, BlendWrite, TabButton(String),
    SearchFilterProp, CatalogSelectorPanel, DisplayPanel, SettingsHeader }
pub fn send_redraw_notifier() -> ShelfAction { ShelfAction::SendRedrawNotifier }
pub fn regions_poll(space_has_shelf_region: bool, shelf_type: Option<&AssetShelfType>,
                    space_type: i32) -> bool {
    space_has_shelf_region && shelf_type
        .map(|t| t.poll_ok && t.space_type == space_type).unwrap_or(false)
}
pub fn region_listen(notifier: Notifier) -> Vec<ShelfAction> {
    if notifier == Notifier::RegionsAssetShelf { vec![ShelfAction::RegionDraw] } else { Vec::new() }
}
pub fn header_region_listen(notifier: Notifier) -> Vec<ShelfAction> {
    if notifier == Notifier::RegionsAssetShelf { vec![ShelfAction::HeaderDraw] } else { Vec::new() }
}
pub fn region_lifecycle() -> Vec<ShelfAction> {
    vec![ShelfAction::RegionInit, ShelfAction::MessageSubscribe,
         ShelfAction::RegionLayout, ShelfAction::RegionDraw]
}
pub fn header_region_lifecycle() -> Vec<ShelfAction> {
    vec![ShelfAction::RegionInit, ShelfAction::HeaderDraw]
}
pub fn region_blend_io(write: bool) -> ShelfAction {
    if write { ShelfAction::BlendWrite } else { ShelfAction::BlendRead }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogTab { pub label: String, pub path: Option<String>, pub pushed: bool }
pub fn add_catalog_tabs(shelf: &AssetShelf) -> Vec<CatalogTab> {
    let mut tabs = vec![CatalogTab { label: "All".into(), path: None,
        pushed: shelf.settings.active_catalog_path.is_none() }];
    for path in &shelf.settings.enabled_catalog_paths {
        tabs.push(CatalogTab {
            label: path.rsplit('/').next().unwrap_or(path).into(),
            path: Some(path.clone()),
            pushed: shelf.settings.active_catalog_path.as_deref() == Some(path.as_str()) });
    }
    tabs
}
pub fn asset_shelf_header_draw(shelf: &AssetShelf) -> Vec<ShelfAction> {
    let mut v: Vec<ShelfAction> = add_catalog_tabs(shelf).into_iter()
        .map(|t| ShelfAction::TabButton(t.label)).collect();
    v.push(ShelfAction::SearchFilterProp);
    v.push(ShelfAction::SettingsHeader);
    v
}
#[derive(Clone, Debug, PartialEq)]
pub struct RegionTypeDef { pub idname: &'static str, pub space_type: i32,
    pub panels: Vec<&'static str> }
pub fn types_register(space_type: i32) -> Vec<RegionTypeDef> {
    vec![
        RegionTypeDef { idname: "RGN_TYPE_ASSET_SHELF", space_type,
            panels: vec!["ASSETSHELF_PT_catalog_selector", "ASSETSHELF_PT_display"] },
        RegionTypeDef { idname: "RGN_TYPE_ASSET_SHELF_HEADER", space_type,
            panels: vec!["ASSETSHELF_HT_settings"] },
    ]
}
pub fn type_unlink(registry: &mut ShelfTypeRegistry, idname: &str) -> bool {
    registry.type_unregister(idname)
}
pub fn show_catalog_in_visible_shelves(shelves: &mut [AssetShelf], catalog_path: &str) {
    for shelf in shelves.iter_mut().filter(|s| s.visible) {
        if !shelf.settings.enabled_catalog_paths.iter().any(|p| p == catalog_path) {
            shelf.settings.enabled_catalog_paths.push(catalog_path.into());
        }
        shelf.settings.active_catalog_path = Some(catalog_path.into());
    }
}
pub fn context_member(member: &str, has_active_shelf: bool) -> Option<&'static str> {
    if !has_active_shelf { return None; }
    match member { "asset_shelf" => Some("AssetShelf"),
                   "asset_library_reference" => Some("AssetLibraryReference"),
                   "search_filter" => Some("String"), _ => None }
}
pub fn active_shelf_from_area<'a>(regions: &'a [RegionAssetShelf]) -> Option<&'a AssetShelf> {
    regions.iter().find_map(|r| r.active_shelf())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn ty() -> AssetShelfType {
        AssetShelfType { idname: "brushes".into(), space_type: 1,
            flag: ASSET_SHELF_TYPE_FLAG_DEFAULT_VISIBLE, poll_ok: true,
            asset_id_types: vec!["BR".into()] }
    }
    #[test] fn registry_and_activation() {
        let mut reg = ShelfTypeRegistry::default();
        reg.type_register(ty());
        let mut region = RegionAssetShelf::default();
        assert!(region.activate_shelf("brushes", &reg));
        assert!(region.active_shelf().unwrap().visible);
        assert!(!region.activate_shelf("missing", &reg));
    }
    #[test] fn geometry_and_tabs() {
        let shelf = create_shelf_from_type(&ty());
        assert_eq!(tile_width(&shelf.settings), 72);
        assert!(region_prefsizey() > asset_shelf_default_tile_height());
        assert_eq!(calculate_row_count(200, 90), 2);
        assert_eq!(add_catalog_tabs(&shelf)[0].label, "All");
        assert_eq!(types_register(1).len(), 2);
    }
}
