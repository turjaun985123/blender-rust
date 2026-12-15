//! Rust conversion of upstream Blender file `source/blender/asset_system/intern/library_types/remote_library.cc`.
//!
//! Self-contained equivalent: local stand-in catalog/library types, no
//! copied upstream code. Write-only conversion (not built or tested yet).

pub const ORIGINAL_PATH: &str = "source/blender/asset_system/intern/library_types/remote_library.cc";
pub const ORIGINAL_LINES: u32 = 1120;
pub const STATUS: &str = "written-partial: Python downloader/listing JSON parsing, bContext reports, preview download";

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


/// Stand-in for a preferences asset-library definition (bUserAssetLibrary).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UserAssetLibrary {
    pub name: String,
    pub dirpath: String,
    pub remote_url: String,
    pub auth_token: Option<String>,
    pub import_method: AssetImportMethod,
    pub flag: u32,
    pub custom_index: i32,
}
impl UserAssetLibrary {
    pub fn new(name: impl Into<String>, dirpath: impl Into<String>) -> Self {
        Self { name: name.into(), dirpath: dirpath.into(), remote_url: String::new(), auth_token: None,
               import_method: AssetImportMethod::Append, flag: library_flags::RELATIVE_PATH, custom_index: -1 }
    }
    pub fn is_enabled(&self) -> bool { self.flag & library_flags::DISABLED == 0 }
    pub fn use_relative_paths(&self) -> bool { self.flag & library_flags::RELATIVE_PATH != 0 }
    pub fn uses_remote_url(&self) -> bool { self.flag & library_flags::USE_REMOTE_URL != 0 }
    pub fn uses_auth_token(&self) -> bool { self.flag & library_flags::USE_AUTH_TOKEN != 0 }
}
/// Validating wrapper: resolves against the current preferences list by name,
/// returning None (and forgetting the entry) if it was removed.
#[derive(Clone, Debug)]
pub struct UserAssetLibraryWrapper { pub name: Option<String> }
impl UserAssetLibraryWrapper {
    pub fn new(library: &UserAssetLibrary) -> Self { Self { name: Some(library.name.clone()) } }
    pub fn user_asset_library<'a>(&mut self, preferences: &'a [UserAssetLibrary]) -> Option<&'a UserAssetLibrary> {
        let name = self.name.as_ref()?;
        match preferences.iter().find(|l| &l.name == name) {
            Some(found) => Some(found),
            None => { self.name = None; None }
        }
    }
}

