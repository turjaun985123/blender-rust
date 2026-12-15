//! Per-file asset index: versioned entries, cache paths, stale/broken index cleanup, indexer callbacks.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_indexer.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_indexer.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 818;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: blend-file parsing, JSON serialization and filesystem cache IO recorded as actions over entry stand-ins";
use std::collections::BTreeMap;
pub const LOG_CHANNEL: &str = "asset.index";
pub const ATTRIBUTE_VERSION: &str = "version";
pub const ATTRIBUTE_ENTRIES: &str = "entries";
pub const CURRENT_VERSION: i32 = 1;
pub const UNKNOWN_VERSION: i32 = -1;
pub const INDICES_DIR: &str = "asset-library-indices";
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IndexerEntry { pub idcode: i16, pub name: String, pub catalog_id: String,
    pub catalog_name: String, pub author: String, pub description: String,
    pub copyright: String, pub license: String, pub tags: Vec<String>,
    pub properties: BTreeMap<String, String>, pub preferred_import_method: i32 }
impl IndexerEntry {
    pub fn is_asset(&self) -> bool { !self.name.is_empty() && self.idcode != 0 }
    /// Dictionary form; empty optional fields are omitted, as upstream.
    pub fn to_dictionary(&self) -> Vec<(String, String)> {
        let mut v = vec![("id_type".into(), self.idcode.to_string()),
                         ("name".into(), self.name.clone())];
        for (k, val) in [("catalog_id", &self.catalog_id), ("catalog_name", &self.catalog_name),
                         ("author", &self.author), ("description", &self.description),
                         ("copyright", &self.copyright), ("license", &self.license)] {
            if !val.is_empty() { v.push((k.into(), val.clone())); }
        }
        for tag in &self.tags { v.push(("tags".into(), tag.clone())); }
        if self.preferred_import_method != 0 {
            v.push(("preferred_import_method".into(), self.preferred_import_method.to_string()));
        }
        v
    }
    pub fn from_dictionary(entries: &[(String, String)]) -> Self {
        let get = |k: &str| entries.iter().find(|(key, _)| key == k)
            .map(|(_, v)| v.clone()).unwrap_or_default();
        Self { idcode: get("id_type").parse().unwrap_or(0), name: get("name"),
            catalog_id: get("catalog_id"), catalog_name: get("catalog_name"),
            author: get("author"), description: get("description"),
            copyright: get("copyright"), license: get("license"),
            tags: entries.iter().filter(|(k, _)| k == "tags").map(|(_, v)| v.clone()).collect(),
            properties: BTreeMap::new(),
            preferred_import_method: get("preferred_import_method").parse().unwrap_or(0) }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct AssetIndex { pub version: i32, pub entries: Vec<IndexerEntry> }
impl AssetIndex {
    pub fn new(entries: Vec<IndexerEntry>) -> Self { Self { version: CURRENT_VERSION, entries } }
    pub fn get_version(&self) -> i32 { self.version }
    pub fn is_latest_version(&self) -> bool { self.version == CURRENT_VERSION }
    pub fn extract_into(&self, out: &mut Vec<IndexerEntry>) -> usize {
        if !self.is_latest_version() { return 0; }
        let n = self.entries.len();
        out.extend(self.entries.iter().cloned());
        n
    }
    /// Serialized size proxy: an index without entries stays tiny, which the
    /// loader uses to skip asset-less blend files quickly.
    pub fn serialized_len(&self) -> usize {
        24 + self.entries.iter().map(|e| e.to_dictionary().iter()
            .map(|(k, v)| k.len() + v.len() + 6).sum::<usize>()).sum::<usize>()
    }
}
pub fn hash_path(path: &str) -> u64 {
    // FNV-1a stand-in for the default string hash used in cache file names.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in path.bytes() { h ^= b as u64; h = h.wrapping_mul(0x0000_0100_0000_01b3); }
    h
}
pub fn indices_base_path(cache_dir: &str, library_path: &str) -> String {
    format!("{cache_dir}/{INDICES_DIR}/{:016x}", hash_path(library_path))
}
pub fn index_file_path(base: &str, asset_file_path: &str) -> String {
    let filename = asset_file_path.rsplit('/').next().unwrap_or(asset_file_path);
    format!("{base}/{:016x}_{filename}.index.json", hash_path(asset_file_path))
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PreexistingFileIndexInfo { pub is_used: bool, pub is_broken: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct AssetLibraryIndex { pub library_path: String, pub indices_base_path: String,
    pub preexisting: BTreeMap<String, PreexistingFileIndexInfo> }
#[derive(Clone, Debug, PartialEq)]
pub enum IndexAction { ReadIndex(String), WriteIndex(String), DeleteIndex(String),
    ParseBlendFile(String), LogWarning(String) }
impl AssetLibraryIndex {
    pub fn new(cache_dir: &str, library_path: &str) -> Self {
        Self { library_path: library_path.into(),
               indices_base_path: indices_base_path(cache_dir, library_path),
               preexisting: BTreeMap::new() }
    }
    pub fn collect_preexisting(&mut self, filenames: &[String], broken: &[String]) {
        for name in filenames {
            self.preexisting.insert(name.clone(), PreexistingFileIndexInfo {
                is_used: false, is_broken: broken.contains(name) });
        }
    }
    pub fn mark_as_used(&mut self, filename: &str) {
        if let Some(info) = self.preexisting.get_mut(filename) { info.is_used = true; }
    }
    pub fn delete_file_index(&mut self, filename: &str) -> Option<IndexAction> {
        self.preexisting.remove(filename)
            .map(|_| IndexAction::DeleteIndex(format!("{}/{filename}", self.indices_base_path)))
    }
    pub fn remove_broken_index_files(&mut self) -> Vec<IndexAction> {
        let broken: Vec<String> = self.preexisting.iter()
            .filter(|(_, i)| i.is_broken).map(|(n, _)| n.clone()).collect();
        broken.iter().filter_map(|n| self.delete_file_index(n)).collect()
    }
    pub fn remove_unused_index_files(&mut self) -> Vec<IndexAction> {
        let unused: Vec<String> = self.preexisting.iter()
            .filter(|(_, i)| !i.is_used).map(|(n, _)| n.clone()).collect();
        unused.iter().filter_map(|n| self.delete_file_index(n)).collect()
    }
    /// Decide per blend file: reuse a fresh current-version index, else parse
    /// the blend file and (re)write its index.
    pub fn plan_file(&mut self, asset_file: &str, blend_mtime: i64,
                     index: Option<(&AssetIndex, i64)>) -> Vec<IndexAction> {
        let path = index_file_path(&self.indices_base_path, asset_file);
        let filename = path.rsplit('/').next().unwrap_or(&path).to_string();
        self.mark_as_used(&filename);
        match index {
            Some((idx, index_mtime)) if idx.is_latest_version() && index_mtime >= blend_mtime =>
                vec![IndexAction::ReadIndex(path)],
            _ => vec![IndexAction::ParseBlendFile(asset_file.into()),
                      IndexAction::WriteIndex(path)],
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct FileIndexerType { pub name: &'static str }
pub const FILE_INDEXER_ASSET: FileIndexerType = FileIndexerType { name: "asset" };
pub fn filelist_finished(index: &mut AssetLibraryIndex) -> Vec<IndexAction> {
    let mut v = index.remove_broken_index_files();
    v.extend(index.remove_unused_index_files());
    v
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn version_gate_and_roundtrip() {
        let e = IndexerEntry { idcode: 1, name: "Chair".into(), author: "Ada".into(),
            ..Default::default() };
        let idx = AssetIndex::new(vec![e.clone()]);
        let mut out = Vec::new();
        assert_eq!(idx.extract_into(&mut out), 1);
        assert_eq!(IndexerEntry::from_dictionary(&e.to_dictionary()).author, "Ada");
        let old = AssetIndex { version: UNKNOWN_VERSION, entries: vec![e] };
        assert_eq!(old.extract_into(&mut out), 0);
    }
    #[test] fn cleanup_unused_and_broken() {
        let mut lib = AssetLibraryIndex::new("/cache", "/lib");
        lib.collect_preexisting(&["a.index.json".into(), "b.index.json".into()],
                                &["b.index.json".into()]);
        lib.mark_as_used("a.index.json");
        let actions = filelist_finished(&mut lib);
        assert_eq!(actions.len(), 1);
        assert!(lib.preexisting.contains_key("a.index.json"));
    }
    #[test] fn plan_reuses_fresh_index() {
        let mut lib = AssetLibraryIndex::new("/cache", "/lib");
        let idx = AssetIndex::new(vec![]);
        let v = lib.plan_file("/lib/a.blend", 10, Some((&idx, 11)));
        assert!(matches!(v[0], IndexAction::ReadIndex(_)));
        let v = lib.plan_file("/lib/a.blend", 12, Some((&idx, 11)));
        assert!(matches!(v[0], IndexAction::ParseBlendFile(_)));
    }
}
