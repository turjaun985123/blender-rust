//! File-indexer service declaration and remote-listing entry types.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/ED_asset_indexer.hh` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/ED_asset_indexer.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 112;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RemoteAssetFileStatus { #[default] Unset, NotOnDisk, Match, NoMatch }
impl RemoteAssetFileStatus {
    pub fn code(self) -> i32 { match self { Self::Unset => 0, Self::NotOnDisk => 1,
        Self::Match => 2, Self::NoMatch => 3 } }
    pub fn needs_download(self) -> bool { matches!(self, Self::NotOnDisk | Self::NoMatch) }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UrlWithHash { pub url: String, pub hash: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OnlineAssetInfo { pub file_status: RemoteAssetFileStatus,
    pub download_url: Option<UrlWithHash>, pub thumbnail_url: Option<UrlWithHash> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataBlockInfo { pub name: String, pub catalog_path: Option<String>,
    pub tags: Vec<String>, pub author: String, pub description: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RemoteListingAssetEntry { pub datablock_info: DataBlockInfo, pub idcode: i16,
    pub remote_file_status: RemoteAssetFileStatus, pub online_info: OnlineAssetInfo }
impl RemoteListingAssetEntry {
    pub fn is_empty(&self) -> bool { self.idcode == 0 }
    pub fn needs_download(&self) -> bool { self.remote_file_status.needs_download() }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RemoteListingFileEntry { pub local_path: String, pub download_url: UrlWithHash,
    pub size_in_bytes: i64, pub file_status: Option<RemoteAssetFileStatus> }
#[derive(Clone, Debug, PartialEq)]
pub struct FileIndexerType { pub name: &'static str, pub index_filename: &'static str,
    pub cache_subdir: &'static str }
pub const FILE_INDEXER_ASSET: FileIndexerType = FileIndexerType {
    name: "asset", index_filename: "asset.index", cache_subdir: "asset-library-indices" };
/// Index is usable when it exists, is newer than the blend file, and its
/// version is current.
pub fn index_is_usable(exists: bool, index_mtime: i64, blend_mtime: i64,
                       index_version: u32, current_version: u32) -> bool {
    exists && index_mtime >= blend_mtime && index_version == current_version
}
pub type Timestamp = i64;
#[derive(Clone, Debug, PartialEq)]
pub enum ListingReadOutcome { Completed { processed: usize }, Cancelled { processed: usize } }
/// Drive `process_fn` over entries; returning false cancels, as upstream.
/// Entries older than `ignore_before` (by supplied mtime) are skipped, and
/// empty entries (version mismatch placeholders) are skipped.
pub fn read_remote_listing(entries: Vec<(RemoteListingAssetEntry, Timestamp)>,
    ignore_before: Option<Timestamp>,
    mut process_fn: impl FnMut(RemoteListingAssetEntry) -> bool) -> ListingReadOutcome {
    let mut processed = 0;
    for (entry, mtime) in entries {
        if entry.is_empty() { continue; }
        if let Some(cutoff) = ignore_before { if mtime < cutoff { continue; } }
        processed += 1;
        if !process_fn(entry) { return ListingReadOutcome::Cancelled { processed }; }
    }
    ListingReadOutcome::Completed { processed }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn usable_and_cancel() {
        assert!(index_is_usable(true, 10, 9, 2, 2));
        assert!(!index_is_usable(true, 8, 9, 2, 2));
        let e = RemoteListingAssetEntry { idcode: 1, ..Default::default() };
        let out = read_remote_listing(vec![(e.clone(), 5), (e, 5)], None, |_| false);
        assert_eq!(out, ListingReadOutcome::Cancelled { processed: 1 });
    }
}
