// Rust port of upstream Blender file `source/blender/blenkernel/BKE_asset.hh` (commit 7d892b4e).
// Asset metadata: catalogs, tags, weak references, catalog paths.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_asset.hh";
pub const ORIGINAL_LINES: u32 = 108;
pub const STATUS: &str = "written-partial: AssetMetaData reduced to catalog/tags/idprops; blend write/read are in-memory placeholders, preview lookup returns stored preview";

use std::collections::HashMap;
/// UUID (DNA `bUUID`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BUuid(pub [u8; 16]);
impl BUuid {
    pub fn is_nil(&self) -> bool { self.0 == [0; 16] }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetTag { pub name: String }
/// ID property stand-in (name + string value).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IdProperty { pub name: String, pub value: String }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PreviewImage { pub width: u32, pub height: u32, pub pixels: Vec<u8> }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetMetaData {
    pub catalog_id: BUuid,
    pub catalog_simple_name: String,
    pub author: String,
    pub description: String,
    pub license: String,
    pub copyright: String,
    pub tags: Vec<AssetTag>,
    pub id_properties: Vec<IdProperty>,
    pub preview: Option<PreviewImage>,
}
/// Weak reference to an asset in another file (DNA `AssetWeakReference`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetWeakReference {
    pub asset_library_identifier: String,
    pub relative_asset_identifier: String,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetLibraryReference {
    pub library_type: i8,
    pub custom_library_index: i32,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Id { pub name: String, pub asset_data: Option<Box<AssetMetaData>>,
    pub weak_references: Vec<AssetWeakReference> }
#[derive(Clone, Debug, Default)]
pub struct Main { pub ids: Vec<Id> }

pub type PreSaveFn = fn(usize, &mut AssetMetaData);
pub type OnMarkAssetFn = fn(usize, &mut AssetMetaData);
pub type OnClearAssetDataFn = fn(usize, &mut AssetMetaData);
/// Per-type asset callbacks.
#[derive(Clone, Copy, Debug, Default)]
pub struct AssetTypeInfo {
    /// For local assets, executed before the file is saved.
    pub pre_save_fn: Option<PreSaveFn>,
    pub on_mark_asset_fn: Option<OnMarkAssetFn>,
    /// Called when a local asset is cleared of asset data but stays
    /// available, i.e. turned back into a normal data-block.
    pub on_clear_asset_fn: Option<OnClearAssetDataFn>,
}

pub fn bke_asset_metadata_create() -> AssetMetaData { AssetMetaData::default() }
pub fn bke_asset_metadata_free(asset_data: &mut Option<Box<AssetMetaData>>) { *asset_data = None; }
pub fn bke_asset_metadata_copy(source: &AssetMetaData) -> AssetMetaData { source.clone() }

pub struct AssetTagEnsureResult<'a> {
    pub tag: &'a AssetTag,
    /// False if a tag of this name was already present.
    pub is_new: bool,
}
pub fn bke_asset_metadata_tag_add<'a>(asset_data: &'a mut AssetMetaData, name: &str) -> &'a AssetTag {
    asset_data.tags.push(AssetTag { name: name.to_owned() });
    asset_data.tags.last().unwrap()
}
pub fn bke_asset_metadata_tag_ensure<'a>(asset_data: &'a mut AssetMetaData, name: &str) -> AssetTagEnsureResult<'a> {
    if let Some(i) = asset_data.tags.iter().position(|t| t.name == name) {
        return AssetTagEnsureResult { tag: &asset_data.tags[i], is_new: false };
    }
    AssetTagEnsureResult { tag: bke_asset_metadata_tag_add(asset_data, name), is_new: true }
}
pub fn bke_asset_metadata_tag_remove(asset_data: &mut AssetMetaData, tag_name: &str) {
    asset_data.tags.retain(|t| t.name != tag_name);
}
pub fn bke_asset_metadata_catalog_id_clear(asset_data: &mut AssetMetaData) {
    asset_data.catalog_id = BUuid::default();
    asset_data.catalog_simple_name.clear();
}
pub fn bke_asset_metadata_catalog_id_set(asset_data: &mut AssetMetaData, catalog_id: BUuid, catalog_simple_name: &str) {
    asset_data.catalog_id = catalog_id;
    asset_data.catalog_simple_name = catalog_simple_name.to_owned();
}
pub fn bke_asset_library_reference_init_default(library_ref: &mut AssetLibraryReference) {
    *library_ref = AssetLibraryReference { library_type: 0, custom_library_index: -1 };
}
pub fn bke_asset_metadata_idprop_ensure(asset_data: &mut AssetMetaData, prop: IdProperty) {
    if let Some(slot) = asset_data.id_properties.iter_mut().find(|p| p.name == prop.name) {
        *slot = prop;
    } else { asset_data.id_properties.push(prop); }
}
pub fn bke_asset_metadata_idprop_find<'a>(asset_data: &'a AssetMetaData, name: &str) -> Option<&'a IdProperty> {
    asset_data.id_properties.iter().find(|p| p.name == name)
}
pub fn bke_asset_metadata_preview_get_from_id<'a>(
    asset_data: &'a AssetMetaData, _owner_id: &Id,
) -> Option<&'a PreviewImage> {
    asset_data.preview.as_ref()
}
/// Placeholder serialization: tag names + catalog name, length-prefixed.
pub fn bke_asset_metadata_write(asset_data: &AssetMetaData) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&asset_data.catalog_id.0);
    for s in std::iter::once(&asset_data.catalog_simple_name)
        .chain(asset_data.tags.iter().map(|t| &t.name)) {
        out.extend_from_slice(&(s.len() as u32).to_le_bytes());
        out.extend_from_slice(s.as_bytes());
    }
    out
}
pub fn bke_asset_metadata_read(data: &[u8], asset_data: &mut AssetMetaData) {
    if data.len() < 16 { return; }
    asset_data.catalog_id = BUuid(data[..16].try_into().unwrap());
    let mut o = 16;
    let mut strings = Vec::new();
    while o + 4 <= data.len() {
        let len = u32::from_le_bytes(data[o..o + 4].try_into().unwrap()) as usize;
        o += 4;
        if o + len > data.len() { break; }
        strings.push(String::from_utf8_lossy(&data[o..o + len]).into_owned());
        o += len;
    }
    if let Some((first, rest)) = strings.split_first() {
        asset_data.catalog_simple_name = first.clone();
        asset_data.tags = rest.iter().map(|n| AssetTag { name: n.clone() }).collect();
    }
}
pub fn bke_asset_weak_reference_write(weak_ref: &AssetWeakReference) -> Vec<u8> {
    format!("{}\0{}", weak_ref.asset_library_identifier, weak_ref.relative_asset_identifier).into_bytes()
}
pub fn bke_asset_weak_reference_read(data: &[u8], weak_ref: &mut AssetWeakReference) {
    let text = String::from_utf8_lossy(data);
    if let Some((lib, rel)) = text.split_once('\0') {
        weak_ref.asset_library_identifier = lib.to_owned();
        weak_ref.relative_asset_identifier = rel.to_owned();
    }
}
pub fn bke_asset_weak_reference_foreach_main(bmain: &mut Main, mut func: impl FnMut(&mut AssetWeakReference)) {
    for id in &mut bmain.ids {
        for weak_ref in &mut id.weak_references { func(weak_ref); }
    }
}

