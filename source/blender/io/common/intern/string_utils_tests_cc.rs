//! Rust equivalent of upstream Blender file `source/blender/io/common/intern/string_utils_tests.cc`.
//! Test cases preserved; the parsing helpers under test are included
//! as a stand-in copy of string_utils.cc. Tests written, not run.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/intern/string_utils_tests.cc";
pub const ORIGINAL_LINES: u32 = 139;
pub const STATUS: &str = "written";

pub fn read_next_line(buffer: &[u8]) -> (&[u8], &[u8]) {
    match buffer.iter().position(|&c| c == b'\n') {
        Some(i) => (&buffer[..i], &buffer[i + 1..]),
        None => (buffer, &[]),
    }
}
fn is_whitespace(c: u8) -> bool { c <= b' ' }
pub fn drop_whitespace(s: &[u8]) -> &[u8] {
    let mut i = 0;
    while i < s.len() && is_whitespace(s[i]) { i += 1; }
    &s[i..]
}
fn scan_int(s: &[u8], start: usize) -> (usize, Option<i32>) {
    let mut i = start;
    if i < s.len() && (s[i] == b'+' || s[i] == b'-') { i += 1; }
    let d = i;
    while i < s.len() && s[i].is_ascii_digit() { i += 1; }
    if i == d { return (start, None); }
    match std::str::from_utf8(&s[start..i]).unwrap_or("").parse::<i32>() {
        Ok(v) => (i, Some(v)),
        Err(_) => (i, None),
    }
}
fn scan_float(s: &[u8], start: usize) -> (usize, Option<f32>) {
    let mut i = start;
    if i < s.len() && (s[i] == b'+' || s[i] == b'-') { i += 1; }
    let mut digits = 0;
    while i < s.len() && s[i].is_ascii_digit() { i += 1; digits += 1; }
    if i < s.len() && s[i] == b'.' {
        let mut j = i + 1;
        let mut frac = 0;
        while j < s.len() && s[j].is_ascii_digit() { j += 1; frac += 1; }
        if digits > 0 || frac > 0 { i = j; digits += frac; }
    }
    if digits == 0 { return (start, None); }
    if i < s.len() && (s[i] == b'e' || s[i] == b'E') {
        let mut j = i + 1;
        if j < s.len() && (s[j] == b'+' || s[j] == b'-') { j += 1; }
        let e = j;
        while j < s.len() && s[j].is_ascii_digit() { j += 1; }
        if j > e { i = j; }
    }
    match std::str::from_utf8(&s[start..i]).unwrap_or("").parse::<f32>() {
        Ok(v) if v.is_finite() => (i, Some(v)),
        _ => (i, None),
    }
}
pub fn parse_int(s: &[u8], fallback: i32, skip_space: bool) -> (&[u8], i32) {
    let start = if skip_space { s.len() - drop_whitespace(s).len() } else { 0 };
    let (end, v) = scan_int(s, start);
    (&s[end..], v.unwrap_or(fallback))
}
pub fn parse_float(s: &[u8], fallback: f32, skip_space: bool, require_trailing: bool) -> (&[u8], f32) {
    let start = if skip_space { s.len() - drop_whitespace(s).len() } else { 0 };
    let (end, v) = scan_float(s, start);
    match v {
        None => (&s[end..], fallback),
        Some(v) if require_trailing && end < s.len() && !is_whitespace(s[end]) => {
            let rest = &s[start..];
            (if rest.first() == Some(&b'+') { &rest[1..] } else { rest }, fallback)
        }
        Some(v) => (&s[end..], v),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn text(b: &[u8]) -> &str { std::str::from_utf8(b).unwrap() }

    #[test]
    fn read_next_line_cases() {
        let mut s: &[u8] = b"abc\n  \n\nline with \t spaces\nCRLF ending:\r\na";
        for expected in ["abc", "  ", "", "line with \t spaces", "CRLF ending:\r", "a"] {
            let (line, rest) = read_next_line(s);
            assert_eq!(expected, text(line));
            s = rest;
        }
        assert!(s.is_empty());
    }
    #[test]
    fn drop_whitespace_cases() {
        for (input, expected) in [
            ("", ""), (" ", ""), ("   ", ""), (" \t\n\r ", ""),
            (" a", "a"), ("   a b", "a b"), (" a b   ", "a b   "),
            ("c", "c"), (" \t d", "d"),
        ] {
            assert_eq!(expected, text(drop_whitespace(input.as_bytes())));
        }
    }
    #[test]
    fn parse_int_valid() {
        let mut s: &[u8] = b"1 -10 \t  1234 1234567890 +7 123a";
        for expected in [1, -10, 1234, 1234567890, 7, 123] {
            let (rest, val) = parse_int(s, 0, true);
            assert_eq!(expected, val);
            s = rest;
        }
        assert_eq!("a", text(s));
    }
    #[test]
    fn parse_int_invalid() {
        let (rest, val) = parse_int(b"--123", -1, true);
        assert_eq!(("--123", -1), (text(rest), val));
        let (rest, val) = parse_int(b"foobar", -2, true);
        assert_eq!(("foobar", -2), (text(rest), val));
        let (rest, val) = parse_int(b"1234567890123 a", -3, true);
        assert_eq!((" a", -3), (text(rest), val));
        let (rest, val) = parse_int(b" 1", -4, false);
        assert_eq!((" 1", -4), (text(rest), val));
    }
    #[test]
    fn parse_float_valid() {
        let mut s: &[u8] = b"1 -10 123.5 -17.125 0.1 1e6 50.0e-1";
        for expected in [1.0f32, -10.0, 123.5, -17.125, 0.1, 1.0e6, 5.0] {
            let (rest, val) = parse_float(s, 0.0, true, false);
            assert_eq!(expected, val);
            s = rest;
        }
        assert!(s.is_empty());
    }
    #[test]
    fn parse_float_invalid() {
        let (rest, val) = parse_float(b"_0", -1.0, true, false);
        assert_eq!(("_0", -1.0), (text(rest), val));
        let (rest, val) = parse_float(b"..5", -2.0, true, false);
        assert_eq!(("..5", -2.0), (text(rest), val));
        let (rest, val) = parse_float(b"9.0e500 a", -3.0, true, false);
        assert_eq!((" a", -3.0), (text(rest), val));
        let (rest, val) = parse_float(b" 1", -4.0, false, false);
        assert_eq!((" 1", -4.0), (text(rest), val));
        let (rest, val) = parse_float(b"  123.5.png", -5.0, true, true);
        assert_eq!(("123.5.png", -5.0), (text(rest), val));
    }
}
