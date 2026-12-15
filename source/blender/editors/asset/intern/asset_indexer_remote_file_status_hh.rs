//! FileStatusChecker declaration: cached on-disk hash status checks.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_indexer_remote_file_status.hh` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_indexer_remote_file_status.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 56;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RemoteAssetFileStatus { #[default] Unset, NotOnDisk, Match, NoMatch }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UrlWithHash { pub url: String, pub hash: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RemoteListingFileEntry { pub local_path: String, pub download_url: UrlWithHash,
    pub size_in_bytes: i64, pub file_status: Option<RemoteAssetFileStatus> }
pub const HASH_SERVICE_FILENAME_PREFIX: &str = "_file_hashes";
#[derive(Clone, Debug, PartialEq)]
pub struct FileStatusChecker { pub library_root_path: String, pub hash_service_path: String,
    pub checks_performed: usize }
impl FileStatusChecker {
    pub fn new(library_root_path: &str) -> Self {
        Self { library_root_path: library_root_path.into(),
               hash_service_path: format!("{library_root_path}/{HASH_SERVICE_FILENAME_PREFIX}"),
               checks_performed: 0 }
    }
    fn remember(&self, entry: &mut RemoteListingFileEntry,
                status: RemoteAssetFileStatus) -> RemoteAssetFileStatus {
        entry.file_status = Some(status);
        status
    }
    /// Cached status wins; otherwise existence, then METHOD:HASH format, then
    /// the hash service verdict supplied by the caller.
    pub fn remote_file_status(&mut self, entry: &mut RemoteListingFileEntry,
                              exists_on_disk: bool, hash_matches: bool)
        -> RemoteAssetFileStatus {
        if let Some(status) = entry.file_status { return status; }
        self.checks_performed += 1;
        if !exists_on_disk { return self.remember(entry, RemoteAssetFileStatus::NotOnDisk); }
        if split_hash(&entry.download_url.hash).is_none() {
            return self.remember(entry, RemoteAssetFileStatus::NoMatch);
        }
        self.remember(entry, if hash_matches { RemoteAssetFileStatus::Match }
                             else { RemoteAssetFileStatus::NoMatch })
    }
}
pub fn split_hash(hash_with_method: &str) -> Option<(String, String)> {
    let (method, hex) = hash_with_method.split_once(':')?;
    if method.is_empty() || hex.is_empty() { return None; }
    Some((method.to_ascii_lowercase(), hex.to_string()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn caching_and_format() {
        let mut checker = FileStatusChecker::new("/lib");
        let mut e = RemoteListingFileEntry { local_path: "a.blend".into(),
            download_url: UrlWithHash { url: "https://x".into(), hash: "SHA256:abcd".into() },
            size_in_bytes: 10, file_status: None };
        assert_eq!(checker.remote_file_status(&mut e, true, true), RemoteAssetFileStatus::Match);
        assert_eq!(checker.remote_file_status(&mut e, false, false), RemoteAssetFileStatus::Match);
        assert_eq!(checker.checks_performed, 1);
        assert_eq!(split_hash("SHA256:abcd").unwrap().0, "sha256");
        assert!(split_hash("abcd").is_none());
    }
}