/// One catalog path link.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetCatalogPathLink { pub catalog_path: String }
pub fn bke_asset_catalog_path_list_free(list: &mut Vec<AssetCatalogPathLink>) { list.clear(); }
pub fn bke_asset_catalog_path_list_duplicate(list: &[AssetCatalogPathLink]) -> Vec<AssetCatalogPathLink> {
    list.to_vec()
}
pub fn bke_asset_catalog_path_list_blend_write(list: &[AssetCatalogPathLink]) -> Vec<u8> {
    list.iter().map(|l| l.catalog_path.as_str()).collect::<Vec<_>>().join("\0").into_bytes()
}
pub fn bke_asset_catalog_path_list_blend_read_data(data: &[u8], list: &mut Vec<AssetCatalogPathLink>) {
    list.clear();
    if data.is_empty() { return; }
    for path in String::from_utf8_lossy(data).split('\0') {
        list.push(AssetCatalogPathLink { catalog_path: path.to_owned() });
    }
}
pub fn bke_asset_catalog_path_list_has_path(list: &[AssetCatalogPathLink], catalog_path: &str) -> bool {
    list.iter().any(|l| l.catalog_path == catalog_path)
}
pub fn bke_asset_catalog_path_list_add_path(list: &mut Vec<AssetCatalogPathLink>, catalog_path: &str) {
    if !bke_asset_catalog_path_list_has_path(list, catalog_path) {
        list.push(AssetCatalogPathLink { catalog_path: catalog_path.to_owned() });
    }
}
pub fn bke_asset_catalog_path_list_remove_path(list: &mut Vec<AssetCatalogPathLink>, catalog_path: &str) -> bool {
    let before = list.len();
    list.retain(|l| l.catalog_path != catalog_path);
    list.len() != before
}
/// Catalog UUID by simple name, for callers resolving catalogs.
pub type CatalogMap = HashMap<String, BUuid>;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tags_catalog_paths() {
        let mut meta = bke_asset_metadata_create();
        assert!(bke_asset_metadata_tag_ensure(&mut meta, "nature").is_new);
        assert!(!bke_asset_metadata_tag_ensure(&mut meta, "nature").is_new);
        bke_asset_metadata_catalog_id_set(&mut meta, BUuid([1; 16]), "Plants");
        let bytes = bke_asset_metadata_write(&meta);
        let mut back = AssetMetaData::default();
        bke_asset_metadata_read(&bytes, &mut back);
        assert_eq!(back.catalog_simple_name, "Plants");
        assert_eq!(back.tags.len(), 1);
        let mut paths = Vec::new();
        bke_asset_catalog_path_list_add_path(&mut paths, "Plants/Trees");
        bke_asset_catalog_path_list_add_path(&mut paths, "Plants/Trees");
        assert_eq!(paths.len(), 1);
        assert!(bke_asset_catalog_path_list_remove_path(&mut paths, "Plants/Trees"));
    }
}
