//! Shelf asset grid: catalog/search filtering, empty hints, online/download overlays, drag controller.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_shelf_asset_view.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_shelf_asset_view.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 553;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: grid-view widget, drag-and-drop and tooltip rendering recorded as layout/drag actions over asset stand-ins";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FileStatus { #[default] Unset, NotOnDisk, Match, NoMatch }
#[derive(Clone, Debug, PartialEq)]
pub struct Asset { pub name: String, pub catalog_path: Option<String>, pub tags: Vec<String>,
    pub is_online: bool, pub file_status: FileStatus, pub local_id: Option<String>,
    pub import_method: Option<String>, pub operator_name: Option<String> }
impl Asset {
    pub fn needs_download(&self) -> bool {
        self.is_online && matches!(self.file_status, FileStatus::NotOnDisk | FileStatus::NoMatch)
    }
    pub fn identifier(&self) -> String { self.name.clone() }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CatalogFilter { pub path: Option<String>, pub include_children: bool }
impl CatalogFilter {
    pub fn matches(&self, asset: &Asset) -> bool {
        match (&self.path, &asset.catalog_path) {
            (None, _) => true,
            (Some(path), Some(asset_path)) => asset_path == path
                || (self.include_children && asset_path.starts_with(&format!("{path}/"))),
            (Some(_), None) => false,
        }
    }
}
/// Case-insensitive substring / wildcard (`*`) match used for shelf search.
pub fn search_matches(filter: &str, name: &str) -> bool {
    if filter.is_empty() { return true; }
    let f = filter.to_ascii_lowercase();
    let n = name.to_ascii_lowercase();
    if !f.contains('*') { return n.contains(&f); }
    let mut rest = n.as_str();
    for part in f.split('*').filter(|p| !p.is_empty()) {
        match rest.find(part) { Some(i) => rest = &rest[i + part.len()..], None => return false }
    }
    true
}
#[derive(Clone, Debug, PartialEq)]
pub struct AssetViewItem { pub asset: Asset, pub drag_enabled: bool }
impl AssetViewItem {
    pub fn disable_asset_drag(&mut self) { self.drag_enabled = false; }
    pub fn overlay_icons(&self) -> Vec<&'static str> {
        let mut v = Vec::new();
        if self.asset.is_online { v.push("ICON_INTERNET"); }
        if self.asset.needs_download() { v.push("ICON_IMPORT"); }
        v
    }
    pub fn on_activate(&self) -> ViewAction {
        if self.asset.needs_download() {
            ViewAction::Operator { idname: "ASSET_OT_asset_download".into(),
                                   asset: self.asset.name.clone() }
        } else if let Some(op) = &self.asset.operator_name {
            ViewAction::Operator { idname: op.clone(), asset: self.asset.name.clone() }
        } else {
            ViewAction::Activate { asset: self.asset.name.clone() }
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetView { pub items: Vec<AssetViewItem>, pub catalog_filter: CatalogFilter,
    pub search_filter: String }
impl AssetView {
    pub fn build_items(&mut self, assets: &[Asset], asset_poll: impl Fn(&Asset) -> bool) {
        self.items = assets.iter()
            .filter(|a| asset_poll(a) && self.catalog_filter.matches(a))
            .map(|a| AssetViewItem { asset: a.clone(), drag_enabled: a.operator_name.is_some() })
            .collect();
    }
    pub fn set_catalog_filter(&mut self, filter: CatalogFilter) { self.catalog_filter = filter; }
    pub fn filtered_items(&self) -> Vec<&AssetViewItem> {
        self.items.iter().filter(|i| search_matches(&self.search_filter, &i.asset.name)).collect()
    }
    pub fn empty_list_hint(&self, has_active_catalog: bool) -> Option<&'static str> {
        if !self.filtered_items().is_empty() { return None; }
        Some(if self.items.is_empty() {
            if has_active_catalog { "No assets in this catalog." } else { "No assets found." }
        } else if has_active_catalog { "No search results in this catalog." }
        else { "No results found." })
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum ViewAction { Operator { idname: String, asset: String },
    Activate { asset: String }, DragStart { asset: String, import_method: String },
    Tooltip { asset: String }, LayoutRow, LayoutColumn, OfflineHint }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetAccess { OnlineAndOffline, OnlyOffline }
pub fn build_asset_view(view: &AssetView, has_active_catalog: bool, access: AssetAccess,
                        any_online_assets: bool) -> Vec<ViewAction> {
    let mut v = vec![ViewAction::LayoutColumn, ViewAction::LayoutRow];
    if let Some(hint) = view.empty_list_hint(has_active_catalog) {
        v.push(ViewAction::Tooltip { asset: hint.into() });
        if access == AssetAccess::OnlyOffline && any_online_assets {
            v.push(ViewAction::OfflineHint);
        }
    }
    v
}
pub fn filter_string_get(search_string: &str) -> String { search_string.trim().to_string() }
#[derive(Clone, Debug, PartialEq)]
pub struct AssetDragController;
impl AssetDragController {
    pub fn on_drag_start(&self, item: &AssetViewItem) -> Option<ViewAction> {
        if !item.drag_enabled { return None; }
        let method = item.asset.import_method.clone().unwrap_or_else(|| "PACK".into());
        Some(ViewAction::DragStart { asset: item.asset.name.clone(), import_method: method })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn asset(name: &str, path: Option<&str>, online: bool) -> Asset {
        Asset { name: name.into(), catalog_path: path.map(|s| s.to_string()), tags: vec![],
            is_online: online, file_status: FileStatus::NotOnDisk, local_id: None,
            import_method: None, operator_name: Some("object.add".into()) }
    }
    #[test] fn filtering_and_hints() {
        let mut view = AssetView { catalog_filter: CatalogFilter {
            path: Some("Props".into()), include_children: true }, ..Default::default() };
        view.build_items(&[asset("Chair", Some("Props/Chairs"), false),
                           asset("Brush", Some("Brushes"), false)], |_| true);
        assert_eq!(view.items.len(), 1);
        view.search_filter = "zzz".into();
        assert_eq!(view.empty_list_hint(true), Some("No search results in this catalog."));
        assert!(search_matches("ch*r", "Chair"));
    }
    #[test] fn download_overlay_and_activate() {
        let item = AssetViewItem { asset: asset("Online", None, true), drag_enabled: true };
        assert!(item.overlay_icons().contains(&"ICON_INTERNET"));
        assert!(matches!(item.on_activate(), ViewAction::Operator { ref idname, .. }
            if idname == "ASSET_OT_asset_download"));
    }
}
