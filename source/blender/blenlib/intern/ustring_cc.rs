//! Rust port of upstream Blender file `source/blender/blenlib/intern/ustring.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/ustring.cc";
pub const ORIGINAL_LINES: u32 = 67;
pub const STATUS: &str = "written";

//! Global interned-string table behind `UString`
//! (`ustring_ensure_entry`, `UString::find`). Upstream uses a
//! concurrent set reserved for 16384 entries; here a `RwLock` map
//! from string to leaked `'static` entry gives the same guarantee:
//! equal strings share one entry, so equality is pointer equality.
//! The empty string uses a shared empty entry, skipping the table.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{OnceLock, RwLock};

/// Unique storage for one interned string (`detail::UStringEntry`).
#[derive(Debug, PartialEq, Eq)]
pub struct UStringEntry {
    pub str: String,
    pub hash: u64,
}

fn hash_string(s: &str) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

fn empty_entry() -> &'static UStringEntry {
    static EMPTY: OnceLock<UStringEntry> = OnceLock::new();
    EMPTY.get_or_init(|| UStringEntry { str: String::new(), hash: hash_string("") })
}

fn table() -> &'static RwLock<HashMap<String, &'static UStringEntry>> {
    static TABLE: OnceLock<RwLock<HashMap<String, &'static UStringEntry>>> = OnceLock::new();
    TABLE.get_or_init(|| RwLock::new(HashMap::with_capacity(16384)))
}

/// `detail::ustring_ensure_entry(StringRef)`.
pub fn ustring_ensure_entry(s: &str) -> &'static UStringEntry {
    if s.is_empty() {
        return empty_entry();
    }
    if let Some(e) = table().read().unwrap().get(s) {
        return e;
    }
    let mut map = table().write().unwrap();
    if let Some(e) = map.get(s) {
        return e;
    }
    // Entries live for the process lifetime, like upstream's table.
    let entry: &'static UStringEntry = Box::leak(Box::new(UStringEntry {
        str: s.to_owned(),
        hash: hash_string(s),
    }));
    map.insert(s.to_owned(), entry);
    entry
}

/// Interned string handle (`UString`); copyable, pointer-equal.
#[derive(Clone, Copy, Debug)]
pub struct UString {
    ptr: &'static UStringEntry,
}

impl UString {
    pub fn new(s: &str) -> Self {
        Self { ptr: ustring_ensure_entry(s) }
    }
    /// `UString::find`: existing entry only, no insertion.
    pub fn find(s: &str) -> Option<Self> {
        if s.is_empty() {
            return Some(Self::default());
        }
        table().read().unwrap().get(s).map(|ptr| Self { ptr })
    }
    pub fn ref_str(&self) -> &str {
        &self.ptr.str
    }
    pub fn hash(&self) -> u64 {
        self.ptr.hash
    }
    pub fn size(&self) -> usize {
        self.ptr.str.len()
    }
    pub fn is_empty(&self) -> bool {
        self.ptr.str.is_empty()
    }
}
impl Default for UString {
    fn default() -> Self {
        Self { ptr: empty_entry() }
    }
}
impl PartialEq for UString {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.ptr, other.ptr)
    }
}
impl Eq for UString {}
impl PartialEq<str> for UString {
    fn eq(&self, other: &str) -> bool {
        self.ref_str() == other
    }
}
impl Hash for UString {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u64(self.ptr.hash);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interning_identity() {
        let a = UString::new("blender-rust-ustring-test");
        let b = UString::new("blender-rust-ustring-test");
        assert_eq!(a, b);
        assert!(std::ptr::eq(a.ptr, b.ptr));
        assert_eq!(UString::find("blender-rust-ustring-test"), Some(a));
        assert_eq!(UString::find("blender-rust-ustring-absent-xyz"), None);
        assert!(UString::default().is_empty());
    }
}
