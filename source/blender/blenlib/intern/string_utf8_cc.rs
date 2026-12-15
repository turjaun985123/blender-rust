//! Rust conversion of upstream Blender file
//! `source/blender/blenlib/intern/string_utf8.cc`.
//!
//! Upstream commit: 7d892b4e. Functions work on byte slices (invalid UTF-8
//! is a first-class input upstream, so `&str` would be wrong); invalid
//! bytes count as one character / are copied as-is where upstream does so.
//! Decoding follows RFC 3629 (overlong forms, surrogates and values above
//! U+10FFFF are errors), matching `utf8_char_size_checked`/`utf8_char_decode`.
//!
//! Omissions (why `written-partial`):
//! - `BLI_snprintf_utf8` family does not interpret C format strings;
//!   `snprintf_utf8`/`snprintf_utf8_rlen` take pre-formatted text and keep
//!   the truncation semantics (never splitting a character).
//! - `BLI_wcwidth_or_error` approximates Markus Kuhn's `mk_wcwidth` table
//!   with the standard combining/wide ranges instead of the exact table.
//! - UTF32 case conversion uses Rust's Unicode case mapping restricted to
//!   single-char results (multi-char mappings like ß->SS stay unchanged,
//!   as upstream) instead of upstream's hand-written range tables.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/string_utf8.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1422;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// Upstream `BLI_UTF8_MAX`.
pub const UTF8_MAX: usize = 4;
/// Upstream `BLI_UTF8_WIDTH_MAX`.
pub const UTF8_WIDTH_MAX: i32 = 2;
/// Upstream `BLI_UTF8_ERR`.
pub const UTF8_ERR: u32 = u32::MAX;
/// Upstream `BLI_UTF8_REPLACEMENT_CHARACTER`.
pub const UTF8_REPLACEMENT_CHARACTER: u32 = 0xFFFD;

fn cstr_len(s: &[u8]) -> usize {
    s.iter().position(|&c| c == 0).unwrap_or(s.len())
}

/// Upstream `utf8_char_compute_skip`: sequence length from the lead byte
/// alone (invalid leads fall back to 1).
fn utf8_char_compute_skip(c: u8) -> usize {
    if c >= 0xC0 {
        if c & 0xE0 == 0xC0 {
            return 2;
        }
        if c & 0xF0 == 0xE0 {
            return 3;
        }
        if c & 0xF8 == 0xF0 {
            return 4;
        }
    }
    1
}

/// Upstream `utf8_char_size_checked(p, p_len)`: sequence size, -1 invalid,
/// 0 when `p_len` cuts off a possibly-valid sequence.
fn utf8_char_size_checked(p: &[u8]) -> i32 {
    if p.is_empty() {
        return -1;
    }
    let c = p[0];
    if c < 0x80 {
        return 1;
    }
    if !(0xC2..=0xF4).contains(&c) {
        return -1;
    }
    if p.len() < 2 {
        return 0;
    }
    let second = p[1];
    if c < 0xE0 {
        return if (0x80..=0xBF).contains(&second) { 2 } else { -1 };
    }
    if c < 0xF0 {
        let min = if c == 0xE0 { 0xA0 } else { 0x80 };
        let max = if c == 0xED { 0x9F } else { 0xBF };
        if second < min || second > max {
            return -1;
        }
        if p.len() < 3 {
            return 0;
        }
        return if p[2] & 0xC0 == 0x80 { 3 } else { -1 };
    }
    let min = if c == 0xF0 { 0x90 } else { 0x80 };
    let max = if c == 0xF4 { 0x8F } else { 0xBF };
    if second < min || second > max {
        return -1;
    }
    if p.len() < 3 {
        return 0;
    }
    if p[2] & 0xC0 != 0x80 {
        return -1;
    }
    if p.len() < 4 {
        return 0;
    }
    if p[3] & 0xC0 == 0x80 {
        4
    } else {
        -1
    }
}

