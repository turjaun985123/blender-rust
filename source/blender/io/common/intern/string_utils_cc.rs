//! Rust equivalent of upstream Blender file `source/blender/io/common/intern/string_utils.cc`.
//! Self-contained; no copied upstream code. Upstream parses via the
//! bundled fast_float library; here a small scanner reproduces its
//! observable behaviour (leading '+', optional whitespace skipping,
//! invalid/out-of-range detection, consumed-length reporting).
pub const ORIGINAL_PATH: &str = "source/blender/io/common/intern/string_utils.cc";
pub const ORIGINAL_LINES: u32 = 153;
pub const STATUS: &str = "written-partial: fast_float replaced by local scanner with same success/remainder semantics";

/// Next line without its '\n'; returns (line, remaining buffer).
/// A trailing '\r' is kept, as upstream.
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
pub fn drop_non_whitespace(s: &[u8]) -> &[u8] {
    let mut i = 0;
    while i < s.len() && !is_whitespace(s[i]) { i += 1; }
    &s[i..]
}
fn skip(s: &[u8], skip_space: bool) -> usize {
    if skip_space { s.len() - drop_whitespace(s).len() } else { 0 }
}
/// Scan an integer token starting at `start`. Returns (end, value)
/// where end is one past the last digit; value None on invalid syntax
/// or i32 overflow (end then follows fast_float: past the digits for
/// overflow, at the token start for invalid syntax).
fn scan_int(s: &[u8], start: usize) -> (usize, Option<i32>) {
    let mut i = start;
    if i < s.len() && (s[i] == b'+' || s[i] == b'-') { i += 1; }
    let digits_start = i;
    while i < s.len() && s[i].is_ascii_digit() { i += 1; }
    if i == digits_start { return (start, None); }
    match std::str::from_utf8(&s[start..i]).unwrap_or("").parse::<i32>() {
        Ok(v) => (i, Some(v)),
        Err(_) => (i, None),
    }
}
/// Scan a float token: sign, digits with optional fraction, or a
/// leading-dot fraction, then optional exponent. Same end reporting.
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
        let exp_start = j;
        while j < s.len() && s[j].is_ascii_digit() { j += 1; }
        if j > exp_start { i = j; }
    }
    match std::str::from_utf8(&s[start..i]).unwrap_or("").parse::<f32>() {
        Ok(v) if v.is_finite() => (i, Some(v)),
        // Out of float range counts as failure, token still consumed.
        _ => (i, None),
    }
}
/// Parse int, failing (fallback, success=false) on invalid syntax,
/// overflow, or unconsumed trailing input.
pub fn try_parse_int(s: &[u8], fallback: i32, skip_space: bool) -> (&[u8], bool, i32) {
    let start = skip(s, skip_space);
    let (end, value) = scan_int(s, start);
    match value {
        Some(v) if end == s.len() => (&s[end..], true, v),
        _ => (&s[end..], false, fallback),
    }
}
/// Float version; note upstream's fallback parameter is an int.
pub fn try_parse_float(s: &[u8], fallback: i32, skip_space: bool) -> (&[u8], bool, f32) {
    let start = skip(s, skip_space);
    let (end, value) = scan_float(s, start);
    match value {
        Some(v) if end == s.len() => (&s[end..], true, v),
        _ => (&s[end..], false, fallback as f32),
    }
}
pub fn parse_int(s: &[u8], fallback: i32, skip_space: bool) -> (&[u8], i32) {
    let start = skip(s, skip_space);
    let (end, value) = scan_int(s, start);
    (&s[end..], value.unwrap_or(fallback))
}
fn drop_plus(s: &[u8]) -> &[u8] {
    if s.first() == Some(&b'+') { &s[1..] } else { s }
}
pub fn parse_float(
    s: &[u8], fallback: f32, skip_space: bool, require_trailing_space: bool,
) -> (&[u8], f32) {
    let start = skip(s, skip_space);
    let (end, value) = scan_float(s, start);
    match value {
        None => (&s[end..], fallback),
        Some(v) => {
            if require_trailing_space && end < s.len() && !is_whitespace(s[end]) {
                // Trailing non-space: do not eat the number (a leading
                // '+' is still dropped, matching upstream).
                (drop_plus(&s[start..]), fallback)
            } else {
                (&s[end..], v)
            }
        }
    }
}
pub fn parse_floats(
    s: &[u8], fallback: f32, count: usize, require_trailing_space: bool,
) -> (&[u8], Vec<f32>) {
    let mut rest = s;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let (next, v) = parse_float(rest, fallback, true, require_trailing_space);
        rest = next;
        out.push(v);
    }
    (rest, out)
}
