//! URL-with-hash dictionary parsing declaration.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_indexer_remote_listing.hh` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_indexer_remote_listing.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 35;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UrlWithHash { pub url: String, pub hash: String }
/// Parse `{url: ..., hash: ...}`; missing URL yields `None`, missing hash
/// yields an empty hash (off-spec but workable).
pub fn parse_url_with_hash_dict(dict: Option<&[(String, String)]>) -> Option<UrlWithHash> {
    let dict = dict?;
    let get = |k: &str| dict.iter().find(|(key, _)| key == k).map(|(_, v)| v.clone());
    let url = get("url")?;
    if url.is_empty() { return None; }
    Some(UrlWithHash { url, hash: get("hash").unwrap_or_default() })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn parse() {
        let d = vec![("url".into(), "https://some.url/".into()),
                     ("hash".into(), "sha256:abcd".into())];
        assert_eq!(parse_url_with_hash_dict(Some(&d)).unwrap().hash, "sha256:abcd");
        assert!(parse_url_with_hash_dict(None).is_none());
        let no_url = vec![("hash".into(), "sha256:abcd".into())];
        assert!(parse_url_with_hash_dict(Some(&no_url)).is_none());
        let no_hash = vec![("url".into(), "https://x".into())];
        assert_eq!(parse_url_with_hash_dict(Some(&no_hash)).unwrap().hash, "");
    }
}
