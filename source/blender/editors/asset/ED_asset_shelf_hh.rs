//! Asset-shelf region/type/popup API declarations and tile geometry.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/ED_asset_shelf.hh` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/ED_asset_shelf.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 121;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RegionKind { #[default] Shelf, ShelfHeader }
#[derive(Clone, Debug, PartialEq)]
pub struct AssetShelfSettings { pub display_size: i32, pub search_filter: String,
    pub active_catalog_path: Option<String> }
impl Default for AssetShelfSettings {
    fn default() -> Self { Self { display_size: 64, search_filter: String::new(),
                                  active_catalog_path: None } }
}
pub const TILE_PADDING: i32 = 4;
pub const TILE_LABEL_HEIGHT: i32 = 18;
pub fn tile_width(settings: &AssetShelfSettings) -> i32 {
    settings.display_size.max(16) + TILE_PADDING * 2
}
pub fn tile_height(settings: &AssetShelfSettings) -> i32 {
    settings.display_size.max(16) + TILE_LABEL_HEIGHT + TILE_PADDING * 2
}
pub fn region_prefsizey() -> i32 { tile_height(&AssetShelfSettings::default()) }
pub fn header_region_size() -> i32 { 28 }
/// Snap region size to whole tile rows.
pub fn region_snap(size: i32, axis: i32, settings: &AssetShelfSettings) -> i32 {
    let unit = if axis == 0 { tile_width(settings) } else { tile_height(settings) };
    if unit <= 0 { return size; }
    ((size + unit / 2) / unit).max(1) * unit
}
#[derive(Clone, Debug, PartialEq)]
pub struct AssetShelfType { pub idname: String, pub space_type: i32,
    pub poll_ok: bool, pub asset_id_types: Vec<String> }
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
pub fn type_poll_for_popup(ty: Option<&AssetShelfType>) -> bool {
    // Popups ignore space type.
    ty.map(|t| t.poll_ok).unwrap_or(false)
}
pub fn type_poll_for_space_type(ty: &AssetShelfType, space_type: i32) -> bool {
    ty.poll_ok && ty.space_type == space_type
}
pub fn type_asset_poll(ty: &AssetShelfType, asset_id_type: &str) -> bool {
    ty.asset_id_types.is_empty() || ty.asset_id_types.iter().any(|t| t == asset_id_type)
}
#[derive(Clone, Debug, PartialEq)]
pub enum ShelfAction { RegionInit(RegionKind), RegionFree, RegionLayout, RegionDraw,
    HeaderLayout, BlendRead, BlendWrite, PopupUnlink(String), FetchLibrary(String),
    ShowCatalogInVisibleShelves(String), MessageSubscribe, ListenRedraw }
pub fn regions_poll(space_has_shelf: bool, shelf_type_registered: bool) -> bool {
    space_has_shelf && shelf_type_registered
}
pub fn region_lifecycle(kind: RegionKind) -> Vec<ShelfAction> {
    match kind {
        RegionKind::Shelf => vec![ShelfAction::RegionInit(kind), ShelfAction::RegionLayout,
                                  ShelfAction::RegionDraw],
        RegionKind::ShelfHeader => vec![ShelfAction::RegionInit(kind), ShelfAction::HeaderLayout],
    }
}
pub fn context_member(member: &str) -> Option<&'static str> {
    match member { "asset_shelf" => Some("AssetShelf"),
                   "asset_library_reference" => Some("AssetLibraryReference"),
                   "search_filter" => Some("String"), _ => None }
}
pub fn show_catalog_in_visible_shelves(catalog_path: &str) -> ShelfAction {
    ShelfAction::ShowCatalogInVisibleShelves(catalog_path.into())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn tiles_and_snap() {
        let s = AssetShelfSettings::default();
        assert_eq!(tile_width(&s), 72);
        assert_eq!(region_snap(100, 1, &s) % tile_height(&s), 0);
    }
    #[test] fn registry() {
        let mut r = ShelfTypeRegistry::default();
        r.type_register(AssetShelfType { idname: "brushes".into(), space_type: 1,
            poll_ok: true, asset_id_types: vec!["BR".into()] });
        assert!(type_asset_poll(r.type_find_from_idname("brushes").unwrap(), "BR"));
        assert!(r.type_unregister("brushes"));
    }
}