/// Upstream `utf8_char_compute_skip_or_error_with_mask` +
/// `utf8_char_decode`: decode the first code-point or `UTF8_ERR`.
fn utf8_decode_first(p: &[u8]) -> u32 {
    if p.is_empty() {
        return UTF8_ERR;
    }
    let c = p[0];
    let (mask, len): (u32, usize) = if c < 0x80 {
        (0x7F, 1)
    } else if c & 0xE0 == 0xC0 {
        (0x1F, 2)
    } else if c & 0xF0 == 0xE0 {
        (0x0F, 3)
    } else if c & 0xF8 == 0xF0 {
        (0x07, 4)
    } else {
        return UTF8_ERR;
    };
    if p.len() < len {
        return UTF8_ERR;
    }
    let mut result = (c as u32) & mask;
    for &cont in &p[1..len] {
        if cont & 0xC0 != 0x80 {
            return UTF8_ERR;
        }
        result = (result << 6) | ((cont as u32) & 0x3F);
    }
    let valid = match len {
        2 => result >= 0x80,
        3 => result >= 0x800 && !(0xD800..=0xDFFF).contains(&result),
        4 => (0x10000..=0x10FFFF).contains(&result),
        _ => true,
    };
    if valid {
        result
    } else {
        UTF8_ERR
    }
}

/// Upstream `BLI_str_utf8_invalid_byte(str, str_len)`: byte index of the
/// first invalid sequence (a NUL byte counts as invalid), or -1.
pub fn str_utf8_invalid_byte(s: &[u8]) -> i64 {
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        if c == 0 {
            return i as i64;
        }
        if c < 0x80 {
            i += 1;
            continue;
        }
        // Checked size covers overlong/surrogate/range rules; a cut-off
        // sequence (0) at the end is invalid here, as upstream.
        match utf8_char_size_checked(&s[i..]) {
            size if size > 0 => i += size as usize,
            _ => return i as i64,
        }
    }
    -1
}

/// Upstream `BLI_str_utf8_invalid_strip`: remove invalid bytes in place,
/// NUL-terminate, return how many bytes were stripped.
pub fn str_utf8_invalid_strip(s: &mut [u8], str_len: usize) -> i32 {
    let src: Vec<u8> = s[..str_len.min(s.len())].to_vec();
    let mut out: Vec<u8> = Vec::with_capacity(src.len());
    let mut rest = &src[..];
    loop {
        let bad = str_utf8_invalid_byte(rest);
        if bad == -1 {
            out.extend_from_slice(rest);
            break;
        }
        out.extend_from_slice(&rest[..bad as usize]);
        rest = &rest[bad as usize + 1..];
    }
    let stripped = (src.len() - out.len()) as i32;
    s[..out.len()].copy_from_slice(&out);
    if out.len() < s.len() {
        s[out.len()] = 0;
    }
    stripped
}

/// Upstream `BLI_str_utf8_invalid_substitute`: replace each invalid byte
/// with `substitute` (must be non-zero), return the count.
pub fn str_utf8_invalid_substitute(s: &mut [u8], str_len: usize, substitute: u8) -> i32 {
    assert!(substitute != 0);
    let len = str_len.min(s.len());
    let mut tot = 0;
    let mut offset = 0;
    while offset < len {
        let bad = str_utf8_invalid_byte(&s[offset..len]);
        if bad == -1 {
            break;
        }
        let pos = offset + bad as usize;
        s[pos] = substitute;
        offset = pos + 1;
        tot += 1;
    }
    tot
}

/// Upstream `BLI_str_utf8_invalid_substitute_if_needed`: `None` when the
/// string is already valid (use it as-is); otherwise the substituted copy
/// (truncated to `buf_size` bytes incl. terminator, UTF-8-safe).
pub fn str_utf8_invalid_substitute_if_needed(
    s: &[u8],
    substitute: u8,
    buf_size: usize,
) -> Option<Vec<u8>> {
    let bad = str_utf8_invalid_byte(s);
    if bad == -1 {
        return None;
    }
    let mut buf = vec![0u8; buf_size];
    if (bad as usize) >= buf_size {
        strncpy_utf8(&mut buf, s);
        let n = cstr_len(&buf);
        buf.truncate(n);
        return Some(buf);
    }
    let n = s.len().min(buf_size.saturating_sub(1));
    buf[..n].copy_from_slice(&s[..n]);
    str_utf8_invalid_substitute(&mut buf[bad as usize..], n - bad as usize, substitute);
    buf.truncate(n);
    Some(buf)
}

