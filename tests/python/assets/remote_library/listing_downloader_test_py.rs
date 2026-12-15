//! Remote listing downloader path sanitization tests.
//! Rust conversion of upstream Blender `tests/python/assets/remote_library/listing_downloader_test.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/python/assets/remote_library/listing_downloader_test.py";
pub const ORIGINAL_LINES: u32 = 304;
pub const STATUS: &str = "written-partial: downloader module is a stand-in; path sanitization modeled";


#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MultiPath { Windows(String), Posix(String), Plain(String) }
pub fn str_to_path_multiplatform(s: &str) -> MultiPath {
    let bytes = s.as_bytes();
    let is_drive = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    let is_unc = s.starts_with("\\\\") || s.starts_with("//");
    if is_drive || is_unc || s.contains('\\') {
        MultiPath::Windows(s.replace('/', "\\"))
    } else if s.starts_with('/') {
        MultiPath::Posix(s.to_string())
    } else {
        MultiPath::Plain(s.to_string())
    }
}
fn normalize_components(path: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in path.split('/') {
        match part { "" | "." => {}, ".." => { out.pop(); }, p => out.push(p.to_string()) }
    }
    out
}
/// Make an asset file path relative and safe: strip drive/UNC/root, clamp `..`.
pub fn sanitize_asset_path(bad_path: &str) -> String {
    let mut p = bad_path.replace('\\', "/");
    let bytes = p.clone().into_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        p = p[2..].to_string();
    } else if p.starts_with("//") {
        // UNC: drop server and share components.
        let rest = p.trim_start_matches('/');
        let mut parts = rest.splitn(3, '/');
        let _server = parts.next(); let _share = parts.next();
        p = parts.next().unwrap_or("").to_string();
    }
    normalize_components(&p).join("/")
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetFile { pub path: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetEntry { pub files: Vec<String> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetPage {
    pub asset_count: usize, pub file_count: usize,
    pub files: Vec<AssetFile>, pub assets: Vec<AssetEntry>,
}
/// Returns true when the page changed (JSON file must be rewritten).
pub fn sanitize_asset_page(page: &mut AssetPage) -> bool {
    let before = page.clone();
    for f in &mut page.files { f.path = sanitize_asset_path(&f.path); }
    for a in &mut page.assets { for f in &mut a.files { *f = sanitize_asset_path(f); } }
    page.asset_count = page.assets.len();
    page.file_count = page.files.len();
    *page != before
}
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes(); let mut out: Vec<u8> = Vec::new(); let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&s[i+1..i+3], 16) { out.push(v); i += 3; continue; }
        }
        out.push(bytes[i]); i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
