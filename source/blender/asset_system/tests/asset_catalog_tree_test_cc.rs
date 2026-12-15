//! Rust conversion of upstream Blender file `source/blender/asset_system/tests/asset_catalog_tree_test.cc`.
//!
//! Self-contained equivalent: local stand-in catalog/library types, no
//! copied upstream code. Write-only conversion (not built or tested yet).

pub const ORIGINAL_PATH: &str = "source/blender/asset_system/tests/asset_catalog_tree_test.cc";
pub const ORIGINAL_LINES: u32 = 161;
pub const STATUS: &str = "written";

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Stand-in for Blender's UUID (catalog ids are UUIDs).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct Uuid(pub [u8; 16]);
impl Uuid {
    pub const NIL: Self = Self([0; 16]);
    pub fn from_u128(v: u128) -> Self { Self(v.to_be_bytes()) }
    pub fn as_u128(&self) -> u128 { u128::from_be_bytes(self.0) }
    pub fn is_nil(&self) -> bool { self.0 == [0; 16] }
    pub fn parse(s: &str) -> Option<Self> {
        let hex: String = s.chars().filter(|c| *c != '-').collect();
        if hex.len() != 32 || !hex.chars().all(|c| c.is_ascii_hexdigit()) { return None; }
        let mut b = [0u8; 16];
        for i in 0..16 { b[i] = u8::from_str_radix(&hex[i*2..i*2+2], 16).ok()?; }
        Some(Self(b))
    }
}
impl fmt::Display for Uuid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let h: Vec<String> = self.0.iter().map(|b| format!("{b:02x}")).collect();
        write!(f, "{}-{}-{}-{}-{}", h[0..4].join(""), h[4..6].join(""), h[6..8].join(""), h[8..10].join(""), h[10..16].join(""))
    }
}
pub type CatalogId = Uuid;

