//! Rust port of `extern/gtest/include/gtest/internal/gtest-string.h`.
//! Third-party: GoogleTest, Copyright Google Inc., BSD-3-Clause.
//! The original `internal::String` is a minimal heap string; here it wraps
//! `String` with the same API surface.
pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/internal/gtest-string.h";
pub const ORIGINAL_LINES: u32 = 178;
pub const STATUS: &str = "written";

use std::cmp::Ordering;
use std::fmt;

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct GTestString { data: String }

impl GTestString {
    pub fn new() -> Self { Self::default() }
    /// C++ `String(const char*)`; `None` models a null pointer -> empty.
    pub fn from_c_str(s: Option<&str>) -> Self {
        Self { data: s.unwrap_or("").to_owned() }
    }
    pub fn from_char(c: char) -> Self { Self { data: c.to_string() } }
    pub fn len(&self) -> usize { self.data.len() }
    pub fn is_empty(&self) -> bool { self.data.is_empty() }
    pub fn as_str(&self) -> &str { &self.data }
    pub fn c_str(&self) -> &str { &self.data }
    pub fn clear(&mut self) { self.data.clear(); }
    pub fn append(&mut self, other: &str) { self.data.push_str(other); }
    pub fn push(&mut self, c: char) { self.data.push(c); }
    pub fn case_insensitive_equals(&self, other: &str) -> bool {
        self.data.eq_ignore_ascii_case(other)
    }
    pub fn ends_with_case_insensitive(&self, suffix: &str) -> bool {
        let (a, b) = (self.data.as_bytes(), suffix.as_bytes());
        a.len() >= b.len() && a[a.len() - b.len()..].eq_ignore_ascii_case(b)
    }
    pub fn starts_with(&self, prefix: &str) -> bool { self.data.starts_with(prefix) }
    pub fn ends_with(&self, suffix: &str) -> bool { self.data.ends_with(suffix) }
    pub fn into_string(self) -> String { self.data }
}

impl From<&str> for GTestString {
    fn from(s: &str) -> Self { Self { data: s.to_owned() } }
}
impl From<String> for GTestString {
    fn from(s: String) -> Self { Self { data: s } }
}
impl From<i64> for GTestString {
    fn from(v: i64) -> Self { Self { data: v.to_string() } }
}
impl From<u64> for GTestString {
    fn from(v: u64) -> Self { Self { data: v.to_string() } }
}
impl From<bool> for GTestString {
    fn from(v: bool) -> Self { Self { data: if v { "true" } else { "false" }.into() } }
}
impl PartialEq<str> for GTestString {
    fn eq(&self, other: &str) -> bool { self.data == other }
}
impl PartialEq<&str> for GTestString {
    fn eq(&self, other: &&str) -> bool { self.data == *other }
}
impl PartialOrd for GTestString {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}
impl Ord for GTestString {
    fn cmp(&self, other: &Self) -> Ordering { self.data.cmp(&other.data) }
}
impl fmt::Display for GTestString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.data) }
}
impl std::ops::Add<&str> for GTestString {
    type Output = Self;
    fn add(mut self, rhs: &str) -> Self { self.append(rhs); self }
}
impl std::ops::AddAssign<&str> for GTestString {
    fn add_assign(&mut self, rhs: &str) { self.append(rhs); }
}
impl std::borrow::Borrow<str> for GTestString {
    fn borrow(&self) -> &str { &self.data }
}
impl std::ops::Deref for GTestString {
    type Target = str;
    fn deref(&self) -> &str { &self.data }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn string_ops() {
        let mut s = GTestString::from_c_str(None);
        assert!(s.is_empty());
        s += "Hello";
        assert!(s.case_insensitive_equals("hello"));
        assert!(s.ends_with_case_insensitive("LLO"));
        assert_eq!(GTestString::from(42i64).as_str(), "42");
        assert_eq!(s + "!", GTestString::from("Hello!"));
    }
}
