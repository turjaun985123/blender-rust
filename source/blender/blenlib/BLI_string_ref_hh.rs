//! Rust conversion of upstream Blender file `source/blender/blenlib/BLI_string_ref.hh`.
//!
//! Upstream commit: 7d892b4e. Original names are kept in doc comments.
//! `StringRef`/`StringRefNull`/`StringRefBase` become borrowed byte-slice
//! wrappers; lifetimes replace the C++ "do not outlive the owner" contract.
//! Byte semantics are preserved (paths may be non-UTF8); `as_str` is the
//! checked UTF-8 view. Sizes are `i64` as upstream, `not_found == -1`.

use std::cmp::Ordering;
use std::ffi::CStr;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::{Index, Range};

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_string_ref.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 715;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Shared behaviour of `StringRef` and `StringRefNull` (upstream
/// `StringRefBase`, which exists only to avoid duplication).
pub trait StringRefBase<'a>: Copy {
    /// Upstream `StringRefBase::not_found`.
    const NOT_FOUND: i64 = -1;
    fn as_bytes(self) -> &'a [u8];

    /// Upstream `size()` — byte length without terminator.
    fn size(self) -> i64 {
        self.as_bytes().len() as i64
    }
    /// Upstream `is_empty()`.
    fn is_empty(self) -> bool {
        self.as_bytes().is_empty()
    }
    /// Upstream `data()` as a slice (also `operator Span<char>`/`begin`/`end`).
    fn data(self) -> &'a [u8] {
        self.as_bytes()
    }
    /// Upstream `operator std::string()`.
    fn to_string_lossy(self) -> String {
        String::from_utf8_lossy(self.as_bytes()).into_owned()
    }
    /// Upstream `operator std::string_view()`, checked for UTF-8.
    fn as_str(self) -> Option<&'a str> {
        std::str::from_utf8(self.as_bytes()).ok()
    }
    /// Upstream `index_range()`.
    fn index_range(self) -> Range<i64> {
        0..self.size()
    }
    /// Upstream `copy_utf8_truncated(MutableCStr)`: NUL-terminated copy into
    /// `dst`, truncating on a UTF-8 boundary. Returns bytes written excl. NUL.
    fn copy_utf8_truncated(self, dst: &mut [u8]) -> usize {
        if dst.is_empty() {
            return 0;
        }
        let cap = dst.len() - 1;
        let mut n = self.as_bytes().len().min(cap);
        // Back off over continuation bytes so a split sequence is dropped.
        while n > 0 && n < self.as_bytes().len() && (self.as_bytes()[n] & 0xC0) == 0x80 {
            n -= 1;
        }
        dst[..n].copy_from_slice(&self.as_bytes()[..n]);
        dst[n] = 0;
        n
    }
    /// Upstream `copy_bytes_truncated(MutableCStr)`: byte-exact truncation.
    fn copy_bytes_truncated(self, dst: &mut [u8]) -> usize {
        if dst.is_empty() {
            return 0;
        }
        let n = self.as_bytes().len().min(dst.len() - 1);
        dst[..n].copy_from_slice(&self.as_bytes()[..n]);
        dst[n] = 0;
        n
    }
    /// Upstream `copy_unsafe(char*)`; here the buffer size is checked by
    /// slice length (panics if `dst.len() <= size`, as upstream required
    /// `size + 1` bytes).
    fn copy_unsafe(self, dst: &mut [u8]) {
        let b = self.as_bytes();
        dst[..b.len()].copy_from_slice(b);
        dst[b.len()] = 0;
    }
    /// Upstream `startswith(StringRef)`.
    fn startswith(self, prefix: StringRef<'_>) -> bool {
        self.as_bytes().starts_with(prefix.as_bytes())
    }
    /// Upstream `endswith(StringRef)`.
    fn endswith(self, suffix: StringRef<'_>) -> bool {
        self.as_bytes().ends_with(suffix.as_bytes())
    }
    /// Upstream `substr(start, max_size)`: clamped to the available length.
    fn substr(self, start: i64, max_size: i64) -> StringRef<'a> {
        assert!(start >= 0 && max_size >= 0);
        let b = self.as_bytes();
        let start = (start as usize).min(b.len());
        let n = (max_size as usize).min(b.len() - start);
        StringRef(&b[start..start + n])
    }
    /// Upstream `front()` (panics when empty, as upstream asserted).
    fn front(self) -> u8 {
        self.as_bytes()[0]
    }
    /// Upstream `back()` (panics when empty).
    fn back(self) -> u8 {
        *self.as_bytes().last().expect("back() on empty StringRef")
    }
    /// Upstream `find(char/StringRef, pos)`.
    fn find(self, needle: &[u8], pos: i64) -> i64 {
        assert!(pos >= 0);
        let b = self.as_bytes();
        let pos = pos as usize;
        if pos > b.len() {
            return Self::NOT_FOUND;
        }
        if needle.is_empty() {
            return pos as i64;
        }
        b[pos..]
            .windows(needle.len())
            .position(|w| w == needle)
            .map_or(Self::NOT_FOUND, |i| (pos + i) as i64)
    }
    /// Upstream `rfind(char/StringRef, pos)`: last match starting at `<= pos`.
    fn rfind(self, needle: &[u8], pos: i64) -> i64 {
        assert!(pos >= 0);
        let b = self.as_bytes();
        if needle.is_empty() {
            return (pos as usize).min(b.len()) as i64;
        }
        if needle.len() > b.len() {
            return Self::NOT_FOUND;
        }
        let last_start = (pos as usize).min(b.len() - needle.len());
        (0..=last_start)
            .rev()
            .find(|&i| &b[i..i + needle.len()] == needle)
            .map_or(Self::NOT_FOUND, |i| i as i64)
    }
    /// Upstream `find_first_of(chars, pos)`.
    fn find_first_of(self, chars: &[u8], pos: i64) -> i64 {
        assert!(pos >= 0);
        let b = self.as_bytes();
        let pos = pos as usize;
        if pos >= b.len() {
            return Self::NOT_FOUND;
        }
        b[pos..]
            .iter()
            .position(|c| chars.contains(c))
            .map_or(Self::NOT_FOUND, |i| (pos + i) as i64)
    }
    /// Upstream `find_last_of(chars, pos)`.
    fn find_last_of(self, chars: &[u8], pos: i64) -> i64 {
        assert!(pos >= 0);
        let b = self.as_bytes();
        if b.is_empty() {
            return Self::NOT_FOUND;
        }
        let end = ((pos as usize).min(b.len() - 1)) + 1;
        b[..end]
            .iter()
            .rposition(|c| chars.contains(c))
            .map_or(Self::NOT_FOUND, |i| i as i64)
    }
    /// Upstream `find_first_not_of(chars, pos)`.
    fn find_first_not_of(self, chars: &[u8], pos: i64) -> i64 {
        assert!(pos >= 0);
        let b = self.as_bytes();
        let pos = pos as usize;
        if pos >= b.len() {
            return Self::NOT_FOUND;
        }
        b[pos..]
            .iter()
            .position(|c| !chars.contains(c))
            .map_or(Self::NOT_FOUND, |i| (pos + i) as i64)
    }
    /// Upstream `find_last_not_of(chars, pos)`.
    fn find_last_not_of(self, chars: &[u8], pos: i64) -> i64 {
        assert!(pos >= 0);
        let b = self.as_bytes();
        if b.is_empty() {
            return Self::NOT_FOUND;
        }
        let end = ((pos as usize).min(b.len() - 1)) + 1;
        b[..end]
            .iter()
            .rposition(|c| !chars.contains(c))
            .map_or(Self::NOT_FOUND, |i| i as i64)
    }
    /// Upstream `trim()` — strips `" \t\r\n"`.
    fn trim(self) -> StringRef<'a> {
        self.trim_chars(b" \t\r\n")
    }
    /// Upstream `trim(characters_to_remove)` / `trim(char)`.
    fn trim_chars(self, chars: &[u8]) -> StringRef<'a> {
        let front = self.find_first_not_of(chars, 0);
        if front == Self::NOT_FOUND {
            return StringRef::default();
        }
        let end = self.find_last_not_of(chars, i64::MAX);
        self.substr(front, end - front + 1)
    }
    /// Upstream `trim_left()` / `trim_left(characters_to_remove)`.
    fn trim_left(self) -> StringRef<'a> {
        self.trim_left_chars(b" \t\r\n")
    }
    fn trim_left_chars(self, chars: &[u8]) -> StringRef<'a> {
        let front = self.find_first_not_of(chars, 0);
        if front == Self::NOT_FOUND {
            StringRef::default()
        } else {
            self.substr(front, i64::MAX)
        }
    }
    /// Upstream `trim_right()` / `trim_right(characters_to_remove)`.
    fn trim_right(self) -> StringRef<'a> {
        self.trim_right_chars(b" \t\r\n")
    }
    fn trim_right_chars(self, chars: &[u8]) -> StringRef<'a> {
        let end = self.find_last_not_of(chars, i64::MAX);
        if end == Self::NOT_FOUND {
            StringRef::default()
        } else {
            self.substr(0, end + 1)
        }
    }
}