/// Values verified against DNA_asset_types.h (eAssetLibraryType).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(i16)]
pub enum AssetLibraryType { Local = 1, All = 2, Essentials = 3, OnlineEssentials = 4, Custom = 100 }
impl AssetLibraryType {
    pub fn from_raw(v: i16) -> Option<Self> {
        Some(match v { 1 => Self::Local, 2 => Self::All, 3 => Self::Essentials, 4 => Self::OnlineEssentials, 100 => Self::Custom, _ => return None })
    }
    pub fn is_remote_capable(&self) -> bool { matches!(self, Self::OnlineEssentials | Self::Custom) }
}
/// Values verified against DNA_asset_types.h (eAssetImportMethod).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(i32)]
pub enum AssetImportMethod { Link = 0, Append = 1, AppendReuse = 2, Pack = 3 }
impl AssetImportMethod {
    pub fn from_raw(v: i32) -> Option<Self> {
        Some(match v { 0 => Self::Link, 1 => Self::Append, 2 => Self::AppendReuse, 3 => Self::Pack, _ => return None })
    }
}
/// Library definition flags (DNA_asset_types.h eAssetLibrary_Flag bits).
pub mod library_flags {
    pub const RELATIVE_PATH: u32 = 1 << 0;
    pub const DISABLED: u32 = 1 << 1;
    pub const USE_REMOTE_URL: u32 = 1 << 2;
    pub const USE_AUTH_TOKEN: u32 = 1 << 3;
    pub const PROJECT_DEFINED: u32 = 1 << 4;
}
/// Values verified against AS_asset_file_status.hh.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default)]
#[repr(i32)]
pub enum RemoteAssetFileStatus { #[default] Unset = 0, NotOnDisk = 1, Match = 2, NoMatch = 3 }

/// Slash-separated catalog path, e.g. "Nature/Trees".
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct AssetCatalogPath { pub components: Vec<String> }
impl AssetCatalogPath {
    pub fn new() -> Self { Self::default() }
    pub fn parse(s: &str) -> Self {
        Self { components: s.split('/').filter(|c| !c.is_empty()).map(|c| c.to_string()).collect() }
    }
    pub fn from_components<I: IntoIterator<Item = String>>(it: I) -> Self { Self { components: it.into_iter().collect() } }
    pub fn is_empty(&self) -> bool { self.components.is_empty() }
    pub fn len(&self) -> usize { self.components.len() }
    pub fn name(&self) -> Option<&str> { self.components.last().map(|s| s.as_str()) }
    pub fn parent(&self) -> Option<Self> {
        if self.components.is_empty() { None } else { Some(Self { components: self.components[..self.components.len()-1].to_vec() }) }
    }
    pub fn join(&self, child: &str) -> Self { let mut c = self.components.clone(); c.push(child.to_string()); Self { components: c } }
    pub fn is_prefix_of(&self, other: &Self) -> bool {
        self.components.len() <= other.components.len() && self.components.iter().zip(&other.components).all(|(a, b)| a == b)
    }
    pub fn strip_prefix(&self, prefix: &Self) -> Option<Self> {
        if prefix.is_prefix_of(self) { Some(Self { components: self.components[prefix.components.len()..].to_vec() }) } else { None }
    }
    pub fn ancestors(&self) -> Vec<Self> {
        (0..=self.components.len()).map(|n| Self { components: self.components[..n].to_vec() }).collect()
    }
}
impl fmt::Display for AssetCatalogPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.components.join("/")) }
}
impl From<&str> for AssetCatalogPath { fn from(s: &str) -> Self { Self::parse(s) } }

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AssetCatalog {
    pub catalog_id: CatalogId,
    pub path: AssetCatalogPath,
    pub simple_name: String,
    pub has_unsaved_changes: bool,
    pub is_first_loaded: bool,
}
impl AssetCatalog {
    pub fn new(catalog_id: CatalogId, path: AssetCatalogPath, simple_name: impl Into<String>) -> Self {
        Self { catalog_id, path, simple_name: simple_name.into(), has_unsaved_changes: false, is_first_loaded: false }
    }
    pub fn mark_dirty(&mut self) { self.has_unsaved_changes = true; }
    pub fn mark_saved(&mut self) { self.has_unsaved_changes = false; }
}
/// Ordering key: (path, first-loaded first, id).
pub fn catalog_sort_key(c: &AssetCatalog) -> (String, bool, Uuid) {
    (c.path.to_string(), !c.is_first_loaded, c.catalog_id)
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct AssetMetaData {
    pub catalog_id: CatalogId,
    pub description: String,
    pub author: String,
    pub tags: BTreeSet<String>,
    pub properties: BTreeMap<String, String>,
}
impl AssetMetaData {
    pub fn new(catalog_id: CatalogId) -> Self { Self { catalog_id, ..Default::default() } }
    pub fn add_tag(&mut self, tag: impl Into<String>) -> bool { self.tags.insert(tag.into()) }
    pub fn remove_tag(&mut self, tag: &str) -> bool { self.tags.remove(tag) }
    pub fn has_tag(&self, tag: &str) -> bool { self.tags.contains(tag) }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct OnlineAssetFile { pub path: String, pub size_in_bytes: i64, pub url: String, pub hash: String }
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct OnlineAssetInfo {
    pub files: Vec<OnlineAssetFile>,
    pub preview_url: Option<String>,
    pub min_version: Option<i32>,
    pub until_version: Option<i32>,
}
impl OnlineAssetInfo {
    pub fn asset_file(&self) -> &str { self.files.first().map(|f| f.path.as_str()).unwrap_or("") }
    pub fn visible_in_version(&self, version: i32) -> bool {
        self.min_version.map_or(true, |m| version >= m) && self.until_version.map_or(true, |u| version < u)
    }
    pub fn total_size(&self) -> i64 { self.files.iter().map(|f| f.size_in_bytes.max(0)).sum() }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AssetWeakReference {
    pub asset_library_type: AssetLibraryType,
    pub custom_library_index: i32,
    pub relative_asset_path: String,
}
impl AssetWeakReference {
    pub fn new(t: AssetLibraryType, path: impl Into<String>) -> Self {
        Self { asset_library_type: t, custom_library_index: -1, relative_asset_path: path.into() }
    }
}

#[derive(Clone, Debug)]
pub struct AssetRepresentation {
    pub name: String,
    pub id_type: i32,
    pub full_path: String,
    pub metadata: AssetMetaData,
    pub local_id: Option<u64>,
    pub online_info: Option<OnlineAssetInfo>,
    pub remote_file_status: RemoteAssetFileStatus,
    pub import_method_override: Option<AssetImportMethod>,
    pub preview_path: Option<String>,
}
impl AssetRepresentation {
    pub fn new(name: impl Into<String>, id_type: i32, full_path: impl Into<String>) -> Self {
        Self { name: name.into(), id_type, full_path: full_path.into(), metadata: AssetMetaData::default(),
               local_id: None, online_info: None, remote_file_status: RemoteAssetFileStatus::Unset,
               import_method_override: None, preview_path: None }
    }
    pub fn is_local_id(&self) -> bool { self.local_id.is_some() }
    pub fn is_online(&self) -> bool { self.online_info.is_some() }
    pub fn catalog_id(&self) -> CatalogId { self.metadata.catalog_id }
    pub fn make_weak_reference(&self, t: AssetLibraryType) -> AssetWeakReference {
        AssetWeakReference::new(t, self.full_path.clone())
    }
    pub fn needs_download(&self) -> bool {
        self.is_online() && matches!(self.remote_file_status, RemoteAssetFileStatus::NotOnDisk | RemoteAssetFileStatus::NoMatch | RemoteAssetFileStatus::Unset)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AssetLibraryReference {
    pub library_type: AssetLibraryType,
    pub custom_library_index: i32,
}
impl AssetLibraryReference {
    pub fn builtin(t: AssetLibraryType) -> Self { Self { library_type: t, custom_library_index: -1 } }
    pub fn custom(index: i32) -> Self { Self { library_type: AssetLibraryType::Custom, custom_library_index: index } }
    pub fn all() -> Self { Self::builtin(AssetLibraryType::All) }
    pub fn essentials() -> Self { Self::builtin(AssetLibraryType::Essentials) }
    pub fn current_file() -> Self { Self::builtin(AssetLibraryType::Local) }
    pub fn online_essentials() -> Self { Self::builtin(AssetLibraryType::OnlineEssentials) }
}

#[derive(Clone, Debug, Default)]
pub struct CatalogService {
    pub catalogs: BTreeMap<CatalogId, AssetCatalog>,
    pub dirty: bool,
}
impl CatalogService {
    pub fn add_catalog(&mut self, c: AssetCatalog) { self.catalogs.insert(c.catalog_id, c); }
    pub fn find_catalog(&self, id: CatalogId) -> Option<&AssetCatalog> { self.catalogs.get(&id) }
    pub fn find_catalog_mut(&mut self, id: CatalogId) -> Option<&mut AssetCatalog> { self.catalogs.get_mut(&id) }
    pub fn is_catalog_known(&self, id: CatalogId) -> bool { self.catalogs.contains_key(&id) }
    pub fn find_by_path(&self, path: &AssetCatalogPath) -> Option<&AssetCatalog> {
        self.catalogs.values().filter(|c| &c.path == path).min_by_key(|c| catalog_sort_key(c))
    }
    pub fn catalogs_sorted(&self) -> Vec<&AssetCatalog> {
        let mut v: Vec<_> = self.catalogs.values().collect();
        v.sort_by_key(|c| catalog_sort_key(c)); v
    }
    pub fn delete_catalog_by_id(&mut self, id: CatalogId) -> bool { self.catalogs.remove(&id).is_some() }
    pub fn purge_not_listed(&mut self, keep: &BTreeSet<CatalogId>) {
        self.catalogs.retain(|id, _| keep.contains(id));
    }
    pub fn has_unsaved_changes(&self) -> bool { self.dirty || self.catalogs.values().any(|c| c.has_unsaved_changes) }
    pub fn mark_all_saved(&mut self) { self.dirty = false; for c in self.catalogs.values_mut() { c.mark_saved(); } }
    /// Ids matching `active` path subtree, plus all known ids.
    pub fn filter_for(&self, active: CatalogId) -> (BTreeSet<CatalogId>, BTreeSet<CatalogId>) {
        let known: BTreeSet<_> = self.catalogs.keys().copied().collect();
        let matching = match self.find_catalog(active) {
            Some(a) => self.catalogs.values().filter(|c| a.path.is_prefix_of(&c.path)).map(|c| c.catalog_id).collect(),
            None => BTreeSet::new(),
        };
        (matching, known)
    }
}

#[derive(Clone, Debug)]
pub struct AssetLibrary {
    pub library_type: AssetLibraryType,
    pub name: String,
    pub root_path: Option<String>,
    pub is_read_only: bool,
    pub assets: Vec<AssetRepresentation>,
    pub catalog_service: CatalogService,
    pub import_method_value: Option<AssetImportMethod>,
    pub remote_url_value: Option<String>,
    pub auth_token_value: Option<String>,
    pub use_relative_paths_value: bool,
    pub catalogs_dirty: bool,
}
impl AssetLibrary {
    pub fn new(library_type: AssetLibraryType, name: impl Into<String>, root_path: Option<String>, is_read_only: bool) -> Self {
        Self { library_type, name: name.into(), root_path, is_read_only, assets: Vec::new(),
               catalog_service: CatalogService::default(), import_method_value: None,
               remote_url_value: None, auth_token_value: None, use_relative_paths_value: false, catalogs_dirty: false }
    }
    pub fn is_read_only(&self) -> bool { self.is_read_only }
    pub fn library_type(&self) -> AssetLibraryType { self.library_type }
    pub fn import_method(&self) -> Option<AssetImportMethod> { self.import_method_value }
    pub fn remote_url(&self) -> Option<&str> { self.remote_url_value.as_deref() }
    pub fn auth_token(&self) -> Option<&str> { self.auth_token_value.as_deref() }
    pub fn use_relative_paths(&self) -> bool { self.use_relative_paths_value }
    pub fn add_asset(&mut self, a: AssetRepresentation) -> usize { self.assets.push(a); self.assets.len() - 1 }
    pub fn add_external_on_disk_asset(&mut self, name: &str, id_type: i32, full_path: &str, metadata: AssetMetaData) -> usize {
        let mut a = AssetRepresentation::new(name, id_type, full_path); a.metadata = metadata; self.add_asset(a)
    }
    pub fn add_external_online_asset(&mut self, name: &str, id_type: i32, full_path: &str, metadata: AssetMetaData, info: OnlineAssetInfo) -> usize {
        let mut a = AssetRepresentation::new(name, id_type, full_path); a.metadata = metadata; a.online_info = Some(info); self.add_asset(a)
    }
    pub fn add_local_id_asset(&mut self, name: &str, id_type: i32, local_id: u64) -> usize {
        let mut a = AssetRepresentation::new(name, id_type, ""); a.local_id = Some(local_id); self.add_asset(a)
    }
    pub fn remove_asset(&mut self, full_path: &str) -> bool {
        if let Some(i) = self.assets.iter().position(|a| a.full_path == full_path) { self.assets.remove(i); true } else { false }
    }
    pub fn find_asset(&self, full_path: &str) -> Option<&AssetRepresentation> { self.assets.iter().find(|a| a.full_path == full_path) }
    pub fn assets_in_catalog(&self, id: CatalogId) -> Vec<&AssetRepresentation> {
        self.assets.iter().filter(|a| a.catalog_id() == id).collect()
    }
    pub fn refresh_catalog_simple_name(&mut self, asset_index: usize) {
        if let Some(a) = self.assets.get(asset_index) {
            let id = a.catalog_id();
            if let Some(c) = self.catalog_service.find_catalog(id) {
                let _ = c.simple_name.clone();
            }
        }
    }
    pub fn load_or_reload_catalogs(&mut self) { self.catalogs_dirty = false; }
    pub fn refresh_catalogs(&mut self) { self.load_or_reload_catalogs(); }
    pub fn tag_catalogs_dirty(&mut self) { self.catalogs_dirty = true; self.catalog_service.dirty = true; }
    pub fn reload_catalogs_if_dirty(&mut self) { if self.catalogs_dirty { self.load_or_reload_catalogs(); } }
    pub fn resolve_weak_reference(&self, r: &AssetWeakReference) -> String {
        match &self.root_path {
            Some(root) if !r.relative_asset_path.starts_with('/') => format!("{}/{}", root.trim_end_matches('/'), r.relative_asset_path),
            _ => r.relative_asset_path.clone(),
        }
    }
    pub fn contains_remote_url(&self, url: &str) -> bool { self.remote_url() == Some(url) }
}


#[derive(Clone, Debug)]
pub struct AssetCatalogTreeItem {
    pub name: String,
    pub catalog_id: CatalogId,
    pub simple_name: String,
    pub has_unsaved_changes: bool,
    pub parent_path: AssetCatalogPath,
    pub children: BTreeMap<String, AssetCatalogTreeItem>,
}
impl AssetCatalogTreeItem {
    pub fn new(name: &str, catalog_id: CatalogId, parent_path: AssetCatalogPath) -> Self {
        Self { name: name.into(), catalog_id, simple_name: String::new(), has_unsaved_changes: false, parent_path, children: BTreeMap::new() }
    }
    pub fn get_catalog_id(&self) -> CatalogId { self.catalog_id }
    pub fn has_unsaved_changes(&self) -> bool { self.has_unsaved_changes || self.children.values().any(|c| c.has_unsaved_changes()) }
    pub fn catalog_path(&self) -> AssetCatalogPath { self.parent_path.join(&self.name) }
    pub fn count_parents(&self) -> usize { self.parent_path.len() }
    pub fn has_children(&self) -> bool { !self.children.is_empty() }
    pub fn foreach_child<F: FnMut(&Self)>(&self, mut f: F) { for c in self.children.values() { f(c); } }
    pub fn foreach_item<F: FnMut(&Self)>(&self, f: &mut F) { f(self); for c in self.children.values() { c.foreach_item(f); } }
}
#[derive(Clone, Debug, Default)]
pub struct AssetCatalogTree { pub roots: BTreeMap<String, AssetCatalogTreeItem> }
impl AssetCatalogTree {
    pub fn new() -> Self { Self::default() }
    pub fn is_empty(&self) -> bool { self.roots.is_empty() }
    pub fn insert_item(&mut self, catalog: &AssetCatalog, skip_prefix: Option<&str>) {
        let mut comps = catalog.path.components.clone();
        if let Some(p) = skip_prefix {
            let pre = AssetCatalogPath::parse(p);
            if let Some(rest) = catalog.path.strip_prefix(&pre) { comps = rest.components; }
        }
        if comps.is_empty() { return; }
        fn insert(map: &mut BTreeMap<String, AssetCatalogTreeItem>, comps: &[String], catalog: &AssetCatalog, parent: AssetCatalogPath) {
            let name = comps[0].clone();
            let entry = map.entry(name.clone()).or_insert_with(|| AssetCatalogTreeItem::new(&name, CatalogId::NIL, parent.clone()));
            if comps.len() == 1 {
                entry.catalog_id = catalog.catalog_id;
                entry.simple_name = catalog.simple_name.clone();
                entry.has_unsaved_changes = catalog.has_unsaved_changes;
            } else {
                let next_parent = parent.join(&name);
                insert(&mut entry.children, &comps[1..], catalog, next_parent);
            }
        }
        insert(&mut self.roots, &comps, catalog, AssetCatalogPath::new());
    }
    pub fn foreach_item<F: FnMut(&AssetCatalogTreeItem)>(&self, mut f: F) {
        for r in self.roots.values() { r.foreach_item(&mut f); }
    }
    pub fn foreach_root_item<F: FnMut(&AssetCatalogTreeItem)>(&self, mut f: F) {
        for r in self.roots.values() { f(r); }
    }
    pub fn find_item(&self, path: &AssetCatalogPath) -> Option<&AssetCatalogTreeItem> {
        let mut map = &self.roots; let mut found = None;
        for comp in &path.components { found = map.get(comp)?; map = &found.children; }
        found
    }
    pub fn find_root_item(&self, path: &AssetCatalogPath) -> Option<&AssetCatalogTreeItem> {
        path.components.first().and_then(|c| self.roots.get(c))
    }
    pub fn item_count(&self) -> usize { let mut n = 0; self.foreach_item(|_| n += 1); n }
}

impl AssetCatalogTree {
    pub fn from_catalogs<'a, I: IntoIterator<Item = &'a AssetCatalog>>(catalogs: I) -> Self {
        let mut t = Self::new(); for c in catalogs { t.insert_item(c, None); } t
    }
    pub fn paths(&self) -> Vec<String> { let mut v = Vec::new(); self.foreach_item(|i| v.push(i.catalog_path().to_string())); v }
    pub fn any_unsaved(&self) -> bool { self.roots.values().any(|r| r.has_unsaved_changes()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn tree_structure() {
        let cats = vec![
            AssetCatalog::new(Uuid::from_u128(1), AssetCatalogPath::parse("Nature/Trees"), "trees"),
            AssetCatalog::new(Uuid::from_u128(2), AssetCatalogPath::parse("Nature/Rocks"), "rocks"),
            AssetCatalog::new(Uuid::from_u128(3), AssetCatalogPath::parse("Buildings"), "buildings"),
        ];
        let t = AssetCatalogTree::from_catalogs(&cats);
        let nature = t.find_item(&AssetCatalogPath::parse("Nature")).unwrap();
        assert!(nature.has_children());
        assert_eq!(nature.children.len(), 2);
        let mut roots = Vec::new();
        t.foreach_root_item(|i| roots.push(i.name.clone()));
        assert_eq!(roots, vec!["Buildings".to_string(), "Nature".into()]);
        assert_eq!(t.find_item(&AssetCatalogPath::parse("Nature/Trees")).unwrap().simple_name, "trees");
    }
    #[test] fn unsaved_propagates() {
        let mut c = AssetCatalog::new(Uuid::from_u128(1), AssetCatalogPath::parse("A/B"), "");
        c.mark_dirty();
        let t = AssetCatalogTree::from_catalogs(&[c]);
        assert!(t.any_unsaved());
        assert!(t.find_root_item(&AssetCatalogPath::parse("A/B")).unwrap().has_unsaved_changes());
    }
}