/// Upstream `str_utf8_copy_max_bytes_impl`: copy at most `max_bytes`,
/// never splitting a character; invalid bytes copy one at a time.
/// Returns bytes copied.
fn copy_max_bytes(dst: &mut [u8], src: &[u8], max_bytes: usize) -> usize {
    let src = &src[..cstr_len(src)];
    let cap = max_bytes.min(dst.len());
    let mut written = 0;
    while written < cap && written < src.len() {
        let remaining = cap - written;
        let size = if src[written] >= 0x80 {
            match utf8_char_size_checked(&src[written..written + remaining.min(src.len() - written)]) {
                0 => break, // would split a character
                s => (s.max(1)) as usize,
            }
        } else {
            1
        };
        if written + size > cap || written + size > src.len() {
            break;
        }
        dst[written..written + size].copy_from_slice(&src[written..written + size]);
        written += size;
    }
    written
}

/// Upstream `BLI_strncpy_utf8(dst, src, dst_maxncpy)`.
pub fn strncpy_utf8(dst: &mut [u8], src: &[u8]) {
    strncpy_utf8_rlen(dst, src);
}
/// Upstream `BLI_strncpy_utf8_rlen`: returns bytes copied excl. terminator.
pub fn strncpy_utf8_rlen(dst: &mut [u8], src: &[u8]) -> usize {
    if dst.is_empty() {
        return 0;
    }
    let n = copy_max_bytes(dst, src, dst.len() - 1);
    dst[n] = 0;
    n
}
/// Upstream `BLI_strncpy_utf8_rlen_unterminated`: no terminator reserved.
pub fn strncpy_utf8_rlen_unterminated(dst: &mut [u8], src: &[u8]) -> usize {
    copy_max_bytes(dst, src, dst.len())
}

/// Upstream `BLI_str_utf8_as_unicode_step_or_error(p, p_len, index)`:
/// decode at `index`, advancing it on success; `UTF8_ERR` on error.
pub fn str_utf8_as_unicode_step_or_error(p: &[u8], index: &mut usize) -> u32 {
    if *index >= p.len() {
        return UTF8_ERR;
    }
    let len = utf8_char_compute_skip(p[*index]);
    // A lead byte that is a continuation/invalid start errors in decode.
    if *index + len > p.len() {
        return UTF8_ERR;
    }
    let result = utf8_decode_first(&p[*index..]);
    if result == UTF8_ERR {
        return UTF8_ERR;
    }
    *index += len;
    result
}
/// Upstream `BLI_str_utf8_as_unicode_step_safe`: invalid bytes yield the
/// byte value and advance by one.
pub fn str_utf8_as_unicode_step_safe(p: &[u8], index: &mut usize) -> u32 {
    let result = str_utf8_as_unicode_step_or_error(p, index);
    if result == UTF8_ERR {
        let byte = p[*index] as u32;
        *index += 1;
        byte
    } else {
        result
    }
}
/// Upstream `str_utf8_len`: character count, invalid bytes count as one.
fn str_utf8_len(s: &[u8]) -> usize {
    let mut index = 0;
    let mut len = 0;
    while index < s.len() {
        str_utf8_as_unicode_step_safe(s, &mut index);
        len += 1;
    }
    len
}
/// Upstream `BLI_strlen_utf8_ex`: `(char_count, byte_len)`.
pub fn strlen_utf8_ex(s: &[u8]) -> (usize, usize) {
    let byte_len = cstr_len(s);
    (str_utf8_len(&s[..byte_len]), byte_len)
}
/// Upstream `BLI_strlen_utf8`.
pub fn strlen_utf8(s: &[u8]) -> usize {
    strlen_utf8_ex(s).0
}
/// Upstream `BLI_strnlen_utf8_ex(str, maxlen)`: like `strlen_utf8_ex` but
/// bounded, and a trailing cut-off sequence is not counted.
pub fn strnlen_utf8_ex(s: &[u8], maxlen: usize) -> (usize, usize) {
    let mut byte_len = cstr_len(&s[..maxlen.min(s.len())]);
    if byte_len == maxlen && byte_len != 0 {
        let last = str_find_prev_char_utf8(&s[..byte_len], byte_len);
        if utf8_char_size_checked(&s[last..byte_len]) == 0 {
            byte_len = last;
        }
    }
    (str_utf8_len(&s[..byte_len]), byte_len)
}
/// Upstream `BLI_strnlen_utf8`.
pub fn strnlen_utf8(s: &[u8], maxlen: usize) -> usize {
    strnlen_utf8_ex(s, maxlen).0
}