/// Upstream `index_or_npos_to_int64(size_t)`.
pub fn index_or_npos_to_int64(index: Option<usize>) -> i64 {
    index.map_or(StringRef::NOT_FOUND, |i| i as i64)
}

/// Upstream `blender::StringRef`: borrowed, not necessarily NUL-terminated.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StringRef<'a>(pub &'a [u8]);

impl<'a> StringRef<'a> {
    pub const NOT_FOUND: i64 = -1;
    /// Upstream `StringRef()` / `StringRef(nullptr)` — empty.
    pub const fn new() -> Self {
        Self(&[])
    }
    /// Upstream `StringRef(const char*, int64_t)` / `StringRef(Span<char>)` /
    /// `StringRef(begin, one_after_end)` / `StringRef(std::string_view)`.
    pub const fn from_bytes(bytes: &'a [u8]) -> Self {
        Self(bytes)
    }
    /// Upstream `StringRef(const std::string&)` / from `&str`.
    pub const fn from_str(s: &'a str) -> Self {
        Self(s.as_bytes())
    }
    /// Upstream `StringRef(const char*)`: up to (excluding) the NUL.
    pub fn from_c_str(s: &'a CStr) -> Self {
        Self(s.to_bytes())
    }
    /// Upstream `drop_prefix(n)` (clamped).
    pub fn drop_prefix(self, n: i64) -> Self {
        assert!(n >= 0);
        let n = (n as usize).min(self.0.len());
        Self(&self.0[n..])
    }
    /// Upstream `drop_known_prefix(prefix)` (asserts the prefix is present).
    pub fn drop_known_prefix(self, prefix: StringRef<'_>) -> Self {
        assert!(self.startswith(prefix));
        self.drop_prefix(prefix.size())
    }
    /// Upstream `drop_suffix(n)` (clamped).
    pub fn drop_suffix(self, n: i64) -> Self {
        assert!(n >= 0);
        let n = (n as usize).min(self.0.len());
        Self(&self.0[..self.0.len() - n])
    }
    /// Upstream `drop_known_suffix(suffix)` (asserts the suffix is present).
    pub fn drop_known_suffix(self, suffix: StringRef<'_>) -> Self {
        assert!(self.endswith(suffix));
        self.drop_suffix(suffix.size())
    }
}

