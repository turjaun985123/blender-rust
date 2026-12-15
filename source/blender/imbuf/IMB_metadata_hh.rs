//! Rust equivalent of upstream `source/blender/imbuf/IMB_metadata.hh` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/IMB_metadata.hh";
pub const ORIGINAL_LINES: u32 = 64;
pub const STATUS: &str = "written";

//! Image metadata: ordered key/value string pairs (the "metadata" IDProperty
//! group upstream; a plain ordered map here).

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImBufMetadataFields { fields: Vec<(String, String)> }

impl ImBufMetadataFields {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.fields.len() }
    pub fn is_empty(&self) -> bool { self.fields.is_empty() }
    /// First value stored under `key`, if any.
    pub fn get_field(&self, key: &str) -> Option<&str> {
        self.fields.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }
    /// Overwrite the first field with `key`, or append a new one.
    pub fn set_field(&mut self, key: &str, value: &str) {
        if let Some(slot) = self.fields.iter_mut().find(|(k, _)| k == key) {
            slot.1 = value.to_owned();
        } else {
            self.fields.push((key.to_owned(), value.to_owned()));
        }
    }
    pub fn remove_field(&mut self, key: &str) -> bool {
        let before = self.fields.len();
        self.fields.retain(|(k, _)| k != key);
        self.fields.len() != before
    }
    pub fn clear(&mut self) { self.fields.clear(); }
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.fields.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }
    /// Invoke `cb` for every stored field (upstream foreach callback).
    pub fn foreach<F: FnMut(&str, &str)>(&self, mut cb: F) {
        for (k, v) in &self.fields { cb(k, v); }
    }
}

/// Ensure `metadata` holds a value (no-op when already present).
pub fn imb_metadata_ensure(metadata: &mut Option<ImBufMetadataFields>) {
    if metadata.is_none() { *metadata = Some(ImBufMetadataFields::new()); }
}
pub fn imb_metadata_free(metadata: &mut Option<ImBufMetadataFields>) { *metadata = None; }
pub fn imb_metadata_get_field<'a>(metadata: Option<&'a ImBufMetadataFields>, key: &str) -> Option<&'a str> {
    metadata.and_then(|m| m.get_field(key))
}
pub fn imb_metadata_set_field(metadata: &mut ImBufMetadataFields, key: &str, value: &str) {
    metadata.set_field(key, value);
}
/// Copy all fields from `src` into `dst`, replacing its contents.
pub fn imb_metadata_copy(dst: &mut Option<ImBufMetadataFields>, src: Option<&ImBufMetadataFields>) {
    *dst = src.cloned();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn set_get_overwrite() {
        let mut m = None;
        imb_metadata_ensure(&mut m);
        let m = m.as_mut().unwrap();
        imb_metadata_set_field(m, "Software", "Blender");
        imb_metadata_set_field(m, "Software", "Other");
        assert_eq!(m.len(), 1);
        assert_eq!(imb_metadata_get_field(Some(m), "Software"), Some("Other"));
        let mut seen = Vec::new();
        m.foreach(|k, v| seen.push((k.to_owned(), v.to_owned())));
        assert_eq!(seen.len(), 1);
    }
}