/// Upstream `BLI_snprintf_utf8` return semantics for pre-formatted text:
/// truncated without splitting a character; returns the would-be length.
pub fn snprintf_utf8(dst: &mut [u8], formatted: &str) -> usize {
    strncpy_utf8(dst, formatted.as_bytes());
    formatted.len()
}
/// Upstream `BLI_snprintf_utf8_rlen`: returns bytes written.
pub fn snprintf_utf8_rlen(dst: &mut [u8], formatted: &str) -> usize {
    strncpy_utf8_rlen(dst, formatted.as_bytes())
}

/// Upstream `BLI_wcwidth_or_error`: columns for a code-point, -1 for
/// control/non-printable. Private-use, symbols and emoticons are double
/// width upstream; combining marks are zero, East-Asian wide/fullwidth 2.
pub fn wcwidth_or_error(ucs: u32) -> i32 {
    if ucs >= 0xF0000 || (0xE000..0xF8FF).contains(&ucs) || (0x1F300..0x1FBFF).contains(&ucs) {
        return 2;
    }
    if ucs == 0 {
        return 0;
    }
    if ucs < 0x20 || (0x7F..0xA0).contains(&ucs) {
        return -1;
    }
    if is_combining(ucs) {
        return 0;
    }
    if is_wide(ucs) {
        return 2;
    }
    1
}
fn is_combining(ucs: u32) -> bool {
    matches!(ucs,
        0x0300..=0x036F | 0x0483..=0x0489 | 0x0591..=0x05BD | 0x05BF | 0x05C1..=0x05C2
        | 0x05C4..=0x05C7 | 0x0610..=0x061A | 0x064B..=0x065F | 0x0670 | 0x06D6..=0x06DC
        | 0x0E31 | 0x0E34..=0x0E3A | 0x0E47..=0x0E4E | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF
        | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2064 | 0x20D0..=0x20FF
        | 0x3099..=0x309A | 0xFE00..=0xFE0F | 0xFE20..=0xFE2F | 0xFEFF)
}
fn is_wide(ucs: u32) -> bool {
    matches!(ucs,
        0x1100..=0x115F | 0x2329..=0x232A | 0x2E80..=0x303E | 0x3040..=0xA4CF
        | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF | 0xFE10..=0xFE19 | 0xFE30..=0xFE6F
        | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6 | 0x1F300..=0x1F64F | 0x1F900..=0x1F9FF
        | 0x20000..=0x2FFFD | 0x30000..=0x3FFFD)
}
/// Upstream `BLI_wcwidth_safe`: error becomes 1.
pub fn wcwidth_safe(ucs: u32) -> i32 {
    let columns = wcwidth_or_error(ucs);
    if columns >= 0 {
        columns
    } else {
        1
    }
}
/// Upstream `BLI_wcswidth_or_error`: total width, -1 if any char errors.
pub fn wcswidth_or_error(pwcs: &[u32]) -> i32 {
    let mut total = 0;
    for &c in pwcs {
        let w = wcwidth_or_error(c);
        if w < 0 {
            return -1;
        }
        total += w;
    }
    total
}
/// Upstream `BLI_str_utf8_char_width_or_error` / `_safe`.
pub fn str_utf8_char_width_or_error(p: &[u8]) -> i32 {
    let unicode = str_utf8_as_unicode_or_error(p);
    if unicode == UTF8_ERR {
        -1
    } else {
        wcwidth_or_error(unicode)
    }
}
pub fn str_utf8_char_width_safe(p: &[u8]) -> i32 {
    let unicode = str_utf8_as_unicode_or_error(p);
    if unicode == UTF8_ERR {
        1
    } else {
        wcwidth_safe(unicode)
    }
}

/// Upstream `BLI_str_utf32_char_to_upper` (single-char mapping only).
pub fn str_utf32_char_to_upper(wc: u32) -> u32 {
    single_char_case(wc, true)
}
/// Upstream `BLI_str_utf32_char_to_lower` (single-char mapping only).
pub fn str_utf32_char_to_lower(wc: u32) -> u32 {
    single_char_case(wc, false)
}
fn single_char_case(wc: u32, upper: bool) -> u32 {
    let Some(ch) = char::from_u32(wc) else {
        return wc;
    };
    let mut iter = if upper {
        ch.to_uppercase().collect::<Vec<_>>().into_iter()
    } else {
        ch.to_lowercase().collect::<Vec<_>>().into_iter()
    };
    match (iter.next(), iter.next()) {
        (Some(only), None) => only as u32,
        _ => wc, // multi-char mapping: unchanged, as upstream
    }
}

