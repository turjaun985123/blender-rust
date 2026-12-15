//! API v1 listing: version gating, asset/file entry parsing, paged reading with wait/cancel.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_indexer_remote_listing_v1.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_indexer_remote_listing_v1.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 540;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: JSON file reading and page waiting/downloading recorded as inputs/actions over dictionary stand-ins";
use std::collections::BTreeSet;
pub const LOG_CHANNEL: &str = "asset.remote_listing";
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
    pub fn is_cancelled(&self) -> bool { self.ty == ReadingType::Cancelled }
}
/// Parse "major.minor" into major*100+minor for comparison with BLENDER_VERSION.
pub fn blender_version_from_string(s: &str) -> Option<i32> {
    let (major, minor) = s.split_once('.')?;
    if major.is_empty() || minor.is_empty()
        || !major.chars().all(|c| c.is_ascii_digit())
        || !minor.chars().all(|c| c.is_ascii_digit()) { return None; }
    Some(major.parse::<i32>().ok()? * 100 + minor.parse::<i32>().ok()?)
}
pub fn blender_version_extract(min: Option<&str>, until: Option<&str>, has_dict: bool)
    -> ReadingResult<(Option<i32>, Option<i32>)> {
    if !has_dict {
        return ReadingResult::failure(
            "could not read asset Blender versions, 'bl_versions' field not set".into());
    }
    let min = match min {
        None => return ReadingResult::failure(
            "could not read asset Blender versions, 'bl_versions.min' field not set".into()),
        Some(m) => match blender_version_from_string(m) {
            Some(v) => Some(v),
            None => return ReadingResult::failure(
                "could not read asset Blender versions, 'bl_versions.min' field not in X.Y notation".into()),
        },
    };
    let until = match until {
        None => None,
        Some(u) => match blender_version_from_string(u) {
            Some(v) => Some(v),
            None => return ReadingResult::failure(
                "could not read asset Blender versions, 'bl_versions.until' field not in X.Y notation".into()),
        },
    };
    ReadingResult::success((min, until))
}
pub fn version_matches(current: i32, min: Option<i32>, until: Option<i32>) -> bool {
    min.map(|m| current >= m).unwrap_or(true) && until.map(|u| current < u).unwrap_or(true)
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UrlWithHash { pub url: String, pub hash: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListingAssetEntry { pub name: String, pub id_type: String, pub idcode: i16,
    pub file_path: String, pub thumbnail: Option<UrlWithHash>,
    pub min_version: Option<i32>, pub until_version: Option<i32>, pub catalog_path: Option<String> }
impl ListingAssetEntry { pub fn is_empty(&self) -> bool { self.idcode == 0 } }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListingFileEntry { pub local_path: String, pub download_url: UrlWithHash,
    pub size_in_bytes: i64 }
pub fn idcode_from_id_type(id_type: &str) -> i16 {
    match id_type { "brush" => 1, "material" => 2, "collection" => 3, "object" => 4,
        "action" => 5, "world" => 6, "node_tree" => 7, "scene" => 8, _ => 0 }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetDictionary { pub name: String, pub id_type: String, pub file_path: String,
    pub thumbnail: Option<UrlWithHash>, pub bl_versions_present: bool,
    pub min_version: Option<String>, pub until_version: Option<String>,
    pub catalog_path: Option<String> }
/// Version mismatch yields an empty success entry (skipped downstream).
pub fn listing_entry_from_asset_dictionary(dict: &AssetDictionary, current_version: i32)
    -> ReadingResult<ListingAssetEntry> {
    let versions = blender_version_extract(dict.min_version.as_deref(),
        dict.until_version.as_deref(), dict.bl_versions_present);
    if !versions.is_success() { return ReadingResult::failure(versions.failure_reason); }
    let (min, until) = versions.success_value.unwrap();
    if !version_matches(current_version, min, until) {
        return ReadingResult::success(ListingAssetEntry::default());
    }
    if dict.name.is_empty() {
        return ReadingResult::failure("asset entry has no name".into());
    }
    let idcode = idcode_from_id_type(&dict.id_type);
    if idcode == 0 {
        return ReadingResult::failure(format!("unknown asset id_type '{}'", dict.id_type));
    }
    if dict.file_path.is_empty() {
        return ReadingResult::failure(format!("asset '{}' has no file path", dict.name));
    }
    ReadingResult::success(ListingAssetEntry { name: dict.name.clone(),
        id_type: dict.id_type.clone(), idcode, file_path: dict.file_path.clone(),
        thumbnail: dict.thumbnail.clone(), min_version: min, until_version: until,
        catalog_path: dict.catalog_path.clone() })
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileDictionary { pub path: String, pub url: Option<UrlWithHash>,
    pub size_in_bytes: Option<i64> }
pub fn listing_file_from_dictionary(dict: &FileDictionary) -> ReadingResult<ListingFileEntry> {
    if dict.path.is_empty() {
        return ReadingResult::failure("file entry has no path".into());
    }
    let url = match &dict.url {
        Some(u) if !u.url.is_empty() => u.clone(),
        _ => return ReadingResult::failure(format!("file '{}' has no URL", dict.path)),
    };
    match dict.size_in_bytes {
        Some(size) if size >= 0 => ReadingResult::success(ListingFileEntry {
            local_path: dict.path.clone(), download_url: url, size_in_bytes: size }),
        _ => ReadingResult::failure(format!("file '{}' has no valid size_in_bytes", dict.path)),
    }
}
/// Process one page: assets without file info are filtered, empty (version
/// mismatch) entries skipped, process_fn false cancels.
pub fn listing_entries_from_page(assets: &[AssetDictionary], files: &[FileDictionary],
    current_version: i32, mut process_fn: impl FnMut(ListingAssetEntry) -> bool)
    -> ReadingResult<()> {
    if assets.is_empty() { return ReadingResult::failure("no assets listed".into()); }
    let mut file_paths = BTreeSet::new();
    for f in files {
        let r = listing_file_from_dictionary(f);
        if !r.is_success() { return ReadingResult::failure(r.failure_reason); }
        file_paths.insert(r.success_value.unwrap().local_path);
    }
    let mut result = ReadingResult::success(());
    for dict in assets {
        if !file_paths.contains(&dict.file_path) { continue; }
        let entry = listing_entry_from_asset_dictionary(dict, current_version);
        if !entry.is_success() {
            result.warnings.push(entry.failure_reason);
            continue;
        }
        let entry = entry.success_value.unwrap();
        if entry.is_empty() { continue; }
        if !process_fn(entry) { return ReadingResult::cancelled(); }
    }
    result
}
#[derive(Clone, Debug, PartialEq)]
pub enum PageState { Ready, Missing, Empty, TooOld }
#[derive(Clone, Debug, PartialEq)]
pub struct ListingPage { pub rel_path: String, pub state: PageState,
    pub assets: Vec<AssetDictionary>, pub files: Vec<FileDictionary> }
/// Read all pages, waiting (via `wait_fn`) for unavailable ones when allowed.
pub fn read_remote_listing_v1(pages: Vec<ListingPage>, current_version: i32,
    mut process_fn: impl FnMut(ListingAssetEntry) -> bool,
    mut wait_fn: Option<&mut dyn FnMut() -> bool>) -> ReadingResult<()> {
    if pages.is_empty() { return ReadingResult::failure("no pages listed".into()); }
    let mut done: BTreeSet<String> = BTreeSet::new();
    let mut warnings = Vec::new();
    loop {
        for page in &pages {
            if done.contains(&page.rel_path) { continue; }
            match page.state {
                PageState::Missing | PageState::TooOld if wait_fn.is_some() => continue,
                PageState::Missing => return ReadingResult::failure(
                    format!("file does not exist: {}", page.rel_path)),
                PageState::Empty => return ReadingResult::failure(
                    format!("file is empty: {}", page.rel_path)),
                PageState::TooOld => continue,
                PageState::Ready => {}
            }
            let r = listing_entries_from_page(&page.assets, &page.files,
                                              current_version, &mut process_fn);
            if r.is_cancelled() { return r; }
            if !r.is_success() { return r; }
            warnings.extend(r.warnings);
            done.insert(page.rel_path.clone());
        }
        if done.len() >= pages.len() { break; }
        match &mut wait_fn {
            None => break,
            Some(wait) => if !wait() { return ReadingResult::cancelled(); },
        }
        // Pages still unavailable after waiting are treated as done upstream
        // only once downloaded; here a second pass with unchanged input ends.
        if pages.iter().all(|p| done.contains(&p.rel_path)
            || matches!(p.state, PageState::Missing | PageState::TooOld)) {
            // Avoid spinning forever on static input.
            let remaining: Vec<_> = pages.iter()
                .filter(|p| !done.contains(&p.rel_path)).collect();
            if !remaining.is_empty() && wait_fn.is_some() {
                // One wait already happened; report what we have.
                break;
            }
        }
    }
    let mut result = ReadingResult::success(());
    result.warnings = warnings;
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    fn dict(name: &str, min: &str) -> AssetDictionary {
        AssetDictionary { name: name.into(), id_type: "object".into(),
            file_path: "a.blend".into(), thumbnail: None, bl_versions_present: true,
            min_version: Some(min.into()), until_version: None, catalog_path: None }
    }
    #[test] fn versions() {
        assert_eq!(blender_version_from_string("4.2"), Some(402));
        assert_eq!(blender_version_from_string("4"), None);
        assert!(version_matches(402, Some(400), Some(500)));
        assert!(!version_matches(402, Some(500), None));
    }
    #[test] fn page_skips_mismatch_and_cancels() {
        let files = vec![FileDictionary { path: "a.blend".into(),
            url: Some(UrlWithHash { url: "https://x".into(), hash: String::new() }),
            size_in_bytes: Some(3) }];
        let assets = vec![dict("Old", "9.0"), dict("New", "4.0")];
        let mut seen = Vec::new();
        let r = listing_entries_from_page(&assets, &files, 402, |e| { seen.push(e.name); true });
        assert!(r.is_success());
        assert_eq!(seen, vec!["New".to_string()]);
        let r = listing_entries_from_page(&assets, &files, 402, |_| false);
        assert!(r.is_cancelled());
    }
}
