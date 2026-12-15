//! RegionAssetShelf duplicate/free and blend read/write.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_shelf_regiondata.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_shelf_regiondata.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 100;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetShelfSettings { pub enabled_catalog_paths: Vec<String>,
    pub active_catalog_path: Option<String>, pub search_string: String,
    pub preview_size: i16, pub display_flag: u32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetShelf { pub idname: String, pub settings: AssetShelfSettings,
    pub preferred_row_count: i16 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegionAssetShelf { pub shelves: Vec<AssetShelf>, pub active_index: usize }
impl RegionAssetShelf {
    pub fn active_shelf(&self) -> Option<&AssetShelf> { self.shelves.get(self.active_index) }
}
/// Deep copy (upstream: shallow DNA copy plus duplicated owned strings/lists).
pub fn regiondata_duplicate(data: Option<&RegionAssetShelf>) -> Option<RegionAssetShelf> {
    data.cloned()
}
pub fn regiondata_free(data: &mut Option<RegionAssetShelf>) { *data = None; }
#[derive(Clone, Debug, PartialEq)]
pub enum BlendAction { WriteStruct(String), WriteCatalogPaths(Vec<String>),
    WriteString(Option<String>), ReadCatalogPaths, ReadString }
pub fn settings_blend_write(settings: &AssetShelfSettings) -> Vec<BlendAction> {
    vec![BlendAction::WriteStruct("AssetShelfSettings".into()),
         BlendAction::WriteCatalogPaths(settings.enabled_catalog_paths.clone()),
         BlendAction::WriteString(settings.active_catalog_path.clone())]
}
pub fn regiondata_blend_write(data: &RegionAssetShelf) -> Vec<BlendAction> {
    let mut v = vec![BlendAction::WriteStruct("RegionAssetShelf".into())];
    for shelf in &data.shelves {
        v.push(BlendAction::WriteStruct("AssetShelf".into()));
        v.extend(settings_blend_write(&shelf.settings));
    }
    v
}
pub fn settings_blend_read_data(paths: Vec<String>, active: Option<String>)
    -> AssetShelfSettings {
    AssetShelfSettings { enabled_catalog_paths: paths, active_catalog_path: active,
                         ..Default::default() }
}
pub fn regiondata_blend_read_data(shelves: Vec<AssetShelf>) -> RegionAssetShelf {
    RegionAssetShelf { shelves, active_index: 0 }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn duplicate_is_deep() {
        let mut data = RegionAssetShelf { shelves: vec![AssetShelf {
            idname: "brushes".into(), settings: AssetShelfSettings {
                enabled_catalog_paths: vec!["Props".into()], ..Default::default() },
            preferred_row_count: 1 }], active_index: 0 };
        let copy = regiondata_duplicate(Some(&data)).unwrap();
        data.shelves[0].settings.enabled_catalog_paths.push("Other".into());
        assert_eq!(copy.shelves[0].settings.enabled_catalog_paths.len(), 1);
        let mut slot = Some(copy);
        regiondata_free(&mut slot);
        assert!(slot.is_none());
    }
    #[test] fn blend_write_actions() {
        let data = RegionAssetShelf::default();
        assert_eq!(regiondata_blend_write(&data).len(), 1);
        let s = settings_blend_read_data(vec!["A".into()], Some("A".into()));
        assert_eq!(settings_blend_write(&s).len(), 3);
    }
}
