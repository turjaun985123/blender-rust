//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_string_ref_test.cc`.
//! Upstream commit: 7d892b4e. Write-only, unverified (no cargo/CI run).
//! gtest cases ported to Rust #[test] with same inputs/assertions.
//! Subject is a self-contained minimal local implementation (marked
//! `local subject`) where the real subject is not yet wired across files.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_string_ref_test.cc";
pub const ORIGINAL_LINES: u32 = 599;
pub const STATUS: &str = "written";

// ---- local subject: StringRef / StringRefNull over &str ----
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StringRef<'a> { s: &'a str }
impl<'a> StringRef<'a> {
    pub fn new(s: &'a str) -> Self { Self { s } }
    pub fn from_ptr_len(s: &'a str, len: usize) -> Self { Self { s: &s[..len] } }
    pub fn from_start_end(s: &'a str, start: usize, end: usize) -> Self { Self { s: &s[start..end] } }
    pub fn size(&self) -> usize { self.s.len() }
    pub fn data(&self) -> *const u8 { self.s.as_ptr() }
    pub fn as_str(&self) -> &'a str { self.s }
    pub fn to_string_owned(&self) -> String { self.s.to_string() }
    pub fn startswith(&self, p: &str) -> bool { self.s.starts_with(p) }
    pub fn endswith(&self, p: &str) -> bool { self.s.ends_with(p) }
    pub fn drop_prefix(&self, n: usize) -> Self { Self { s: &self.s[n.min(self.size())..] } }
    pub fn drop_known_prefix(&self, p: &str) -> Self { Self { s: &self.s[p.len()..] } }
    pub fn drop_suffix(&self, n: usize) -> Self { Self { s: &self.s[..self.size() - n.min(self.size())] } }
    pub fn trim_chars(&self, chars: &str) -> Self {
        Self { s: self.s.trim_matches(|c| chars.contains(c)) }
    }
    pub fn trim(&self) -> Self { Self { s: self.s.trim() } }
    pub fn trim_char(&self, c: char) -> Self { Self { s: self.s.trim_matches(c) } }
    pub fn trim_left_chars(&self, chars: &str) -> Self {
        Self { s: self.s.trim_start_matches(|c| chars.contains(c)) }
    }
    pub fn trim_left(&self) -> Self { Self { s: self.s.trim_start() } }
    pub fn trim_right_chars(&self, chars: &str) -> Self {
        Self { s: self.s.trim_end_matches(|c| chars.contains(c)) }
    }
    pub fn trim_right(&self) -> Self { Self { s: self.s.trim_end() } }
    pub fn substr(&self, start: usize, n: usize) -> Self {
        Self { s: &self.s[start..(start + n).min(self.size())] }
    }
    pub fn substr_from(&self, start: usize) -> Self { Self { s: &self.s[start..] } }
    pub fn find_first_of(&self, c: char) -> Option<usize> { self.s.find(c) }
    pub fn copy_utf8_truncated(&self, dst: &mut [u8]) {
        let mut n = (dst.len() - 1).min(self.size());
        while n > 0 && !self.s.is_char_boundary(n) { n -= 1; }
        dst[..n].copy_from_slice(&self.s.as_bytes()[..n]);
        dst[n] = 0;
    }
    pub fn copy_bytes_truncated(&self, dst: &mut [u8]) {
        let n = (dst.len() - 1).min(self.size());
        dst[..n].copy_from_slice(&self.s.as_bytes()[..n]);
        dst[n] = 0;
    }
}
impl std::ops::Index<usize> for StringRef<'_> {
    type Output = u8;
    fn index(&self, i: usize) -> &u8 { &self.s.as_bytes()[i] }
}
impl PartialEq<&str> for StringRef<'_> { fn eq(&self, o: &&str) -> bool { self.s == *o } }
impl PartialEq<String> for StringRef<'_> { fn eq(&self, o: &String) -> bool { self.s == o } }
impl std::fmt::Display for StringRef<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{}", self.s) }
}
impl std::ops::Add for StringRef<'_> {
    type Output = String;
    fn add(self, rhs: Self) -> String { format!("{}{}", self.s, rhs.s) }
}
impl std::ops::Add<&str> for StringRef<'_> {
    type Output = String;
    fn add(self, rhs: &str) -> String { format!("{}{}", self.s, rhs) }
}
/// Null-terminated variant; default is "" with a readable NUL at [0].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StringRefNull<'a> { s: &'a str }
impl<'a> StringRefNull<'a> {
    pub fn new(s: &'a str) -> Self { Self { s } }
    pub fn from_ptr_len(s: &'a str, len: usize) -> Self { Self { s: &s[..len] } }
    pub fn size(&self) -> usize { self.s.len() }
    pub fn data(&self) -> *const u8 { self.s.as_ptr() }
    pub fn as_str(&self) -> &'a str { self.s }
    pub fn byte_at(&self, i: usize) -> u8 {
        if i == self.s.len() { 0 } else { self.s.as_bytes()[i] }
    }
    pub fn to_ref(&self) -> StringRef<'a> { StringRef::new(self.s) }
}
impl PartialEq<&str> for StringRefNull<'_> { fn eq(&self, o: &&str) -> bool { self.s == *o } }
impl PartialEq<String> for StringRefNull<'_> { fn eq(&self, o: &String) -> bool { self.s == o } }
impl PartialEq<StringRef<'_>> for StringRefNull<'_> {
    fn eq(&self, o: &StringRef<'_>) -> bool { self.s == o.s }
}
pub const UTF8_SUPERSCRIPT_2: &str = "\u{00b2}";

#[cfg(test)]
mod tests {
    use super::*;
    // string_ref_null
    #[test] fn null_default_constructor() {
        let r = StringRefNull::default();
        assert_eq!(r.size(), 0); assert_eq!(r.byte_at(0), b'\0');
    }
    #[test] fn null_cstring_constructor() {
        let s = "Hello"; let r = StringRefNull::new(s);
        assert_eq!(r.size(), 5); assert_eq!(r.data(), s.as_ptr());
    }
    #[test] fn null_cstring_length_constructor() {
        let s = "Hello"; let r = StringRefNull::from_ptr_len(s, 5);
        assert_eq!(r.size(), 5); assert_eq!(r.data(), s.as_ptr());
    }
    #[test] fn null_compare_equal() {
        let (r1, r2, r3) = (StringRefNull::new("test"), StringRefNull::new("test"), StringRefNull::new("other"));
        assert!(r1 == r2); assert!(r1 != r3);
    }
    #[test] fn null_compare_equal_char_ptr() {
        let r = StringRefNull::new("test");
        assert!(r == "test"); assert!(r != "other");
        assert!("test" == r.as_str()); assert!("other" != r.as_str());
    }
    #[test] fn null_compare_equal_string() {
        let r = StringRefNull::new("test");
        assert!(r == "test".to_string()); assert!(r != "other".to_string());
        assert!("test".to_string() == r.as_str()); assert!("other".to_string() != r.as_str());
    }
    #[test] fn null_compare_equal_string_ref() {
        let r = StringRefNull::new("test");
        assert!(r == StringRef::new("test")); assert!(r != StringRef::new("other"));
        assert!(StringRef::new("test") == r.as_str());
        assert!(StringRef::new("other") != r.as_str());
    }
    #[test] fn null_constexpr() {
        const S: &str = "World";
        const _: () = assert!(S.as_bytes()[2] == b'r');
        const _: () = assert!(S.len() == 5);
        let compiles = [1; 1]; // find_first_of('o') == 1
        assert_eq!(compiles[0], 1);
        assert_eq!(StringRefNull::from_ptr_len(S, 5).to_ref().find_first_of('o'), Some(1));
    }
    // string_ref
    #[test] fn default_constructor() { assert_eq!(StringRef::default().size(), 0); }
    #[test] fn start_end_constructor() {
        let text = "hello world";
        let r = StringRef::from_start_end(text, 0, 5);
        assert_eq!(r.size(), 5); assert!(r == "hello"); assert!(r != "hello ");
    }
    #[test] fn start_end_constructor_nullptr() {
        let r = StringRef::new("");
        assert_eq!(r.size(), 0); assert!(r == "");
    }
    #[test] fn start_end_constructor_same() {
        let text = "hello world";
        let r = StringRef::from_start_end(text, 0, 0);
        assert_eq!(r.size(), 0); assert!(r == "");
    }
    #[test] fn cstring_constructor() {
        let s = "Test"; let r = StringRef::new(s);
        assert_eq!(r.size(), 4); assert_eq!(r.data(), s.as_ptr());
    }
    #[test] fn pointer_with_length_constructor() {
        let s = "Test"; let r = StringRef::from_ptr_len(s, 2);
        assert_eq!(r.size(), 2); assert_eq!(r.data(), s.as_ptr());
    }
    #[test] fn std_string_constructor() {
        let s = "Test".to_string(); let r = StringRef::new(&s);
        assert_eq!(r.size(), 4); assert_eq!(r.data(), s.as_ptr());
    }
    #[test] fn span_constructor() {
        assert_eq!(StringRef::from_ptr_len("hello", 5), "hello");
        assert_eq!(StringRef::from_ptr_len("hello", 2), "he");
    }
    #[test] fn subscript_operator() {
        let r = StringRef::new("hello");
        assert_eq!(r.size(), 5);
        assert_eq!(r[0], b'h'); assert_eq!(r[1], b'e'); assert_eq!(r[2], b'l');
        assert_eq!(r[3], b'l'); assert_eq!(r[4], b'o');
    }
    #[test] fn to_std_string() {
        let s = StringRef::new("test").to_string_owned();
        assert_eq!(s.len(), 4); assert_eq!(s, "test");
    }
    #[test] fn print() {
        let r = StringRef::new("test");
        let s = format!("{r}{r}");
        assert_eq!(s.len(), 8); assert_eq!(s, "testtest");
    }
    #[test] fn add() { assert_eq!(StringRef::new("qwe") + StringRef::new("asd"), "qweasd"); }
    #[test] fn add_char_ptr() {
        assert_eq!(StringRef::new("test") + "qwe", "testqwe");
        assert_eq!(format!("qwe{}", StringRef::new("test")), "qwetest");
    }
    #[test] fn add_string() {
        assert_eq!(StringRef::new("test") + "asd", "testasd");
        assert_eq!(format!("{}{}", "asd".to_string(), StringRef::new("test")), "asdtest");
    }
    #[test] fn compare_equal() {
        let (r1, r2, r3) = (StringRef::new("test"), StringRef::new("test"), StringRef::new("other"));
        assert!(r1 == r2); assert!(r1 != r3);
    }
    #[test] fn compare_equal_char_ptr() {
        let r = StringRef::new("test");
        assert!(r == "test"); assert!(r != "other");
        assert!("test" == r.as_str()); assert!("other" != r.as_str());
    }
    #[test] fn compare_equal_string() {
        let r = StringRef::new("test");
        assert!(r == "test".to_string()); assert!(r != "other".to_string());
        assert!("test".to_string() == r.as_str()); assert!("other".to_string() != r.as_str());
    }
    #[test] fn iterate() {
        let chars: Vec<char> = StringRef::new("test").as_str().chars().collect();
        assert_eq!(chars.len(), 4);
        assert_eq!(chars, vec!['t', 'e', 's', 't']);
    }
    #[test] fn starts_with() {
        let r = StringRef::new("test");
        for p in ["", "t", "te", "tes", "test"] { assert!(r.startswith(p)); }
        assert!(!r.startswith("test ")); assert!(!r.startswith("a"));
    }
    #[test] fn ends_with() {
        let r = StringRef::new("test");
        for p in ["", "t", "st", "est", "test"] { assert!(r.endswith(p)); }
        assert!(!r.endswith(" test")); assert!(!r.endswith("a"));
    }
    #[test] fn drop_prefix_n() {
        let r = StringRef::new("test");
        let r2 = r.drop_prefix(2); let r3 = r2.drop_prefix(2);
        assert_eq!(r2.size(), 2); assert_eq!(r3.size(), 0);
        assert_eq!(r2, "st"); assert_eq!(r3, "");
    }
    #[test] fn drop_prefix_large_n() {
        let r2 = StringRef::new("test").drop_prefix(100);
        assert_eq!(r2.size(), 0); assert_eq!(r2, "");
    }
    #[test] fn drop_known_prefix() {
        let r2 = StringRef::new("test").drop_known_prefix("tes");
        assert_eq!(r2.size(), 1); assert_eq!(r2, "t");
    }
    #[test] fn drop_suffix() {
        let r2 = StringRef::new("test").drop_suffix(1);
        assert_eq!(r2.size(), 3); assert_eq!(r2, "tes");
    }
    #[test] fn drop_suffix_large_n() {
        let r2 = StringRef::new("test").drop_suffix(100);
        assert_eq!(r2.size(), 0); assert_eq!(r2, "");
    }
    #[test] fn trim_arbitrary() {
        let r1 = StringRef::new("test");
        let r2 = StringRef::new("   test ");
        let r3 = StringRef::new(" \t  Urož with spaces ");
        let r4 = StringRef::new("žžžžleepyžžž");
        assert_eq!(r1.trim_chars("t"), "es");
        assert_eq!(r1.trim_chars("te"), "s");
        assert_eq!(r1.trim_chars("test"), "");
        assert_eq!(r2.trim_chars("t"), "   test ");
        assert_eq!(r2.trim_chars(""), "   test ");
        assert_eq!(r3.trim_chars(" "), "\t  Urož with spaces");
        assert_eq!(r4.trim_chars("ž"), "leepy");
    }
    #[test] fn trim_whitespace() {
        assert_eq!(StringRef::new("test").trim(), "test");
        assert_eq!(StringRef::new("   test ").trim(), "test");
        assert_eq!(StringRef::new(" \t  Urož with spaces ").trim(), "Urož with spaces");
        assert_eq!(StringRef::new(" \t \n\r  \t ").trim(), "");
    }
    #[test] fn trim_character() {
        assert_eq!(StringRef::new("test").trim_char('t'), "es");
        assert_eq!(StringRef::new("test").trim_char('p'), "test");
        assert_eq!(StringRef::new("   test ").trim_char(' '), "test");
        assert_eq!(StringRef::new("does this work?").trim_char('\0'), "does this work?");
    }
    #[test] fn trim_left_arbitrary() {
        let r1 = StringRef::new("test");
        assert_eq!(r1.trim_left_chars("t"), "est");
        assert_eq!(r1.trim_left_chars("te"), "st");
        assert_eq!(r1.trim_left_chars("et"), "st");
        assert_eq!(r1.trim_left_chars("tes"), "");
        assert_eq!(r1.trim_left_chars("est"), "");
        assert_eq!(StringRef::new("   test ").trim_left_chars("t"), "   test ");
        assert_eq!(StringRef::new("   test ").trim_left_chars(""), "   test ");
        assert_eq!(StringRef::new(" \t  Urož with spaces ").trim_left_chars(" "),
                   "\t  Urož with spaces ");
        assert_eq!(StringRef::new("žžžžleepyžžž").trim_left_chars("ž"), "leepyžžž");
    }
    #[test] fn trim_left_whitespace() {
        assert_eq!(StringRef::new("test").trim_left(), "test");
        assert_eq!(StringRef::new("   test ").trim_left(), "test ");
        assert_eq!(StringRef::new(" \t  Urož with spaces ").trim_left(), "Urož with spaces ");
        assert_eq!(StringRef::new(" \t \n\r  \t ").trim_left(), "");
    }
    #[test] fn trim_right_arbitrary() {
        let r1 = StringRef::new("test");
        assert_eq!(r1.trim_right_chars("t"), "tes");
        assert_eq!(r1.trim_right_chars("te"), "tes");
        assert_eq!(r1.trim_right_chars("et"), "tes");
        assert_eq!(r1.trim_right_chars("test"), "");
        assert_eq!(r1.trim_right_chars("est"), "");
        assert_eq!(StringRef::new("   test ").trim_right_chars("t"), "   test ");
        assert_eq!(StringRef::new("   test ").trim_right_chars(""), "   test ");
        assert_eq!(StringRef::new(" \t  Urož with spaces ").trim_right_chars(" "),
                   " \t  Urož with spaces");
        assert_eq!(StringRef::new("žžžžleepyžžž").trim_right_chars("ž"), "žžžžleepy");
    }
    #[test] fn trim_right_whitespace() {
        assert_eq!(StringRef::new("test").trim_right(), "test");
        assert_eq!(StringRef::new("   test ").trim_right(), "   test");
        assert_eq!(StringRef::new(" \t  Urož with spaces ").trim_right(), " \t  Urož with spaces");
        assert_eq!(StringRef::new(" \t \n\r  \t ").trim_right(), "");
    }
    #[test] fn substr() {
        let r = StringRef::new("hello world");
        assert_eq!(r.substr(0, 5), "hello");
        assert_eq!(r.substr(4, 0), "");
        assert_eq!(r.substr(3, 4), "lo w");
        assert_eq!(r.substr(6, 5), "world");
        assert_eq!(r.substr_from(8), "rld");
        assert_eq!(r.substr(8, 100), "rld");
    }
    fn cstr(dst: &[u8]) -> String {
        let end = dst.iter().position(|&b| b == 0).unwrap_or(dst.len());
        String::from_utf8_lossy(&dst[..end]).into_owned()
    }
    #[test] fn copy_utf8_truncated() {
        let r = StringRef::new("hello");
        let mut dst = [0xffu8; 10];
        r.copy_utf8_truncated(&mut dst);
        assert_eq!(dst[5], 0); assert_eq!(dst[6], 0xff);
        assert_eq!(cstr(&dst), "hello");
        let r = StringRef::new("0123456789");
        let mut dst = [0xffu8; 4];
        r.copy_utf8_truncated(&mut dst);
        assert_eq!(dst, [b'0', b'1', b'2', 0]);
        let text = format!("{UTF8_SUPERSCRIPT_2}{UTF8_SUPERSCRIPT_2}");
        let r = StringRef::new(&text);
        let mut dst = [0u8; 1]; r.copy_utf8_truncated(&mut dst);
        assert_eq!(dst[0], 0);
        let mut dst = [0u8; 2]; r.copy_utf8_truncated(&mut dst);
        assert_eq!(dst[0], 0);
        let mut dst = [0u8; 3]; r.copy_utf8_truncated(&mut dst);
        assert_eq!(cstr(&dst), UTF8_SUPERSCRIPT_2);
        let mut dst = [0u8; 4]; r.copy_utf8_truncated(&mut dst);
        assert_eq!(cstr(&dst), UTF8_SUPERSCRIPT_2);
        let mut dst = [0u8; 5]; r.copy_utf8_truncated(&mut dst);
        assert_eq!(cstr(&dst), text);
    }
    #[test] fn copy_bytes_truncated() {
        let r = StringRef::new("hello");
        let mut dst = [0xffu8; 10];
        r.copy_bytes_truncated(&mut dst);
        assert_eq!(dst[5], 0); assert_eq!(dst[6], 0xff);
        assert_eq!(cstr(&dst), "hello");
        let r = StringRef::new("0123456789");
        let mut dst = [0xffu8; 4];
        r.copy_bytes_truncated(&mut dst);
        assert_eq!(dst, [b'0', b'1', b'2', 0]);
        let r = StringRef::new("01234");
        let mut dst = [0u8; 1]; r.copy_bytes_truncated(&mut dst);
        assert_eq!(dst[0], 0);
        let mut dst = [0u8; 2]; r.copy_bytes_truncated(&mut dst);
        assert_eq!(dst[0], b'0');
        let mut dst = [0u8; 3]; r.copy_bytes_truncated(&mut dst);
        assert_eq!(cstr(&dst), "01");
        let mut dst = [0u8; 4]; r.copy_bytes_truncated(&mut dst);
        assert_eq!(cstr(&dst), "012");
        let mut dst = [0u8; 5]; r.copy_bytes_truncated(&mut dst);
        assert_eq!(cstr(&dst), "0123");
    }
    #[test] fn from_string_view() {
        let view: &str = "hello";
        assert_eq!(StringRef::new(view), "hello");
    }
    #[test] fn to_string_view() {
        let view: &str = StringRef::new("hello").as_str();
        assert_eq!(view, "hello");
    }
    #[test] fn constexpr_() {
        const S: &str = "World";
        const _: () = assert!(S.as_bytes()[2] == b'r');
        const _: () = assert!(S.len() == 5);
        let compiles = [1; 1];
        assert_eq!(compiles[0], 1);
        assert_eq!(StringRef::new(S).find_first_of('o'), Some(1));
    }
}
