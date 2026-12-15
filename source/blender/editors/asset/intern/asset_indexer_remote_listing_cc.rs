//! Remote listing entry move semantics, meta-file reading, API-version choice and report plumbing.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_indexer_remote_listing.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_indexer_remote_listing.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 306;

/// Conversion status of this file.
pub const STATUS: &str = "written";
use std::collections::BTreeMap;
pub const LOG_CHANNEL: &str = "asset.remote_listing";
pub const REMOTE_LIBRARY_TOP_META_FILE_NAME: &str = "_asset-library-meta.json";
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UrlWithHash { pub url: String, pub hash: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RemoteListingAssetEntry { pub name: String, pub idcode: i16,
    pub online_min_version: Option<i32>, pub online_until_version: Option<i32> }
impl RemoteListingAssetEntry {
    pub fn is_empty(&self) -> bool { self.idcode == 0 }
    /// Move construction: source is left empty (datablock info reset).
    pub fn move_from(other: &mut Self) -> Self { std::mem::take(other) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadingType { Success, Failure, Cancelled }
#[derive(Clone, Debug, PartialEq)]
pub struct ReadingResult<T = ()> { pub ty: ReadingType, pub failure_reason: String,
    pub success_value: Option<T>, pub warnings: Vec<String> }
impl<T> ReadingResult<T> {
    pub fn success(v: T) -> Self { Self { ty: ReadingType::Success, failure_reason: String::new(),
        success_value: Some(v), warnings: Vec::new() } }
    pub fn failure(r: String) -> Self { Self { ty: ReadingType::Failure, failure_reason: r,
        success_value: None, warnings: Vec::new() } }
    pub fn cancelled() -> Self { Self { ty: ReadingType::Cancelled, failure_reason: String::new(),
        success_value: None, warnings: Vec::new() } }
    pub fn is_success(&self) -> bool { self.ty == ReadingType::Success }
    pub fn without_success_value(&self) -> ReadingResult<()> {
        ReadingResult { ty: self.ty, failure_reason: self.failure_reason.clone(),
                        success_value: None, warnings: self.warnings.clone() }
    }
}
pub fn parse_url_with_hash_dict(dict: Option<&[(String, String)]>) -> Option<UrlWithHash> {
    let dict = dict?;
    let get = |k: &str| dict.iter().find(|(key, _)| key == k).map(|(_, v)| v.clone());
    Some(UrlWithHash { url: get("url")?, hash: get("hash").unwrap_or_default() })
}
pub type Timestamp = i64;
pub fn file_older_than_timestamp(mtime: Option<Timestamp>, ts: Timestamp) -> Option<bool> {
    mtime.map(|m| m < ts)
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetLibraryMeta { pub api_versions: BTreeMap<String, UrlWithHash> }
#[derive(Clone, Debug, PartialEq)]
pub enum MetaInput { Missing, NotJson, NotDictionary, NoApiVersions,
    Versions(Vec<(String, Option<Vec<(String, String)>>)>) }
pub fn meta_read(root_dirpath: &str, exists: bool, mtime: Option<Timestamp>,
                 ignore_before: Option<Timestamp>, input: MetaInput)
    -> (ReadingResult<AssetLibraryMeta>, Vec<String>) {
    let filepath = format!("{root_dirpath}/{REMOTE_LIBRARY_TOP_META_FILE_NAME}");
    let fail = |msg: String| (ReadingResult::failure(msg), Vec::new());
    if !exists { return fail(format!("file does not exist: {filepath}")); }
    if let Some(cutoff) = ignore_before {
        match file_older_than_timestamp(mtime, cutoff) {
            None => return fail(format!("file does not exist: {filepath}")),
            Some(true) => return fail(format!("file is too old: {filepath}")),
            Some(false) => {}
        }
    }
    match input {
        MetaInput::Missing => fail(format!("file does not exist: {filepath}")),
        MetaInput::NotJson => fail(format!("file does not contain JSON: {filepath}")),
        MetaInput::NotDictionary => fail(format!("file is not a JSON dictionary: {filepath}")),
        MetaInput::NoApiVersions => fail(format!("no API versions defined: {filepath}")),
        MetaInput::Versions(versions) => {
            let mut meta = AssetLibraryMeta::default();
            let mut warnings = Vec::new();
            for (version, dict) in &versions {
                match parse_url_with_hash_dict(dict.as_deref()) {
                    Some(u) => { meta.api_versions.insert(version.clone(), u); }
                    None => warnings.push(format!(
                        "Error reading asset listing API version '{version}' in {filepath} - ignoring")),
                }
            }
            (ReadingResult::success(meta), warnings)
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ApiVersionInfo { pub version_nr: u32, pub listing_relpath: String, pub listing_hash: String }
pub const READABLE_VERSIONS: [(u32, &str); 1] = [(1, "v1")];
pub fn choose_api_version(meta: &AssetLibraryMeta) -> ReadingResult<ApiVersionInfo> {
    for (nr, name) in READABLE_VERSIONS {
        if let Some(u) = meta.api_versions.get(name) {
            return ReadingResult::success(ApiVersionInfo { version_nr: nr,
                listing_relpath: u.url.clone(), listing_hash: u.hash.clone() });
        }
    }
    ReadingResult::failure(
        "remote does not offer an API version supported by this version of Blender".into())
}
#[derive(Clone, Debug, PartialEq)]
pub enum Report { Error(String), Warning(String) }
/// Translate a reading result into reports; returns whether reading succeeded.
pub fn report_result(result: &ReadingResult<()>, library_name: &str) -> (bool, Vec<Report>) {
    match result.ty {
        ReadingType::Failure => (false, vec![
            Report::Error(format!("Asset Library '{library_name}': {}", result.failure_reason)),
            Report::Error(format!(
                "Could not read asset listing '{library_name}', see Info Editor for details"))]),
        ReadingType::Cancelled => (false, Vec::new()),
        ReadingType::Success => {
            let mut reports: Vec<Report> = result.warnings.iter()
                .map(|w| Report::Warning(format!("Asset Library '{library_name}': {w}"))).collect();
            if !result.warnings.is_empty() {
                reports.push(Report::Warning(format!(
                    "Could not read asset listing for '{library_name}', see Info Editor for details")));
            }
            (true, reports)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn meta_and_version_choice() {
        let (meta, warnings) = meta_read("/lib", true, Some(10), Some(5),
            MetaInput::Versions(vec![
                ("v1".into(), Some(vec![("url".into(), "_v1/asset-index.json".into()),
                                        ("hash".into(), "sha256:x".into())])),
                ("v9".into(), None)]));
        assert!(meta.is_success());
        assert_eq!(warnings.len(), 1);
        let info = choose_api_version(meta.success_value.as_ref().unwrap());
        assert_eq!(info.success_value.unwrap().version_nr, 1);
    }
    #[test] fn old_meta_fails() {
        let (r, _) = meta_read("/lib", true, Some(1), Some(5), MetaInput::NotJson);
        assert!(r.failure_reason.contains("too old"));
    }
}
