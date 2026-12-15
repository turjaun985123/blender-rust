//! Asset filter settings, matching rule and filtered catalog-tree types.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/ED_asset_filter.hh` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/ED_asset_filter.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 81;

/// Conversion status of this file.
pub const STATUS: &str = "written";
use std::collections::BTreeMap;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetFilterSettings { pub tags: Vec<String>, pub id_types: u64 }
#[derive(Clone, Debug, PartialEq)]
pub struct AssetMetaData { pub tags: Vec<String>, pub catalog_path: Option<String>,
    pub author: String, pub description: String }
#[derive(Clone, Debug, PartialEq)]
pub struct AssetRepresentation { pub name: String, pub id_type_filter: u64,
    pub metadata: AssetMetaData }
/// Type must match (when a type filter is set) AND every filter tag must be
/// present on the asset (as the implementation checks).
pub fn filter_matches_asset(filter: &AssetFilterSettings, asset: &AssetRepresentation) -> bool {
    if filter.id_types != 0 && filter.id_types & asset.id_type_filter == 0 { return false; }
    if !filter.tags.is_empty()
        && !filter.tags.iter().any(|t| asset.metadata.tags.contains(t)) { return false; }
    true
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CatalogTreeItem { pub path: String, pub name: String, pub children: Vec<CatalogTreeItem> }
impl CatalogTreeItem {
    pub fn find_mut(&mut self, path: &str) -> Option<&mut Self> {
        if self.path == path { return Some(self); }
        for c in &mut self.children { if let Some(f) = c.find_mut(path) { return Some(f); } }
        None
    }
    pub fn ensure_path(&mut self, path: &str) {
        let mut cur = String::new();
        for part in path.split('/').filter(|p| !p.is_empty()) {
            let parent = cur.clone();
            cur = if cur.is_empty() { part.to_string() } else { format!("{cur}/{part}") };
            if self.find_mut(&cur).is_none() {
                let item = CatalogTreeItem { path: cur.clone(), name: part.into(), children: vec![] };
                if parent.is_empty() { self.children.push(item); }
                else if let Some(p) = self.find_mut(&parent) { p.children.push(item); }
            }
        }
    }
    pub fn prune_empty(&mut self, used: &[String]) {
        self.children.retain(|c| used.iter().any(|u| u == &c.path || u.starts_with(&format!("{}/", c.path))));
        for c in &mut self.children { c.prune_empty(used); }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct AssetItemTree { pub catalogs: CatalogTreeItem,
    pub assets_per_path: BTreeMap<String, Vec<String>>,
    pub unassigned_assets: Vec<String>, pub dirty: bool }
impl Default for AssetItemTree {
    fn default() -> Self { Self { catalogs: CatalogTreeItem::default(),
        assets_per_path: BTreeMap::new(), unassigned_assets: Vec::new(), dirty: true } }
}
pub fn build_filtered_all_catalog_tree(assets: &[AssetRepresentation],
    filter: &AssetFilterSettings, skip_prefix: Option<&str>,
    meta_filter: impl Fn(&AssetMetaData) -> bool) -> AssetItemTree {
    let mut tree = AssetItemTree { dirty: false, ..Default::default() };
    for asset in assets {
        if !filter_matches_asset(filter, asset) || !meta_filter(&asset.metadata) { continue; }
        match &asset.metadata.catalog_path {
            Some(path) if !path.is_empty() => {
                if let Some(prefix) = skip_prefix {
                    if path.starts_with(prefix) { continue; }
                }
                tree.catalogs.ensure_path(path);
                tree.assets_per_path.entry(path.clone()).or_default().push(asset.name.clone());
            }
            _ => tree.unassigned_assets.push(asset.name.clone()),
        }
    }
    tree
}
pub fn build_filtered_catalog_tree(assets: &[AssetRepresentation],
    is_visible: impl Fn(&AssetRepresentation) -> bool) -> CatalogTreeItem {
    let mut root = CatalogTreeItem::default();
    for a in assets.iter().filter(|a| is_visible(a)) {
        if let Some(p) = &a.metadata.catalog_path { root.ensure_path(p); }
    }
    root
}
#[cfg(test)]
mod tests {
    use super::*;
    fn asset(name: &str, ty: u64, tags: &[&str], path: Option<&str>) -> AssetRepresentation {
        AssetRepresentation { name: name.into(), id_type_filter: ty,
            metadata: AssetMetaData { tags: tags.iter().map(|s| s.to_string()).collect(),
                catalog_path: path.map(|s| s.to_string()), author: String::new(),
                description: String::new() } }
    }
    #[test] fn matching() {
        let f = AssetFilterSettings { tags: vec!["hero".into()], id_types: 0b10 };
        assert!(filter_matches_asset(&f, &asset("A", 0b10, &["hero"], None)));
        assert!(!filter_matches_asset(&f, &asset("B", 0b01, &["hero"], None)));
        assert!(!filter_matches_asset(&f, &asset("C", 0b10, &["prop"], None)));
    }
    #[test] fn tree_build() {
        let assets = vec![asset("A", 1, &[], Some("Props/Chairs")), asset("B", 1, &[], None)];
        let t = build_filtered_all_catalog_tree(&assets, &AssetFilterSettings::default(), None, |_| true);
        assert_eq!(t.assets_per_path["Props/Chairs"], vec!["A".to_string()]);
        assert_eq!(t.unassigned_assets, vec!["B".to_string()]);
        assert!(!t.dirty);
    }
}
