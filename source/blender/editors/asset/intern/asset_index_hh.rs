//! ReadingResult<T> success/failure/cancelled type with warnings, plus index helpers.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_index.hh` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_index.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 254;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadingType { Success, Failure, Cancelled }
#[derive(Clone, Debug, PartialEq)]
pub struct ReadingResult<T = ()> { pub ty: ReadingType, pub failure_reason: String,
    pub success_value: Option<T>, pub warnings: Vec<String> }
impl<T> ReadingResult<T> {
    pub fn success(value: T) -> Self { Self { ty: ReadingType::Success,
        failure_reason: String::new(), success_value: Some(value), warnings: Vec::new() } }
    pub fn failure(reason: &str) -> Self { Self { ty: ReadingType::Failure,
        failure_reason: reason.into(), success_value: None, warnings: Vec::new() } }
    pub fn cancelled() -> Self { Self { ty: ReadingType::Cancelled,
        failure_reason: String::new(), success_value: None, warnings: Vec::new() } }
    pub fn is_success(&self) -> bool { self.ty == ReadingType::Success }
    pub fn is_failure(&self) -> bool { self.ty == ReadingType::Failure }
    pub fn is_cancelled(&self) -> bool { self.ty == ReadingType::Cancelled }
    pub fn has_warnings(&self) -> bool { !self.warnings.is_empty() }
    pub fn append_warning(&mut self, warning: String) {
        debug_assert!(self.is_success());
        self.warnings.push(warning);
    }
    pub fn move_warnings_from<U>(&mut self, other: &mut ReadingResult<U>) {
        debug_assert!(self.is_success(), "warnings only move into a success result");
        self.warnings.append(&mut other.warnings);
    }
    pub fn without_success_value(&self) -> ReadingResult<()> {
        ReadingResult { ty: self.ty, failure_reason: self.failure_reason.clone(),
                        success_value: None, warnings: self.warnings.clone() }
    }
    pub fn value(&self) -> Option<&T> {
        if self.is_success() { self.success_value.as_ref() } else { None }
    }
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> ReadingResult<U> {
        ReadingResult { ty: self.ty, failure_reason: self.failure_reason,
            success_value: self.success_value.map(f), warnings: self.warnings }
    }
}
impl ReadingResult<()> {
    pub fn success_unit() -> Self { Self::success(()) }
}
/// Failure/cancelled convert freely; a valued success cannot convert (the
/// caller must drop the value explicitly via `without_success_value`).
pub fn convert_unit<T>(result: &ReadingResult<T>) -> Option<ReadingResult<()>> {
    if result.is_success() && result.success_value.is_some() { return None; }
    Some(result.without_success_value())
}
pub type Timestamp = i64;
pub fn file_older_than_timestamp(file_mtime: Option<Timestamp>, timestamp: Timestamp) -> Option<bool> {
    file_mtime.map(|m| m < timestamp)
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetMetaData { pub catalog_id: String, pub catalog_name: String,
    pub tags: Vec<String>, pub author: String, pub description: String,
    pub copyright: String, pub license: String, pub preferred_import_method: Option<String> }
/// Build metadata from a serialized dictionary stand-in (key/value pairs).
pub fn asset_metadata_from_dictionary(entries: &[(String, String)]) -> AssetMetaData {
    let get = |k: &str| entries.iter().find(|(key, _)| key == k)
        .map(|(_, v)| v.clone()).unwrap_or_default();
    let tags = entries.iter().filter(|(k, _)| k == "tags").map(|(_, v)| v.clone()).collect();
    let method = get("preferred_import_method");
    AssetMetaData { catalog_id: get("catalog_id"), catalog_name: get("catalog_name"), tags,
        author: get("author"), description: get("description"), copyright: get("copyright"),
        license: get("license"),
        preferred_import_method: if method.is_empty() { None } else { Some(method) } }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn result_states() {
        let mut ok = ReadingResult::success(3);
        ok.append_warning("w".into());
        assert!(ok.is_success() && ok.has_warnings() && ok.value() == Some(&3));
        assert!(convert_unit(&ok).is_none());
        let fail: ReadingResult<i32> = ReadingResult::failure("nope");
        assert!(fail.is_failure() && convert_unit(&fail).unwrap().is_failure());
        assert!(ReadingResult::<i32>::cancelled().is_cancelled());
    }
    #[test] fn metadata_dict() {
        let m = asset_metadata_from_dictionary(&[
            ("author".into(), "Ada".into()), ("tags".into(), "hero".into())]);
        assert_eq!(m.author, "Ada");
        assert_eq!(m.tags, vec!["hero".to_string()]);
    }
}
