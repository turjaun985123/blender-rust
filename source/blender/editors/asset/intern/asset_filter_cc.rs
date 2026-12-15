//! Filter matching (all tags), filtered catalog tree and all-catalog item tree building.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_filter.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_filter.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 190;

/// Conversion status of this file.
pub const STATUS: &str = "written";
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetFilterSettings { pub tags: Vec<String>, pub id_types: u64 }
#[derive(Clone, Debug, PartialEq)]
pub struct Asset { pub name: String, pub id_type_filter: u64, pub tags: Vec<String>,
    pub catalog_id: Option<String> }
/// Every filter tag must be present on the asset; the type must be in the
/// type filter when one is set.
pub fn filter_matches_asset(filter: &AssetFilterSettings, asset: &Asset) -> bool {
    if filter.id_types != 0 && filter.id_types & asset.id_type_filter == 0 { return false; }
    filter.tags.iter().all(|t| asset.tags.contains(t))
}
#[derive(Clone, Debug, PartialEq)]
pub struct Catalog { pub id: String, pub path: String }
pub fn catalog_path_skipped_prefix(full_path: &str, skip_prefix: Option<&str>) -> String {
    if let Some(prefix) = skip_prefix {
        if let Some(rest) = full_path.strip_prefix(prefix) {
            if let Some(stripped) = rest.strip_prefix('/') { return stripped.to_string(); }
        }
    }
    full_path.to_string()
}
/// Paths of catalogs containing at least one visible asset, in tree order.
pub fn build_filtered_catalog_tree(catalogs: &[Catalog], assets: &[Asset],
    is_visible: impl Fn(&Asset) -> bool) -> Vec<String> {
    let mut known = BTreeSet::new();
    for asset in assets.iter().filter(|a| is_visible(a)) {
        if let Some(cid) = &asset.catalog_id {
            if let Some(cat) = catalogs.iter().find(|c| &c.id == cid) {
                known.insert(cat.path.clone());
            }
        }
    }
    catalogs.iter().filter(|c| known.contains(&c.path)).map(|c| c.path.clone()).collect()
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetItemTree { pub catalog_paths: Vec<String>,
    pub assets_per_path: BTreeMap<String, Vec<String>>,
    pub unassigned_assets: Vec<String>, pub dirty: bool }
pub fn build_filtered_all_catalog_tree(catalogs: &[Catalog], assets: &[Asset],
    filter: &AssetFilterSettings, loading_finished: bool, skip_prefix: Option<&str>,
    meta_filter: impl Fn(&Asset) -> bool) -> AssetItemTree {
    let mut tree = AssetItemTree { dirty: !loading_finished, ..Default::default() };
    for asset in assets {
        if !filter_matches_asset(filter, asset) || !meta_filter(asset) { continue; }
        let catalog = asset.catalog_id.as_ref()
            .and_then(|cid| catalogs.iter().find(|c| &c.id == cid));
        match catalog {
            None => tree.unassigned_assets.push(asset.name.clone()),
            Some(cat) => {
                let path = catalog_path_skipped_prefix(&cat.path, skip_prefix);
                if path.is_empty() || path == "/" {
                    tree.unassigned_assets.push(asset.name.clone());
                } else {
                    tree.assets_per_path.entry(path).or_default().push(asset.name.clone());
                }
            }
        }
    }
    // Only catalogs that (after prefix skipping) hold assets appear in the tree.
    for cat in catalogs {
        let path = catalog_path_skipped_prefix(&cat.path, skip_prefix);
        if tree.assets_per_path.contains_key(&path) && !tree.catalog_paths.contains(&path) {
            tree.catalog_paths.push(path);
        }
    }
    tree
}
#[cfg(test)]
mod tests {
    use super::*;
    fn asset(name: &str, tags: &[&str], cat: Option<&str>) -> Asset {
        Asset { name: name.into(), id_type_filter: 1,
            tags: tags.iter().map(|s| s.to_string()).collect(),
            catalog_id: cat.map(|s| s.to_string()) }
    }
    #[test] fn all_tags_required() {
        let f = AssetFilterSettings { tags: vec!["a".into(), "b".into()], id_types: 0 };
        assert!(filter_matches_asset(&f, &asset("X", &["a", "b", "c"], None)));
        assert!(!filter_matches_asset(&f, &asset("Y", &["a"], None)));
    }
    #[test] fn skip_prefix_and_unassigned() {
        let cats = vec![Catalog { id: "1".into(), path: "Essentials/Brushes".into() },
                        Catalog { id: "2".into(), path: "Essentials".into() }];
        let assets = vec![asset("A", &[], Some("1")), asset("B", &[], Some("2")),
                          asset("C", &[], Some("missing")), asset("D", &[], None)];
        let t = build_filtered_all_catalog_tree(&cats, &assets,
            &AssetFilterSettings::default(), true, Some("Essentials"), |_| true);
        assert_eq!(t.assets_per_path["Brushes"], vec!["A".to_string()]);
        assert_eq!(t.unassigned_assets.len(), 3);
        assert_eq!(t.catalog_paths, vec!["Brushes".to_string()]);
    }
}