impl<'a> StringRefBase<'a> for StringRef<'a> {
    fn as_bytes(self) -> &'a [u8] {
        self.0
    }
}
impl<'a> From<&'a str> for StringRef<'a> {
    fn from(s: &'a str) -> Self {
        Self::from_str(s)
    }
}
impl<'a> From<&'a [u8]> for StringRef<'a> {
    fn from(b: &'a [u8]) -> Self {
        Self(b)
    }
}
impl<'a> From<&'a String> for StringRef<'a> {
    fn from(s: &'a String) -> Self {
        Self(s.as_bytes())
    }
}
impl Index<i64> for StringRef<'_> {
    type Output = u8;
    /// Upstream `operator[](int64_t)` (bounds-checked).
    fn index(&self, index: i64) -> &u8 {
        &self.0[index as usize]
    }
}
impl fmt::Display for StringRef<'_> {
    /// Upstream `operator<<(ostream, StringRef)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&String::from_utf8_lossy(self.0))
    }
}
impl fmt::Debug for StringRef<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", String::from_utf8_lossy(self.0))
    }
}
impl std::ops::Add for StringRef<'_> {
    type Output = String;
    /// Upstream `operator+(StringRef, StringRef)` — allocates.
    fn add(self, rhs: Self) -> String {
        let mut s = self.to_string_lossy();
        s.push_str(&rhs.to_string_lossy());
        s
    }
}

