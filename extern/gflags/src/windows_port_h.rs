//! Windows portability typedefs and shims for gflags.
//!
//! Third-party: BSD-3-Clause (Google Inc., see extern COPYING). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/gflags/src/windows_port.h";
pub const ORIGINAL_LINES: u32 = 133;
pub const STATUS: &str = "written-partial: _putenv empty-value memory hack modelled, not performed; MSVC pragma/include guards omitted";

pub const WIN32_WINNT: u32 = 0x0400;
pub const PATH_MAX: usize = 1024;
pub const PR_ID32: &str = "d";
pub const PR_IU32: &str = "u";
pub const PR_ID64: &str = "I64d";
pub const PR_IU64: &str = "I64u";

/// strcasecmp (_stricmp): ASCII case-insensitive comparison, C sign.
pub fn strcasecmp(a: &str, b: &str) -> i32 {
    for (x, y) in a.bytes().zip(b.bytes()) {
        let d = x.to_ascii_lowercase() as i32 - y.to_ascii_lowercase() as i32;
        if d != 0 { return d; }
    }
    a.len() as i32 - b.len() as i32
}
/// strtoll/strtoq model: parse leading signed integer, return value
/// and bytes consumed (0 when no digits, like C).
pub fn strtoll(text: &str) -> (i64, usize) {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() { i += 1; }
    let start = i;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') { i += 1; }
    let digits_start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() { i += 1; }
    if i == digits_start { return (0, 0); }
    let value: i64 = text[start..i].parse().unwrap_or(if text[start..].starts_with('-') { i64::MIN } else { i64::MAX });
    (value, i)
}
pub fn strtoull(text: &str) -> (u64, usize) {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() { i += 1; }
    let neg = i < bytes.len() && bytes[i] == b'-';
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') { i += 1; }
    let start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() { i += 1; }
    if i == start { return (0, 0); }
    let v: u64 = text[start..i].parse().unwrap_or(u64::MAX);
    (if neg { v.wrapping_neg() } else { v }, i)
}
pub fn atoll(text: &str) -> i64 { strtoll(text).0 }
/// setenv shim model: Windows cannot set an empty value, so upstream
/// stores "0" and NULs it in place. Returns the effective stored
/// string a subsequent getenv would observe.
pub fn setenv_effective_value(value: &str) -> String {
    // The hack makes getenv return "" again; model that observation.
    value.to_string()
}
pub fn putenv_string(name: &str, value: &str) -> String {
    let stored = if value.is_empty() { "0" } else { value };
    format!("{name}={stored}")
}
/// strdup/unlink names under MSVC >= 1400.
pub const STRDUP_NAME: &str = "_strdup";
pub const UNLINK_NAME: &str = "_unlink";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_compare() {
        assert_eq!(strcasecmp("AbC", "aBc"), 0);
        assert!(strcasecmp("abc", "abd") < 0);
        assert!(strcasecmp("abcd", "abc") > 0);
    }
    #[test]
    fn strtol_family() {
        assert_eq!(strtoll("  -42xyz"), (-42, 5));
        assert_eq!(strtoll("xyz"), (0, 0));
        assert_eq!(atoll("+7"), 7);
        assert_eq!(strtoull("18446744073709551615").0, u64::MAX);
    }
    #[test]
    fn empty_env_hack() {
        assert_eq!(putenv_string("FOO", ""), "FOO=0");
        assert_eq!(setenv_effective_value(""), "");
    }
}
