//! Remote file status: existence, METHOD:HASH parsing, hash-service match, caching.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_indexer_remote_file_status.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_indexer_remote_file_status.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 87;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RemoteAssetFileStatus { #[default] Unset, NotOnDisk, Match, NoMatch }
pub const LOG_CHANNEL: &str = "asset.remote_listing";
pub const HASH_SERVICE_FILENAME_PREFIX: &str = "_file_hashes";
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RemoteListingFileEntry { pub local_path: String, pub download_hash: String,
    pub size_in_bytes: i64, pub file_status: Option<RemoteAssetFileStatus> }
#[derive(Clone, Debug, PartialEq)]
pub enum StatusAction { WarnBadHashFormat(String),
    HashCheck { abspath: String, algorithm: String, hexhash: String, size_in_bytes: i64 } }
pub fn join_path(root: &str, rel: &str) -> String {
    if root.ends_with('/') { format!("{root}{rel}") } else { format!("{root}/{rel}") }
}
#[derive(Clone, Debug, PartialEq)]
pub struct FileStatusChecker { pub library_root_path: String }
impl FileStatusChecker {
    pub fn new(library_root_path: &str) -> Self {
        Self { library_root_path: library_root_path.into() }
    }
    pub fn hash_service_path(&self) -> String {
        join_path(&self.library_root_path, HASH_SERVICE_FILENAME_PREFIX)
    }
    fn remember(&self, entry: &mut RemoteListingFileEntry,
                status: RemoteAssetFileStatus) -> RemoteAssetFileStatus {
        entry.file_status = Some(status);
        status
    }
    pub fn remote_file_status(&self, entry: &mut RemoteListingFileEntry, exists_on_disk: bool,
                              hash_matches: bool) -> (RemoteAssetFileStatus, Vec<StatusAction>) {
        if let Some(status) = entry.file_status { return (status, Vec::new()); }
        let abspath = join_path(&self.library_root_path, &entry.local_path);
        if !exists_on_disk {
            return (self.remember(entry, RemoteAssetFileStatus::NotOnDisk), Vec::new());
        }
        let (algorithm, hexhash) = match entry.download_hash.split_once(':') {
            Some((m, h)) if !m.is_empty() && !h.is_empty() =>
                (m.to_ascii_lowercase(), h.to_string()),
            _ => return (self.remember(entry, RemoteAssetFileStatus::NoMatch),
                         vec![StatusAction::WarnBadHashFormat(entry.download_hash.clone())]),
        };
        let action = StatusAction::HashCheck { abspath, algorithm, hexhash,
                                               size_in_bytes: entry.size_in_bytes };
        let status = if hash_matches { RemoteAssetFileStatus::Match }
                     else { RemoteAssetFileStatus::NoMatch };
        (self.remember(entry, status), vec![action])
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn entry(hash: &str) -> RemoteListingFileEntry {
        RemoteListingFileEntry { local_path: "a.blend".into(), download_hash: hash.into(),
            size_in_bytes: 5, file_status: None }
    }
    #[test] fn statuses() {
        let c = FileStatusChecker::new("/lib");
        assert_eq!(c.remote_file_status(&mut entry("sha256:x"), false, true).0,
                   RemoteAssetFileStatus::NotOnDisk);
        let (s, actions) = c.remote_file_status(&mut entry("badformat"), true, true);
        assert_eq!(s, RemoteAssetFileStatus::NoMatch);
        assert!(matches!(actions[0], StatusAction::WarnBadHashFormat(_)));
        assert_eq!(c.remote_file_status(&mut entry("SHA256:x"), true, true).0,
                   RemoteAssetFileStatus::Match);
    }
}