pub const REMOTE_LIBRARY_TOP_META_FILE_NAME: &str = "_asset-library-meta.json";
pub const REMOTE_LIBRARY_TOP_META_FILE_NAME_LEADING_SLASH: &str = "/_asset-library-meta.json";
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RemoteLibraryDefinitionRef { pub remote_url: String, pub cache_dirpath: String, pub auth_token: Option<String> }
impl RemoteLibraryDefinitionRef {
    pub fn new(remote_url: impl Into<String>, cache_dirpath: impl Into<String>, auth_token: Option<String>) -> Self {
        Self { remote_url: remote_url.into(), cache_dirpath: cache_dirpath.into(), auth_token }
    }
}
pub fn remote_library_top_meta_file_path(library: &RemoteLibraryDefinitionRef) -> String {
    format!("{}/{}", library.cache_dirpath.trim_end_matches('/'), REMOTE_LIBRARY_TOP_META_FILE_NAME)
}
pub fn remote_library_url_ends_with_top_meta_file_name(url: &str) -> bool {
    url.ends_with(REMOTE_LIBRARY_TOP_META_FILE_NAME_LEADING_SLASH) || url == REMOTE_LIBRARY_TOP_META_FILE_NAME
}
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UrlWithHash { pub url: String, pub hash: String }
impl UrlWithHash {
    /// Hash string form is "{TYPE}:{VALUE}".
    pub fn hash_parts(&self) -> Option<(&str, &str)> { self.hash.split_once(':') }
}
pub fn fnv_hex(s: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); }
    format!("{h:016x}")
}
pub fn remote_library_cache_directory_path(cache_root: &str, library_dirname: &str) -> String {
    format!("{}/remote-assets/{}", cache_root.trim_end_matches('/'), library_dirname)
}
pub fn remote_library_cache_directory_path_from_url(cache_root: &str, remote_url: &str) -> String {
    let host = remote_url.split("://").nth(1).unwrap_or(remote_url).split('/').next().unwrap_or("");
    let short = &fnv_hex(remote_url)[..8];
    remote_library_cache_directory_path(cache_root, &format!("{short}-{host}"))
}
pub fn remote_library_asset_preview_path(cache_dir: &str, asset_full_path: &str, preview_url: Option<&str>) -> String {
    let hash = format!("{}{}", fnv_hex(asset_full_path), fnv_hex(&format!("{asset_full_path}#preview")));
    let ext = preview_url.and_then(|u| u.rsplit('.').next()).filter(|e| !e.is_empty() && e.len() <= 6 && !e.contains('/'))
        .map(|e| format!(".{e}")).unwrap_or_default();
    format!("{}/_thumbs/large/{}/{}{}", cache_dir.trim_end_matches('/'), &hash[..2], &hash[2..32], ext)
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RemoteLoadingStatus { Loading, Finished, Failure, Cancelled }
#[derive(Clone, Debug)]
pub struct RemoteLibraryLoadingStatus {
    pub status: Option<RemoteLoadingStatus>,
    pub failure_message: Option<String>,
    pub metafiles_in_place: bool,
    pub timeout_secs: f32,
    pub started_at: Option<std::time::Instant>,
    pub last_updated: Option<std::time::Instant>,
    pub last_new_pages: Option<std::time::Instant>,
    pub asset_progress: BTreeMap<String, i64>,
    pub downloads_done: bool,
}
impl Default for RemoteLibraryLoadingStatus {
    fn default() -> Self { Self { status: None, failure_message: None, metafiles_in_place: false, timeout_secs: 0.0,
        started_at: None, last_updated: None, last_new_pages: None, asset_progress: BTreeMap::new(), downloads_done: false } }
}
/// Global per-URL status store (single-threaded use, as in the original).
#[derive(Default, Debug)]
pub struct RemoteLoadingStore { pub by_url: BTreeMap<String, RemoteLibraryLoadingStatus> }
impl RemoteLoadingStore {
    fn entry(&mut self, url: &str) -> &mut RemoteLibraryLoadingStatus { self.by_url.entry(url.to_string()).or_default() }
    pub fn begin_loading(&mut self, url: &str, timeout: f32) {
        let e = self.entry(url); e.status = Some(RemoteLoadingStatus::Loading); e.timeout_secs = timeout;
        e.started_at = Some(std::time::Instant::now()); e.last_updated = e.started_at; e.failure_message = None;
    }
    pub fn ping_still_loading(&mut self, url: &str) { self.entry(url).last_updated = Some(std::time::Instant::now()); }
    pub fn ping_new_pages(&mut self, url: &str) { let e = self.entry(url); e.last_new_pages = Some(std::time::Instant::now()); e.last_updated = e.last_new_pages; }
    pub fn ping_metafiles_in_place(&mut self, url: &str) { self.entry(url).metafiles_in_place = true; }
    pub fn set_finished(&mut self, url: &str) { self.entry(url).status = Some(RemoteLoadingStatus::Finished); }
    pub fn set_cancelled(&mut self, url: &str) { self.entry(url).status = Some(RemoteLoadingStatus::Cancelled); }
    pub fn set_failure(&mut self, url: &str, message: Option<String>) { let e = self.entry(url); e.status = Some(RemoteLoadingStatus::Failure); e.failure_message = message; }
    pub fn status(&self, url: &str) -> Option<RemoteLoadingStatus> { self.by_url.get(url).and_then(|e| e.status) }
    pub fn failure_message(&self, url: &str) -> Option<&str> { self.by_url.get(url).and_then(|e| e.failure_message.as_deref()) }
    pub fn metafiles_in_place(&self, url: &str) -> Option<bool> { self.by_url.get(url).map(|e| e.metafiles_in_place) }
    pub fn ping_asset_file_progress(&mut self, url: &str, file_url: &str, size_in_bytes: i64) {
        self.entry(url).asset_progress.insert(file_url.to_string(), size_in_bytes);
    }
    pub fn ping_asset_file_download_failed(&mut self, url: &str, file_url: &str) {
        self.entry(url).asset_progress.insert(file_url.to_string(), 0);
    }
    pub fn ping_download_queue_done(&mut self, url: &str) { self.entry(url).downloads_done = true; }
    pub fn has_unfinished_downloads(&self) -> bool {
        self.by_url.values().any(|e| !e.downloads_done && !e.asset_progress.is_empty())
    }
    pub fn handle_timeout(&mut self, url: &str) -> bool {
        let timed_out = match self.by_url.get(url) {
            Some(e) if e.status == Some(RemoteLoadingStatus::Loading) && e.timeout_secs > 0.0 => {
                e.last_updated.map_or(false, |t| t.elapsed().as_secs_f32() > e.timeout_secs)
            }
            _ => false,
        };
        if timed_out { self.set_failure(url, Some("timed out".into())); }
        timed_out
    }
}

#[derive(Clone, Debug)]
pub struct RemoteAssetLibrary {
    pub library: AssetLibrary,
    pub remote_url: String,
    pub may_override_import_method: bool,
    pub no_data_block_packing: bool,
}
impl RemoteAssetLibrary {
    pub fn new(library_type: AssetLibraryType, is_read_only: bool, remote_url: &str, name: &str, root_path: &str) -> Self {
        let mut library = AssetLibrary::new(library_type, name, Some(root_path.to_string()), is_read_only);
        library.remote_url_value = Some(remote_url.to_string());
        Self { library, remote_url: remote_url.to_string(), may_override_import_method: false, no_data_block_packing: false }
    }
    pub fn force_remote_listing_download(&self) -> RemoteLibraryDefinitionRef {
        RemoteLibraryDefinitionRef::new(self.remote_url.clone(),
            self.library.root_path.clone().unwrap_or_default(), self.library.auth_token_value.clone())
    }
    pub fn import_method(&self) -> Option<AssetImportMethod> { Some(essentials_import_method(self.no_data_block_packing)) }
    pub fn remote_url(&self) -> Option<&str> { Some(&self.remote_url) }
    pub fn refresh_catalogs(&mut self, listing_catalogs: &[AssetCatalog]) {
        let mut svc = CatalogService::default();
        for c in listing_catalogs { svc.add_catalog(c.clone()); }
        self.library.catalog_service = svc;
    }
}
pub fn essentials_import_method(no_data_block_packing: bool) -> AssetImportMethod {
    if no_data_block_packing { AssetImportMethod::AppendReuse } else { AssetImportMethod::Pack }
}
#[derive(Clone, Debug)]
pub struct PreferencesRemoteAssetLibrary {
    pub remote: RemoteAssetLibrary,
    pub user_library: UserAssetLibraryWrapper,
    pub definition: Option<UserAssetLibrary>,
}
impl PreferencesRemoteAssetLibrary {
    pub fn new(custom_library: &UserAssetLibrary, cache_dir: &str) -> Self {
        debug_assert!(custom_library.uses_remote_url());
        let mut remote = RemoteAssetLibrary::new(AssetLibraryType::Custom, true,
            &custom_library.remote_url, &custom_library.name, cache_dir);
        remote.may_override_import_method = true;
        remote.library.auth_token_value = custom_library.auth_token.clone();
        Self { remote, user_library: UserAssetLibraryWrapper::new(custom_library), definition: Some(custom_library.clone()) }
    }
    pub fn library_reference(&self) -> Option<AssetLibraryReference> {
        self.definition.as_ref().map(|d| AssetLibraryReference::custom(d.custom_index))
    }
    pub fn import_method(&self) -> Option<AssetImportMethod> {
        let d = self.definition.as_ref()?;
        Some(match d.import_method {
            AssetImportMethod::Append | AssetImportMethod::AppendReuse | AssetImportMethod::Pack => d.import_method,
            AssetImportMethod::Link => AssetImportMethod::Pack,
        })
    }
    pub fn auth_token(&self) -> Option<&str> {
        self.definition.as_ref().filter(|d| d.uses_auth_token()).and_then(|d| d.auth_token.as_deref())
    }
    pub fn is_enabled(&self) -> bool { self.definition.as_ref().map_or(false, |d| d.is_enabled()) }
}
/// Download progress tracking: absolute URL -> (expected, downloaded).
#[derive(Default, Debug)]
pub struct DownloadTracker {
    pub expected: BTreeMap<String, i64>,
    pub downloaded: BTreeMap<String, i64>,
    pub finished: BTreeSet<String>,
    pub relative_to_absolute: BTreeMap<String, String>,
}
impl DownloadTracker {
    pub fn absolute_url(library_url: &str, relative: &str) -> String {
        if relative.contains("://") { relative.to_string() }
        else { format!("{}/{}", library_url.trim_end_matches('/'), relative.trim_start_matches('/')) }
    }
    pub fn request(&mut self, library_url: &str, relative: &str, size: i64) -> String {
        let abs = Self::absolute_url(library_url, relative);
        self.relative_to_absolute.insert(relative.to_string(), abs.clone());
        self.expected.insert(abs.clone(), size);
        abs
    }
    pub fn progress(&mut self, absolute_url: &str, size_in_bytes: i64) {
        self.downloaded.insert(absolute_url.to_string(), size_in_bytes);
    }
    pub fn succeeded(&mut self, absolute_url: &str) {
        if let Some(exp) = self.expected.get(absolute_url).copied() { self.downloaded.insert(absolute_url.to_string(), exp); }
        self.finished.insert(absolute_url.to_string());
    }
    pub fn failed(&mut self, absolute_url: &str) {
        self.downloaded.insert(absolute_url.to_string(), 0);
        self.finished.insert(absolute_url.to_string());
    }
    pub fn total_progress(&self) -> f32 {
        let total: i64 = self.expected.values().sum();
        if total <= 0 { return 1.0; }
        let done: i64 = self.downloaded.values().sum();
        (done as f32 / total as f32).clamp(0.0, 1.0)
    }
    pub fn has_unfinished(&self) -> bool { self.expected.keys().any(|u| !self.finished.contains(u)) }
    pub fn cancel_all(&mut self) { self.expected.clear(); self.downloaded.clear(); self.finished.clear(); }
}
/// Parse one listing entry into an online asset (stand-in for JSON listing pages).
pub fn asset_from_listing(name: &str, id_type: i32, files: Vec<OnlineAssetFile>, catalog_id: CatalogId) -> AssetRepresentation {
    let path = files.first().map(|f| f.path.clone()).unwrap_or_default();
    let mut a = AssetRepresentation::new(name, id_type, path);
    a.metadata.catalog_id = catalog_id;
    a.online_info = Some(OnlineAssetInfo { files, ..Default::default() });
    a.remote_file_status = RemoteAssetFileStatus::NotOnDisk;
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn remote_library_basics() {
        let mut def = UserAssetLibrary::new("Remote", "/cache");
        def.remote_url = "https://x.invalid/lib/".into();
        def.flag |= library_flags::USE_REMOTE_URL | library_flags::USE_AUTH_TOKEN;
        def.auth_token = Some("tok".into()); def.custom_index = 1;
        let l = PreferencesRemoteAssetLibrary::new(&def, "/cache/remote");
        assert_eq!(l.import_method(), Some(AssetImportMethod::Append));
        assert_eq!(l.auth_token(), Some("tok"));
        assert!(l.is_enabled());
        assert_eq!(l.remote.remote_url(), Some("https://x.invalid/lib/"));
        assert_eq!(l.remote.import_method(), Some(AssetImportMethod::Pack));
    }
    #[test] fn download_tracker() {
        let mut t = DownloadTracker::default();
        let abs = t.request("https://x.invalid/lib/", "a.blend", 100);
        assert_eq!(abs, "https://x.invalid/lib/a.blend");
        t.progress(&abs, 40);
        assert!((t.total_progress() - 0.4).abs() < 1e-6);
        assert!(t.has_unfinished());
        t.succeeded(&abs);
        assert!(!t.has_unfinished());
        assert!((t.total_progress() - 1.0).abs() < 1e-6);
    }
}