/// Upstream `blender::StringRefNull`: borrowed and guaranteed NUL-terminated
/// (the terminator is not part of the referenced bytes). Constructed from a
/// `&CStr`, so the guarantee is carried by the type.
#[derive(Clone, Copy)]
pub struct StringRefNull<'a>(&'a CStr);

impl<'a> StringRefNull<'a> {
    pub const NOT_FOUND: i64 = -1;
    /// Upstream `StringRefNull(const char*)` / `StringRefNull(std::string&)`.
    pub fn from_c_str(s: &'a CStr) -> Self {
        Self(s)
    }
    /// Upstream `c_str()`.
    pub fn c_str(self) -> &'a CStr {
        self.0
    }
    /// Upstream `operator[](int64_t)`; index `size` yields the NUL byte.
    pub fn byte_at(self, index: i64) -> u8 {
        assert!(index >= 0 && index <= self.size());
        if index == self.size() {
            0
        } else {
            self.0.to_bytes()[index as usize]
        }
    }
}
impl Default for StringRefNull<'_> {
    /// Upstream `StringRefNull()` — references `""`.
    fn default() -> Self {
        Self(c"")
    }
}
impl<'a> StringRefBase<'a> for StringRefNull<'a> {
    fn as_bytes(self) -> &'a [u8] {
        self.0.to_bytes()
    }
}
impl<'a> From<StringRefNull<'a>> for StringRef<'a> {
    /// Upstream `StringRef(StringRefNull)` (one-way conversion).
    fn from(s: StringRefNull<'a>) -> Self {
        StringRef(s.as_bytes())
    }
}
impl PartialEq for StringRefNull<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}
impl Eq for StringRefNull<'_> {}
impl PartialOrd for StringRefNull<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for StringRefNull<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_bytes().cmp(other.as_bytes())
    }
}
impl Hash for StringRefNull<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_bytes().hash(state);
    }
}
impl PartialEq<StringRef<'_>> for StringRefNull<'_> {
    fn eq(&self, other: &StringRef<'_>) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}
impl PartialEq<StringRefNull<'_>> for StringRef<'_> {
    fn eq(&self, other: &StringRefNull<'_>) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}
impl fmt::Display for StringRefNull<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_string_lossy())
    }
}
impl fmt::Debug for StringRefNull<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.to_string_lossy())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn basics() {
        let s = StringRef::from_str("hello world");
        assert_eq!(s.size(), 11);
        assert!(!s.is_empty());
        assert!(s.startswith("hello".into()));
        assert!(s.endswith("world".into()));
        assert_eq!(s.substr(6, i64::MAX), StringRef::from_str("world"));
        assert_eq!(s.front(), b'h');
        assert_eq!(s.back(), b'd');
        assert_eq!(s[1], b'e');
    }
    #[test]
    fn search_and_trim() {
        let s = StringRef::from_str("  abca  ");
        assert_eq!(s.trim(), StringRef::from_str("abca"));
        assert_eq!(s.trim_left(), StringRef::from_str("abca  "));
        assert_eq!(s.trim_right(), StringRef::from_str("  abca"));
        assert_eq!(s.find(b"bc", 0), 3);
        assert_eq!(s.rfind(b"a", i64::MAX), 5);
        assert_eq!(s.find(b"z", 0), StringRef::NOT_FOUND);
        assert_eq!(s.find_first_of(b"cb", 0), 3);
        assert_eq!(s.find_last_not_of(b" ", i64::MAX), 5);
        assert_eq!(StringRef::from_str("   ").trim(), StringRef::default());
    }
    #[test]
    fn drop_and_copy() {
        let s = StringRef::from_str("prefix-name.txt");
        assert_eq!(s.drop_known_prefix("prefix-".into()), StringRef::from_str("name.txt"));
        assert_eq!(s.drop_known_suffix(".txt".into()), StringRef::from_str("prefix-name"));
        assert_eq!(s.drop_prefix(999), StringRef::default());
        let mut buf = [0u8; 6];
        assert_eq!(StringRef::from_str("héllo").copy_utf8_truncated(&mut buf), 5);
        assert_eq!(&buf, b"h\xc3\xa9ll\0");
        let n = StringRefNull::from_c_str(c"abc");
        assert_eq!(n.size(), 3);
        assert_eq!(n.byte_at(3), 0);
        assert_eq!(StringRef::from(n), StringRef::from_str("abc"));
        assert!(n == StringRef::from_str("abc"));
    }
}
