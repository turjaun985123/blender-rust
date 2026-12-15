//! Popup shelves storage, catalog tree activation, popover panel layout and poll.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_shelf_popover.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_shelf_popover.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 307;

/// Conversion status of this file.
pub const STATUS: &str = "written";
pub const ASSET_SHELF_PREVIEW_SIZE_DEFAULT: i32 = 64;
pub const ASSETSHELF_SHOW_NAMES: u32 = 1 << 0;
#[derive(Clone, Debug, PartialEq)]
pub struct AssetShelfType { pub idname: String, pub poll_ok: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShelfSettings { pub library_ty: i32, pub custom_library_index: i32,
    pub active_catalog_path: Option<String>, pub display_flag: u32,
    pub preview_size: i32, pub search_filter: String }
#[derive(Clone, Debug, PartialEq)]
pub struct AssetShelf { pub idname: String, pub type_idname: Option<String>,
    pub settings: ShelfSettings }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StaticPopupShelves { pub popup_shelves: Vec<AssetShelf> }
impl StaticPopupShelves {
    pub fn type_popup_unlink(&mut self, shelf_type: &AssetShelfType) {
        for shelf in &mut self.popup_shelves {
            if shelf.type_idname.as_deref() == Some(shelf_type.idname.as_str()) {
                shelf.type_idname = None;
            }
        }
    }
    pub fn lookup_shelf_for_popup(&self, shelf_type: &AssetShelfType) -> Option<&AssetShelf> {
        for shelf in &self.popup_shelves {
            if shelf.idname == shelf_type.idname {
                if shelf_type.poll_ok { return Some(shelf); }
                break;
            }
        }
        None
    }
    pub fn get_shelf_for_popup(&mut self, shelf_type: &AssetShelfType) -> Option<&AssetShelf> {
        if self.lookup_shelf_for_popup(shelf_type).is_some() {
            let idname = shelf_type.idname.clone();
            return self.popup_shelves.iter().find(|s| s.idname == idname);
        }
        if !shelf_type.poll_ok { return None; }
        self.popup_shelves.push(AssetShelf { idname: shelf_type.idname.clone(),
            type_idname: Some(shelf_type.idname.clone()),
            settings: ShelfSettings { library_ty: 2, custom_library_index: -1,
                active_catalog_path: None, display_flag: ASSETSHELF_SHOW_NAMES,
                preview_size: ASSET_SHELF_PREVIEW_SIZE_DEFAULT, search_filter: String::new() } });
        self.popup_shelves.last()
    }
    pub fn ensure_asset_library_fetched(&self, shelf_type: &AssetShelfType) -> (i32, i32) {
        match self.lookup_shelf_for_popup(shelf_type) {
            Some(shelf) => (shelf.settings.library_ty, shelf.settings.custom_library_index),
            None => (2, -1), // "All" library
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogTreeItem { pub path: String, pub name: String, pub children: Vec<CatalogTreeItem> }
#[derive(Clone, Debug, PartialEq)]
pub enum LayoutAction { Row, CatalogColumn, RightColumn, SearchFilterProp, AssetView,
    TreeView { description: String }, Label(String),
    Panel { idname: String, label: String, description: String } }
pub fn build_catalog_items_recursive(items: &[CatalogTreeItem]) -> Vec<(String, String)> {
    let mut out = vec![("All".into(), String::new())];
    fn walk(items: &[CatalogTreeItem], out: &mut Vec<(String, String)>) {
        for item in items {
            out.push((item.name.clone(), item.path.clone()));
            walk(&item.children, out);
        }
    }
    walk(items, &mut out);
    out
}
pub fn catalog_tree_activate(shelf: &mut AssetShelf, catalog_path: &str) {
    shelf.settings.active_catalog_path =
        if catalog_path.is_empty() { None } else { Some(catalog_path.into()) };
}
pub fn catalog_tree_draw(items: &[CatalogTreeItem]) -> Vec<LayoutAction> {
    if items.is_empty() {
        vec![LayoutAction::Label("No asset catalogs".into())]
    } else {
        vec![LayoutAction::TreeView { description: "asset shelf catalog tree view".into() }]
    }
}
pub fn layout_width_units_clamped(window_width: i32, unit_width: i32) -> i32 {
    if unit_width <= 0 { return 0; }
    (window_width / unit_width).clamp(8, 40)
}
pub fn popover_panel_poll(shelf_type: Option<&AssetShelfType>) -> bool {
    shelf_type.map(|t| t.poll_ok).unwrap_or(false)
}
pub fn popover_panel_draw(has_catalogs: bool) -> Vec<LayoutAction> {
    let mut v = vec![LayoutAction::Row, LayoutAction::CatalogColumn,
                     LayoutAction::RightColumn, LayoutAction::SearchFilterProp,
                     LayoutAction::AssetView];
    if !has_catalogs { v.push(LayoutAction::Label("No asset catalogs".into())); }
    v
}
pub fn popover_panel_register() -> LayoutAction {
    LayoutAction::Panel { idname: "ASSETSHELF_PT_popover_panel".into(),
        label: "Asset Shelf Panel".into(),
        description: "Display an asset shelf in a popover panel".into() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn popup_shelf_lifecycle() {
        let ty = AssetShelfType { idname: "brushes".into(), poll_ok: true };
        let mut storage = StaticPopupShelves::default();
        assert_eq!(storage.ensure_asset_library_fetched(&ty), (2, -1));
        let shelf = storage.get_shelf_for_popup(&ty).unwrap();
        assert_eq!(shelf.settings.preview_size, ASSET_SHELF_PREVIEW_SIZE_DEFAULT);
        assert!(shelf.settings.display_flag & ASSETSHELF_SHOW_NAMES != 0);
        storage.type_popup_unlink(&ty);
        assert!(storage.popup_shelves[0].type_idname.is_none());
    }
    #[test] fn catalog_activation() {
        let ty = AssetShelfType { idname: "x".into(), poll_ok: true };
        let mut storage = StaticPopupShelves::default();
        storage.get_shelf_for_popup(&ty);
        catalog_tree_activate(&mut storage.popup_shelves[0], "Props");
        assert_eq!(storage.popup_shelves[0].settings.active_catalog_path.as_deref(), Some("Props"));
        catalog_tree_activate(&mut storage.popup_shelves[0], "");
        assert!(storage.popup_shelves[0].settings.active_catalog_path.is_none());
    }
}
