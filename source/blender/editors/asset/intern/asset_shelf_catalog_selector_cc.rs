//! Catalog selector tree: enabled-catalog toggles, subtree state, library selector and panel.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_shelf_catalog_selector.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_shelf_catalog_selector.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 249;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogItem { pub path: String, pub name: String, pub children: Vec<CatalogItem>,
    pub enabled: bool }
impl CatalogItem {
    pub fn new(path: &str) -> Self {
        Self { path: path.into(), name: path.rsplit('/').next().unwrap_or(path).into(),
               children: Vec::new(), enabled: false }
    }
    pub fn has_enabled_in_subtree(&self) -> bool {
        self.enabled || self.children.iter().any(|c| c.has_enabled_in_subtree())
    }
    pub fn find_mut(&mut self, path: &str) -> Option<&mut Self> {
        if self.path == path { return Some(self); }
        for c in &mut self.children { if let Some(f) = c.find_mut(path) { return Some(f); } }
        None
    }
    pub fn collect_enabled(&self, out: &mut Vec<String>) {
        if self.enabled { out.push(self.path.clone()); }
        for c in &self.children { c.collect_enabled(out); }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetCatalogSelectorTree { pub roots: Vec<CatalogItem> }
impl AssetCatalogSelectorTree {
    pub fn build(catalog_paths: &[String], enabled_paths: &[String]) -> Self {
        let mut tree = Self::default();
        for path in catalog_paths {
            tree.ensure_path(path);
        }
        for path in enabled_paths {
            if let Some(item) = tree.find_mut(path) { item.enabled = true; }
        }
        tree
    }
    fn ensure_path(&mut self, path: &str) {
        let mut cur = String::new();
        for part in path.split('/').filter(|p| !p.is_empty()) {
            let parent = cur.clone();
            cur = if cur.is_empty() { part.into() } else { format!("{cur}/{part}") };
            if self.find_mut(&cur).is_none() {
                let item = CatalogItem::new(&cur);
                if parent.is_empty() { self.roots.push(item); }
                else if let Some(p) = self.find_mut(&parent) { p.children.push(item); }
            }
        }
    }
    pub fn find_mut(&mut self, path: &str) -> Option<&mut CatalogItem> {
        for r in &mut self.roots { if let Some(f) = r.find_mut(path) { return Some(f); } }
        None
    }
    pub fn toggle(&mut self, path: &str) -> bool {
        match self.find_mut(path) { Some(i) => { i.enabled = !i.enabled; i.enabled }
                                     None => false }
    }
    pub fn update_shelf_settings_from_enabled_catalogs(&self) -> Vec<String> {
        let mut out = Vec::new();
        for r in &self.roots { r.collect_enabled(&mut out); }
        out
    }
    pub fn is_empty(&self) -> bool { self.roots.is_empty() }
}
#[derive(Clone, Debug, PartialEq)]
pub enum LayoutAction { Row, LibrarySelector, OperatorButton { idname: String, icon: String },
    TreeView { description: String }, Label(String), Panel { idname: String, label: String } }
pub fn library_selector_draw() -> Vec<LayoutAction> {
    vec![LayoutAction::Row, LayoutAction::LibrarySelector,
         LayoutAction::OperatorButton { idname: "ASSET_OT_library_refresh".into(),
                                        icon: "ICON_FILE_REFRESH".into() }]
}
pub fn catalog_selector_panel_draw(tree: &AssetCatalogSelectorTree) -> Vec<LayoutAction> {
    let mut v = library_selector_draw();
    if tree.is_empty() {
        v.push(LayoutAction::Label("No asset catalogs".into()));
    } else {
        v.push(LayoutAction::TreeView { description: "asset catalog tree view".into() });
    }
    v
}
pub fn catalog_selector_panel_register() -> LayoutAction {
    LayoutAction::Panel { idname: "ASSETSHELF_PT_catalog_selector".into(),
                          label: "Catalog Selector".into() }
}
pub const TOGGLE_DESCRIPTION: &str = "Toggle catalog visibility in the asset shelf";
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn tree_toggle_and_collect() {
        let paths = vec!["Props".into(), "Props/Chairs".into(), "Brushes".into()];
        let mut tree = AssetCatalogSelectorTree::build(&paths, &["Props/Chairs".into()]);
        assert_eq!(tree.update_shelf_settings_from_enabled_catalogs(),
                   vec!["Props/Chairs".to_string()]);
        assert!(tree.roots[0].has_enabled_in_subtree());
        assert!(tree.toggle("Brushes"));
        assert_eq!(tree.update_shelf_settings_from_enabled_catalogs().len(), 2);
        assert!(matches!(catalog_selector_panel_draw(&tree).last(),
                         Some(LayoutAction::TreeView { .. })));
    }
}