/// Upstream `BLI_str_utf32_char_is_breaking_space`.
pub fn str_utf32_char_is_breaking_space(codepoint: u32) -> bool {
    matches!(
        codepoint,
        0x20 | 0x1680 | 0x2000..=0x2006 | 0x2008..=0x200A | 0x205F | 0x3000
    )
}
/// Upstream `BLI_str_utf32_char_is_optional_break_after`.
pub fn str_utf32_char_is_optional_break_after(codepoint: u32, codepoint_prev: u32) -> bool {
    if matches!(codepoint, 0x5C | 0x5F) {
        return true;
    }
    if codepoint == b'/' as u32 && !(b'0' as u32..=b'9' as u32).contains(&codepoint_prev) {
        return true;
    }
    if matches!(codepoint, 0x2D | 0x2010 | 0x2014)
        && !str_utf32_char_is_breaking_space(codepoint_prev)
    {
        return true;
    }
    if matches!(codepoint,
        0x2E80..=0x2FFF | 0x3040..=0x309F | 0x30A2..=0x30FA | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF | 0x3130..=0x318F)
    {
        return true;
    }
    matches!(codepoint, 0x0F0D | 0x0F0B)
}
/// Upstream `BLI_str_utf32_char_is_optional_break_before`.
pub fn str_utf32_char_is_optional_break_before(codepoint: u32, codepoint_prev: u32) -> bool {
    if str_utf32_char_is_breaking_space(codepoint) {
        return false;
    }
    let is_digit = (b'0' as u32..=b'9' as u32).contains(&codepoint);
    if matches!(codepoint_prev, 0x2C | 0x3A | 0x3B | 0x037E | 0x0589 | 0x060C | 0x060D | 0x07F8 | 0x2044)
        && !is_digit
    {
        return true;
    }
    if codepoint_prev == b'.' as u32 && codepoint != b'.' as u32 && !is_digit {
        return true;
    }
    if matches!(codepoint_prev,
        0x3001 | 0x3002 | 0xFE10 | 0xFE11 | 0xFE12 | 0xFE50 | 0xFE52 | 0xFF0C | 0xFF0E | 0xFF61 | 0xFF64)
    {
        return true;
    }
    matches!(codepoint_prev,
        0x21 | 0x3F | 0x05C6 | 0x061B | 0x061E | 0x061F | 0x06D4 | 0x07F9 | 0x0F0D | 0xFF01 | 0xFF1F)
}
/// Upstream `BLI_str_utf32_char_is_terminal_punctuation`.
pub fn str_utf32_char_is_terminal_punctuation(codepoint: u32) -> bool {
    matches!(codepoint,
        0x002E | 0x2024 | 0xFE52 | 0xFF0E | 0x0021 | 0x003F | 0x0589 | 0x061F | 0x06D4
        | 0x0964 | 0x0965 | 0x104A | 0x104B | 0x1362 | 0x1367 | 0x1368 | 0x17D4 | 0x17D5
        | 0x203C | 0x203D | 0x2047 | 0x2048 | 0x2049 | 0x3002 | 0xA9C8 | 0xA9C9 | 0xFE12
        | 0xFE15 | 0xFE16 | 0xFE56 | 0xFE57 | 0xFF01 | 0xFF1F | 0xFF61)
}