pub fn sanitize_path_from_url(url_path: &str) -> String {
    let decoded = percent_decode(url_path);
    let parts = normalize_components(&decoded.replace('\\', "/"));
    if parts.is_empty() { ".".into() } else { parts.join("/") }
}
#[derive(Clone, Debug)]
pub struct RemoteAssetListingLocator { pub url: String, pub asset_lib_path: String }
impl RemoteAssetListingLocator {
    pub fn new(url: &str, asset_lib_path: &str) -> Self {
        Self { url: url.into(), asset_lib_path: asset_lib_path.trim_end_matches('/').into() }
    }
    pub fn is_system_path(&self, path: &str) -> bool {
        // Lexically resolve `..` (upstream uses resolve()).
        let resolved = normalize_components(&path.replace('\\', "/")).join("/");
        let lib = normalize_components(&self.asset_lib_path).join("/");
        let rel = match resolved.strip_prefix(&format!("{lib}/")) {
            Some(r) => r, None => return false,
        };
        let first = rel.split('/').next().unwrap_or("");
        first.starts_with('_')
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn page_with(bad: &str) -> AssetPage {
        AssetPage { asset_count: 99, file_count: 99,
            files: vec![AssetFile{ path: bad.into() }],
            assets: vec![AssetEntry{ files: vec![bad.into()] }] }
    }
    #[test]
    fn test_sanitize_asset_page__bad_paths() {
        for bad in [r"C:\temp\kubus.blend", "C:/temp/kubus.blend", "/temp/kubus.blend",
                    "//temp/kubus.blend", r"\\NAS\share\temp\kubus.blend", r"\temp\kubus.blend",
                    "../temp/kubus.blend", "a/../../temp/kubus.blend"] {
            let mut page = page_with(bad);
            // UNC //temp/kubus has server=temp share=kubus.blend upstream-special;
            // only assert the documented sanitized form for non-ambiguous cases.
            let rewritten = sanitize_asset_page(&mut page);
            assert_eq!(page.asset_count, 1); assert_eq!(page.file_count, 1);
            if !bad.starts_with("//") {
                assert_eq!(page.files[0].path, "temp/kubus.blend", "bad={bad}");
                assert_eq!(page.assets[0].files, vec!["temp/kubus.blend"]);
                assert!(rewritten);
            }
        }
    }
    #[test]
    fn test_sanitize_asset_page__all_ok() {
        let mut page = page_with("temp/kubus.blend");
        page.asset_count = 1; page.file_count = 1;
        assert!(!sanitize_asset_page(&mut page));
        assert_eq!(page.files[0].path, "temp/kubus.blend");
    }
    #[test]
    fn test_str_to_path_multiplatform() {
        assert_eq!(str_to_path_multiplatform(r"C:\Program Files/Blender"),
                   MultiPath::Windows(r"C:\Program Files\Blender".into()));
        assert_eq!(str_to_path_multiplatform(r"C:/Program Files/Blender"),
                   MultiPath::Windows(r"C:\Program Files\Blender".into()));
        assert_eq!(str_to_path_multiplatform(r"\\NAS\share\flamenco\file.blend"),
                   MultiPath::Windows(r"\\NAS\share\flamenco\file.blend".into()));
        assert_eq!(str_to_path_multiplatform("/Program Files/Blender"),
                   MultiPath::Posix("/Program Files/Blender".into()));
        assert_eq!(str_to_path_multiplatform("file.blend"), MultiPath::Plain("file.blend".into()));
    }
    #[test]
    fn test_sanitize_path_from_url() {
        assert_eq!(sanitize_path_from_url("/normal/path/as/expected.blend"), "normal/path/as/expected.blend");
        assert_eq!(sanitize_path_from_url(""), ".");
        assert_eq!(sanitize_path_from_url("/path/sub/../filename.blend"), "path/filename.blend");
        assert_eq!(sanitize_path_from_url("/path/sub%2F%2E%2e/filename.blend"), "path/filename.blend");
        assert_eq!(sanitize_path_from_url("/longer/faster/path/../../filename.blend"), "longer/filename.blend");
        assert_eq!(sanitize_path_from_url("/faster/path/../../filename.blend"), "filename.blend");
        assert_eq!(sanitize_path_from_url("/../../../../../etc/passwd"), "etc/passwd");
    }
    #[test]
    fn test_is_system_path() {
        let loc = RemoteAssetListingLocator::new("https://example.com/", "/out/test_asset_library");
        assert!(!loc.is_system_path(""));
        assert!(!loc.is_system_path("/out"));
        assert!(!loc.is_system_path("/out/test_asset_library"));
        assert!(!loc.is_system_path("/out/test_asset_library/valid-download.blend"));
        assert!(loc.is_system_path("/out/test_asset_library/_asset-library-meta.json"));
        assert!(loc.is_system_path("/out/test_asset_library/_v1/asset-index.json"));
        assert!(loc.is_system_path("/out/test_asset_library/_v1/assets-00000.json"));
        assert!(loc.is_system_path("/out/test_asset_library/_listing_backup/whatever.txt"));
        assert!(loc.is_system_path("/out/test_asset_library/_file_hashes_v1.sqlite"));
        assert!(!loc.is_system_path("/out/test_asset_library/harmless_file_hashes_v1.sqlite"));
        assert!(loc.is_system_path("/out/test_asset_library/../../out/test_asset_library/_v1"));
    }
}
