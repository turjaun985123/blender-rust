//! Rust port of upstream Blender file `source/blender/blenlib/BLI_ustring.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_ustring.hh";
pub const ORIGINAL_LINES: u32 = 212;
pub const STATUS: &str = "written";

//! Interned unique strings (`UString`, `detail::UStringEntry`):
//! equal strings share one global entry, so equality and hashing
//! are pointer/cached-hash operations. The table implementation is
//! in `intern/ustring.cc`; this header port is self-contained.
//! The `_ustr` literal operator becomes the `ustr!` macro /
//! `UString::from_static` (cached once per call site via the table).

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{OnceLock, RwLock};

/// Unique storage for a string (`detail::UStringEntry`).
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

/// `detail::ustring_ensure_entry`.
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
    let entry: &'static UStringEntry = Box::leak(Box::new(UStringEntry {
        str: s.to_owned(),
        hash: hash_string(s),
    }));
    map.insert(s.to_owned(), entry);
    entry
}

/// Interned string (`UString`).
#[derive(Clone, Copy, Debug)]
pub struct UString {
    ptr: &'static UStringEntry,
}
impl UString {
    /// `EMPTY_ENTRY`.
    pub fn empty_entry() -> &'static UStringEntry {
        empty_entry()
    }
    pub fn new(s: &str) -> Self {
        Self { ptr: ustring_ensure_entry(s) }
    }
    /// Literal form (`"..."_ustr`): interned once, then pointer-cheap.
    pub fn from_static(s: &'static str) -> Self {
        Self::new(s)
    }
    /// `UString::find`: no insertion.
    pub fn find(s: &str) -> Option<Self> {
        if s.is_empty() {
            return Some(Self::default());
        }
        table().read().unwrap().get(s).map(|ptr| Self { ptr })
    }
    /// `ref()` (`StringRefNull` upstream).
    pub fn ref_str(&self) -> &str {
        &self.ptr.str
    }
    /// `string()`.
    pub fn string(&self) -> &String {
        &self.ptr.str
    }
    /// `c_str()` equivalent: bytes plus terminator check via `ref_str`.
    pub fn as_bytes(&self) -> &[u8] {
        self.ptr.str.as_bytes()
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
    /// `operator[]`: byte at `i`; `i == size` yields the NUL.
    pub fn byte_at(&self, i: usize) -> u8 {
        assert!(i <= self.size());
        if i == self.size() {
            0
        } else {
            self.ptr.str.as_bytes()[i]
        }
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
    /// `DefaultHash<UString>`: the cached hash.
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u64(self.ptr.hash);
    }
}
impl std::fmt::Display for UString {
    /// `format_as` support.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.ref_str())
    }
}

/// `"..."_ustr` spelling.
macro_rules! ustr {
    ($lit:literal) => {
        UString::from_static($lit)
    };
}
pub(crate) use ustr;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ustring_basics() {
        let a = UString::new("blender-rust-ustring-hh");
        let b = ustr!("blender-rust-ustring-hh");
        assert_eq!(a, b);
        assert_eq!(a.size(), 23);
        assert_eq!(a.byte_at(a.size()), 0);
        assert_eq!(format!("{a}"), "blender-rust-ustring-hh");
        assert!(UString::default().is_empty());
    }
}