/// Upstream `BLI_str_utf8_size_or_error` / `BLI_str_utf8_size_safe`.
pub fn str_utf8_size_or_error(p: &[u8]) -> i32 {
    utf8_char_size_checked(&p[..p.len().min(UTF8_MAX)])
}
pub fn str_utf8_size_safe(p: &[u8]) -> i32 {
    str_utf8_size_or_error(p).max(1)
}
/// Upstream `BLI_str_utf8_as_unicode_or_error` / `_safe` (byte value on error).
pub fn str_utf8_as_unicode_or_error(p: &[u8]) -> u32 {
    utf8_decode_first(p)
}
pub fn str_utf8_as_unicode_safe(p: &[u8]) -> u32 {
    let result = str_utf8_as_unicode_or_error(p);
    if result == UTF8_ERR {
        p.first().copied().unwrap_or(0) as u32
    } else {
        result
    }
}
/// Upstream `BLI_str_utf8_from_unicode_len` (surrogates/>U+10FFFF become
/// the replacement character first).
pub fn str_utf8_from_unicode_len(c: u32) -> usize {
    let c = sanitize_codepoint(c);
    if c < 0x80 {
        1
    } else if c < 0x800 {
        2
    } else if c < 0x10000 {
        3
    } else {
        4
    }
}
fn sanitize_codepoint(c: u32) -> u32 {
    if (0xD800..=0xDFFF).contains(&c) || c > 0x10FFFF {
        UTF8_REPLACEMENT_CHARACTER
    } else {
        c
    }
}
/// Upstream `BLI_str_utf8_from_unicode(c, dst)`: encode into `dst`;
/// when it does not fit, zero-fill and return `dst.len()`.
pub fn str_utf8_from_unicode(c: u32, dst: &mut [u8]) -> usize {
    let c = sanitize_codepoint(c);
    let len = str_utf8_from_unicode_len(c);
    if dst.len() < len {
        dst.fill(0);
        return dst.len();
    }
    let ch = char::from_u32(c).unwrap_or('\u{FFFD}');
    let mut buf = [0u8; 4];
    dst[..len].copy_from_slice(ch.encode_utf8(&mut buf).as_bytes());
    len
}
/// Upstream `BLI_str_utf8_as_utf32(dst, src, dst_maxncpy)`: decode into
/// `dst` (invalid bytes as-is), NUL-terminated; returns count.
pub fn str_utf8_as_utf32(dst: &mut [u32], src: &[u8]) -> usize {
    if dst.is_empty() {
        return 0;
    }
    let src = &src[..cstr_len(src)];
    let maxlen = dst.len() - 1;
    let mut index = 0;
    let mut len = 0;
    while index < src.len() && len != maxlen {
        dst[len] = str_utf8_as_unicode_step_safe(src, &mut index);
        len += 1;
    }
    dst[len] = 0;
    len
}
/// Upstream `BLI_str_utf32_as_utf8(dst, src)`: encode code-points until
/// NUL or the buffer fills (never splitting); returns bytes written.
pub fn str_utf32_as_utf8(dst: &mut [u8], src: &[u32]) -> usize {
    if dst.is_empty() {
        return 0;
    }
    let max = dst.len() - 1;
    let mut len = 0;
    for &c in src {
        if c == 0 || len >= max {
            break;
        }
        len += str_utf8_from_unicode(c, &mut dst[len..max]);
    }
    // A final char that did not fit was zero-filled; back over it.
    while len > 0 && dst[len - 1] == 0 {
        len -= 1;
    }
    dst[len] = 0;
    len
}
/// Upstream `BLI_str_utf32_as_utf8_len_ex` / `BLI_str_utf32_as_utf8_len`.
pub fn str_utf32_as_utf8_len_ex(src: &[u32], src_maxlen: usize) -> usize {
    src[..src_maxlen.min(src.len())]
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| str_utf8_from_unicode_len(c))
        .sum()
}
pub fn str_utf32_as_utf8_len(src: &[u32]) -> usize {
    str_utf32_as_utf8_len_ex(src, src.len())
}
/// Upstream `BLI_str_find_prev_char_utf8(p, str_start)` as indices: start
/// of the character before byte offset `p` within `s`.
pub fn str_find_prev_char_utf8(s: &[u8], p: usize) -> usize {
    if p == 0 {
        return 0;
    }
    let mut i = p - 1;
    while i > 0 && s[i] & 0xC0 == 0x80 {
        i -= 1;
    }
    i
}
/// Upstream `BLI_str_find_next_char_utf8(p, str_end)` as indices.
pub fn str_find_next_char_utf8(s: &[u8], p: usize) -> usize {
    if p >= s.len() || s[p] == 0 {
        return p.min(s.len());
    }
    let mut i = p + 1;
    while i < s.len() && s[i] & 0xC0 == 0x80 {
        i += 1;
    }
    i
}
/// Upstream `BLI_str_partition_ex_utf8` (+ `_utf8`/`_rpartition_utf8`):
/// split at the first/last delimiter code-point. Returns
/// `(prefix_byte_len, sep_index, suffix_index)`.
pub fn str_partition_ex_utf8(
    s: &[u8],
    end: Option<usize>,
    delim: &[u32],
    from_right: bool,
) -> (usize, Option<usize>, Option<usize>) {
    let limit = end.unwrap_or_else(|| cstr_len(s)).min(s.len());
    let mut matches: Vec<(usize, usize)> = Vec::new(); // (sep, suffix)
    let mut index = 0;
    while index < limit {
        let start = index;
        let c = str_utf8_as_unicode_step_or_error(&s[..limit], &mut index);
        if c == UTF8_ERR {
            break;
        }
        if delim.contains(&c) {
            matches.push((start, index));
            if !from_right {
                break;
            }
        }
    }
    let found = if from_right { matches.last() } else { matches.first() };
    match found {
        Some(&(sep, suf)) => (sep, Some(sep), Some(suf)),
        None => (limit, None, None),
    }
}
pub fn str_partition_utf8(s: &[u8], delim: &[u32]) -> (usize, Option<usize>, Option<usize>) {
    str_partition_ex_utf8(s, None, delim, false)
}
pub fn str_rpartition_utf8(s: &[u8], delim: &[u32]) -> (usize, Option<usize>, Option<usize>) {
    str_partition_ex_utf8(s, None, delim, true)
}
/// Upstream `BLI_str_utf8_truncate_at_size`: if the buffer has no NUL,
/// truncate it at a character boundary and return true.
pub fn str_utf8_truncate_at_size(s: &mut [u8]) -> bool {
    if s.is_empty() || s.contains(&0) {
        return false;
    }
    let (_, byte_len) = strnlen_utf8_ex(s, s.len() - 1);
    s[byte_len] = 0;
    true
}
/// Upstream `BLI_str_utf8_offset_to_index`: character index of byte offset.
pub fn str_utf8_offset_to_index(s: &[u8], offset_target: i32) -> i32 {
    assert!(offset_target >= 0);
    let target = offset_target as usize;
    let mut offset = 0;
    let mut index = 0;
    while offset < s.len() && offset < target {
        str_utf8_as_unicode_step_safe(s, &mut offset);
        index += 1;
    }
    index
}
/// Upstream `BLI_str_utf8_offset_from_index`: byte offset of char index.
pub fn str_utf8_offset_from_index(s: &[u8], index_target: i32) -> i32 {
    assert!(index_target >= 0);
    let mut offset = 0;
    let mut index = 0;
    while offset < s.len() && index < index_target {
        str_utf8_as_unicode_step_safe(s, &mut offset);
        index += 1;
    }
    offset as i32
}
fn offset_to_column(s: &[u8], offset_target: i32, tab_width: Option<i32>) -> i32 {
    assert!(offset_target >= 0);
    let clamp = (offset_target as usize).min(s.len());
    let mut offset = 0;
    let mut column = 0;
    while offset < clamp {
        let code = str_utf8_as_unicode_step_safe(s, &mut offset);
        column += match tab_width {
            Some(tw) if code == b'\t' as u32 => tw - (column % tw),
            _ => wcwidth_safe(code),
        };
    }
    column
}
fn offset_from_column(s: &[u8], column_target: i32, tab_width: Option<i32>) -> i32 {
    let mut offset = 0;
    let mut offset_next = 0;
    let mut column = 0;
    while offset < s.len() && column < column_target {
        let code = str_utf8_as_unicode_step_safe(s, &mut offset_next);
        column += match tab_width {
            Some(tw) if code == b'\t' as u32 => tw - (column % tw),
            _ => wcwidth_safe(code),
        };
        if column > column_target {
            break;
        }
        offset = offset_next;
    }
    offset as i32
}
/// Upstream `BLI_str_utf8_offset_to_column` / `_from_column`.
pub fn str_utf8_offset_to_column(s: &[u8], offset_target: i32) -> i32 {
    offset_to_column(s, offset_target, None)
}
pub fn str_utf8_offset_from_column(s: &[u8], column_target: i32) -> i32 {
    offset_from_column(s, column_target, None)
}
/// Upstream `BLI_str_utf8_offset_to_column_with_tabs` / `_from_column_with_tabs`.
pub fn str_utf8_offset_to_column_with_tabs(s: &[u8], offset_target: i32, tab_width: i32) -> i32 {
    offset_to_column(s, offset_target, Some(tab_width))
}
pub fn str_utf8_offset_from_column_with_tabs(s: &[u8], column_target: i32, tab_width: i32) -> i32 {
    offset_from_column(s, column_target, Some(tab_width))
}
/// Upstream `BLI_str_utf8_column_count`.
pub fn str_utf8_column_count(s: &[u8]) -> i32 {
    str_utf8_offset_to_column(s, s.len() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_detection() {
        assert_eq!(str_utf8_invalid_byte("héllo".as_bytes()), -1);
        assert_eq!(str_utf8_invalid_byte(b"a\xffb"), 1);
        assert_eq!(str_utf8_invalid_byte(b"a\0b"), 1);
        assert_eq!(str_utf8_invalid_byte(&[0xC0, 0x80]), 0); // overlong
        assert_eq!(str_utf8_invalid_byte(&[0xED, 0xA0, 0x80]), 0); // surrogate
        let mut buf = *b"a\xffb\xfec\0";
        assert_eq!(str_utf8_invalid_strip(&mut buf, 5), 2);
        assert_eq!(&buf[..4], b"abc\0");
        let mut buf = *b"a\xffb\0";
        assert_eq!(str_utf8_invalid_substitute(&mut buf, 3, b'?'), 1);
        assert_eq!(&buf[..3], b"a?b");
    }
    #[test]
    fn copy_and_len() {
        let mut buf = [0u8; 5];
        assert_eq!(strncpy_utf8_rlen(&mut buf, "héllo".as_bytes()), 4);
        assert_eq!(&buf, "hél\0".as_bytes());
        let mut buf = [0u8; 4];
        // 'é' (2 bytes) does not fit after "hé" in 3 usable bytes... it does:
        assert_eq!(strncpy_utf8_rlen(&mut buf, "héllo".as_bytes()), 3);
        assert_eq!(strlen_utf8("héllo".as_bytes()), 5);
        assert_eq!(strnlen_utf8_ex("héllo".as_bytes(), 2), (1, 1));
        assert_eq!(strlen_utf8(b"a\xffb"), 3); // invalid counts as one
    }
    #[test]
    fn decode_encode() {
        assert_eq!(str_utf8_as_unicode_or_error("é".as_bytes()), 0xE9);
        assert_eq!(str_utf8_as_unicode_or_error(b"\xff"), UTF8_ERR);
        assert_eq!(str_utf8_as_unicode_safe(b"\xff"), 0xFF);
        let mut dst = [0u32; 8];
        assert_eq!(str_utf8_as_utf32(&mut dst, "aé".as_bytes()), 2);
        assert_eq!(&dst[..3], &[b'a' as u32, 0xE9, 0]);
        let mut buf = [0u8; 8];
        assert_eq!(str_utf32_as_utf8(&mut buf, &[b'a' as u32, 0xE9, 0]), 3);
        assert_eq!(&buf[..3], "aé".as_bytes());
        assert_eq!(str_utf8_from_unicode_len(0xD800), 3); // replacement char
    }
    #[test]
    fn width_case_breaks() {
        assert_eq!(wcwidth_or_error('a' as u32), 1);
        assert_eq!(wcwidth_or_error(0x4E2D), 2); // CJK
        assert_eq!(wcwidth_or_error(0x0301), 0); // combining acute
        assert_eq!(wcwidth_or_error(0x01), -1);
        assert_eq!(wcwidth_safe(0x01), 1);
        assert_eq!(str_utf32_char_to_upper('é' as u32), 'É' as u32);
        assert_eq!(str_utf32_char_to_lower('É' as u32), 'é' as u32);
        assert_eq!(str_utf32_char_to_upper('ß' as u32), 'ß' as u32);
        assert!(str_utf32_char_is_breaking_space(0x3000));
        assert!(!str_utf32_char_is_breaking_space(0x200B));
        assert!(str_utf32_char_is_terminal_punctuation('.' as u32));
        assert_eq!(str_utf8_column_count("a\tb".as_bytes()), 3);
        assert_eq!(str_utf8_offset_to_column_with_tabs(b"a\tb", 3, 4), 5);
        assert_eq!(str_utf8_offset_to_index("héllo".as_bytes(), 3), 2);
        assert_eq!(str_utf8_offset_from_index("héllo".as_bytes(), 2), 3);
        assert_eq!(str_partition_utf8("a/b".as_bytes(), &[b'/' as u32]), (1, Some(1), Some(2)));
    }
}
