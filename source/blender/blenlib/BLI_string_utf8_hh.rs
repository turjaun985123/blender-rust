//! Rust port of upstream Blender file `source/blender/blenlib/BLI_string_utf8.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_string_utf8.hh";
pub const ORIGINAL_LINES: u32 = 408;
pub const STATUS: &str = "written-partial";

//! UTF-8 utilities (`BLI_strncpy_utf8`, invalid-byte handling,
//! unicode conversion, width, partition, offset/column mapping).
//! Byte-slice based so invalid UTF-8 can be represented like the C
//! API. Omitted: printf-style `BLI_snprintf_utf8`/`vsnprintf`
//! (format into a `String`, then `strncpy_utf8_rlen`), and exact
//! `mk_wcwidth` tables (common wide/zero/control ranges covered).

pub const BLI_UTF8_MAX: usize = 4;
pub const BLI_UTF8_WIDTH_MAX: i32 = 2;
pub const BLI_UTF8_ERR: u32 = u32::MAX;
pub const BLI_UTF8_REPLACEMENT_CHARACTER: u32 = 0xFFFD;

/// Decode one code point at `pos`: (codepoint, byte length) or None
/// when invalid/truncated.
fn decode(data: &[u8], pos: usize) -> Option<(u32, usize)> {
    let b0 = *data.get(pos)?;
    if b0 < 0x80 {
        return Some((b0 as u32, 1));
    }
    let (len, mut cp, min) = if b0 & 0xE0 == 0xC0 {
        (2, (b0 & 0x1F) as u32, 0x80)
    } else if b0 & 0xF0 == 0xE0 {
        (3, (b0 & 0x0F) as u32, 0x800)
    } else if b0 & 0xF8 == 0xF0 {
        (4, (b0 & 0x07) as u32, 0x10000)
    } else {
        return None;
    };
    for i in 1..len {
        let b = *data.get(pos + i)?;
        if b & 0xC0 != 0x80 {
            return None;
        }
        cp = (cp << 6) | (b & 0x3F) as u32;
    }
    if cp < min || !bli_str_utf32_char_is_valid(cp) {
        return None;
    }
    Some((cp, len))
}

/// `BLI_str_utf32_char_is_valid`.
pub fn bli_str_utf32_char_is_valid(cp: u32) -> bool {
    cp < 0xD800 || (cp > 0xDFFF && cp <= 0x10FFFF)
}

/// `BLI_strncpy_utf8_rlen`: copy `src` into `dst` (incl. NUL room),
/// truncating on a code-point boundary; returns bytes copied.
pub fn bli_strncpy_utf8_rlen(dst: &mut [u8], src: &[u8]) -> usize {
    if dst.is_empty() {
        return 0;
    }
    let max = dst.len() - 1;
    let mut len = 0;
    while len < src.len() && src[len] != 0 {
        match decode(src, len) {
            Some((_, n)) if len + n <= max => len += n,
            _ => break,
        }
    }
    dst[..len].copy_from_slice(&src[..len]);
    dst[len] = 0;
    len
}
/// `BLI_strncpy_utf8`.
pub fn bli_strncpy_utf8<'a>(dst: &'a mut [u8], src: &[u8]) -> &'a mut [u8] {
    let len = bli_strncpy_utf8_rlen(dst, src);
    &mut dst[..len]
}
/// `BLI_strncpy_utf8_rlen_unterminated`: no terminator written.
pub fn bli_strncpy_utf8_rlen_unterminated(dst: &mut [u8], src: &[u8]) -> usize {
    let mut len = 0;
    while len < src.len() && src[len] != 0 {
        match decode(src, len) {
            Some((_, n)) if len + n <= dst.len() => len += n,
            _ => break,
        }
    }
    dst[..len].copy_from_slice(&src[..len]);
    len
}
/// `STRNCPY_UTF8` / `STRNCPY_UTF8_RLEN` spellings.
pub fn strncpy_utf8(dst: &mut [u8], src: &str) -> usize {
    bli_strncpy_utf8_rlen(dst, src.as_bytes())
}

/// `BLI_str_utf8_invalid_byte`: offset of first invalid byte, -1 ok.
pub fn bli_str_utf8_invalid_byte(s: &[u8]) -> i64 {
    let mut pos = 0;
    while pos < s.len() {
        match decode(s, pos) {
            Some((_, n)) => pos += n,
            None => return pos as i64,
        }
    }
    -1
}
/// `BLI_str_utf8_invalid_strip`: remove invalid bytes in place,
/// return new length.
pub fn bli_str_utf8_invalid_strip(s: &mut [u8]) -> usize {
    let mut read = 0;
    let mut write = 0;
    while read < s.len() {
        match decode(s, read) {
            Some((_, n)) => {
                s.copy_within(read..read + n, write);
                read += n;
                write += n;
            }
            None => read += 1,
        }
    }
    write
}
/// `BLI_str_utf8_invalid_substitute`: replace each invalid byte.
pub fn bli_str_utf8_invalid_substitute(s: &mut [u8], substitute: u8) -> usize {
    let mut pos = 0;
    let mut count = 0;
    while pos < s.len() {
        match decode(s, pos) {
            Some((_, n)) => pos += n,
            None => {
                s[pos] = substitute;
                pos += 1;
                count += 1;
            }
        }
    }
    count
}
/// `BLI_str_utf8_invalid_substitute_if_needed`: borrowed when valid.
pub fn bli_str_utf8_invalid_substitute_if_needed<'a>(
    s: &'a [u8],
    substitute: u8,
    buf: &'a mut Vec<u8>,
) -> &'a [u8] {
    if bli_str_utf8_invalid_byte(s) == -1 {
        return s;
    }
    buf.clear();
    buf.extend_from_slice(s);
    bli_str_utf8_invalid_substitute(buf, substitute);
    buf
}

/// `BLI_str_utf8_size_or_error`: byte size or -1.
pub fn bli_str_utf8_size_or_error(s: &[u8]) -> i32 {
    decode(s, 0).map_or(-1, |(_, n)| n as i32)
}
/// `BLI_str_utf8_size_safe`: byte size, 1 on error.
pub fn bli_str_utf8_size_safe(s: &[u8]) -> i32 {
    decode(s, 0).map_or(1, |(_, n)| n as i32)
}
/// `BLI_str_utf8_as_unicode_or_error`.
pub fn bli_str_utf8_as_unicode_or_error(s: &[u8]) -> u32 {
    decode(s, 0).map_or(BLI_UTF8_ERR, |(cp, _)| cp)
}
/// `BLI_str_utf8_as_unicode_safe`: replacement char on error.
pub fn bli_str_utf8_as_unicode_safe(s: &[u8]) -> u32 {
    decode(s, 0).map_or(BLI_UTF8_REPLACEMENT_CHARACTER, |(cp, _)| cp)
}
/// `BLI_str_utf8_as_unicode_step_safe`: advance `index`.
pub fn bli_str_utf8_as_unicode_step_safe(s: &[u8], index: &mut usize) -> u32 {
    match decode(s, *index) {
        Some((cp, n)) => {
            *index += n;
            cp
        }
        None => {
            *index += 1;
            BLI_UTF8_REPLACEMENT_CHARACTER
        }
    }
}
/// `BLI_str_utf8_as_unicode_step_or_error`.
pub fn bli_str_utf8_as_unicode_step_or_error(s: &[u8], index: &mut usize) -> u32 {
    match decode(s, *index) {
        Some((cp, n)) => {
            *index += n;
            cp
        }
        None => {
            *index += 1;
            BLI_UTF8_ERR
        }
    }
}
/// `BLI_str_utf8_from_unicode_len`.
pub fn bli_str_utf8_from_unicode_len(c: u32) -> usize {
    match c {
        0..=0x7F => 1,
        0x80..=0x7FF => 2,
        0x800..=0xFFFF => 3,
        _ => 4,
    }
}
/// `BLI_str_utf8_from_unicode`: encode into `dst`, return length.
pub fn bli_str_utf8_from_unicode(c: u32, dst: &mut [u8]) -> usize {
    let ch = char::from_u32(c).unwrap_or('\u{FFFD}');
    let mut buf = [0u8; 4];
    let encoded = ch.encode_utf8(&mut buf);
    let len = encoded.len().min(dst.len());
    dst[..len].copy_from_slice(&encoded.as_bytes()[..len]);
    len
}
/// `BLI_str_utf8_as_utf32`: code points written (excl. terminator).
pub fn bli_str_utf8_as_utf32(dst: &mut [u32], src: &[u8]) -> usize {
    let mut pos = 0;
    let mut written = 0;
    while pos < src.len() && src[pos] != 0 && written + 1 < dst.len() {
        dst[written] = bli_str_utf8_as_unicode_step_safe(src, &mut pos);
        written += 1;
    }
    if written < dst.len() {
        dst[written] = 0;
    }
    written
}
/// `BLI_str_utf32_as_utf8`: bytes written (excl. terminator).
pub fn bli_str_utf32_as_utf8(dst: &mut [u8], src: &[u32]) -> usize {
    let mut written = 0;
    for &cp in src {
        if cp == 0 {
            break;
        }
        let len = bli_str_utf8_from_unicode_len(cp);
        if written + len >= dst.len() {
            break;
        }
        written += bli_str_utf8_from_unicode(cp, &mut dst[written..]);
    }
    if written < dst.len() {
        dst[written] = 0;
    }
    written
}
/// `BLI_str_utf32_as_utf8_len_ex` / `_len`.
pub fn bli_str_utf32_as_utf8_len_ex(src: &[u32], src_maxlen: usize) -> usize {
    src.iter()
        .take(src_maxlen)
        .take_while(|&&cp| cp != 0)
        .map(|&cp| bli_str_utf8_from_unicode_len(cp))
        .sum()
}
pub fn bli_str_utf32_as_utf8_len(src: &[u32]) -> usize {
    bli_str_utf32_as_utf8_len_ex(src, usize::MAX)
}

/// `BLI_str_find_prev_char_utf8`: offset of previous char start.
pub fn bli_str_find_prev_char_utf8(s: &[u8], pos: usize) -> usize {
    let mut p = pos.min(s.len());
    if p == 0 {
        return 0;
    }
    p -= 1;
    while p > 0 && s[p] & 0xC0 == 0x80 {
        p -= 1;
    }
    p
}
/// `BLI_str_find_next_char_utf8`: offset of next char start.
pub fn bli_str_find_next_char_utf8(s: &[u8], pos: usize) -> usize {
    if pos >= s.len() {
        return s.len();
    }
    let n = bli_str_utf8_size_safe(&s[pos..]) as usize;
    (pos + n).min(s.len())
}

/// `BLI_strlen_utf8_ex`: (code points, bytes).
pub fn bli_strlen_utf8_ex(s: &[u8]) -> (usize, usize) {
    let mut pos = 0;
    let mut count = 0;
    while pos < s.len() && s[pos] != 0 {
        pos += bli_str_utf8_size_safe(&s[pos..]) as usize;
        count += 1;
    }
    (count, pos.min(s.len()))
}
pub fn bli_strlen_utf8(s: &[u8]) -> usize {
    bli_strlen_utf8_ex(s).0
}
/// `BLI_strnlen_utf8_ex` / `_strnlen_utf8` / `STRNLEN_UTF8`.
pub fn bli_strnlen_utf8_ex(s: &[u8], maxlen: usize) -> (usize, usize) {
    bli_strlen_utf8_ex(&s[..maxlen.min(s.len())])
}
pub fn bli_strnlen_utf8(s: &[u8], maxlen: usize) -> usize {
    bli_strnlen_utf8_ex(s, maxlen).0
}

/// `BLI_wcwidth_or_error`: -1 for control/invalid, else 0/1/2.
/// Private-use, symbols and emoticons count double, as upstream.
pub fn bli_wcwidth_or_error(ucs: u32) -> i32 {
    if ucs >= 0xF0000 || (0xE000..0xF8FF).contains(&ucs) || (0x1F300..0x1FBFF).contains(&ucs) {
        return 2;
    }
    if ucs == 0 {
        return 0;
    }
    if ucs < 32 || (0x7F..0xA0).contains(&ucs) {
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
fn is_combining(cp: u32) -> bool {
    matches!(cp,
        0x0300..=0x036F | 0x0483..=0x0489 | 0x0591..=0x05BD | 0x0610..=0x061A
        | 0x064B..=0x065F | 0x0670 | 0x06D6..=0x06DC | 0x0E31 | 0x0E34..=0x0E3A
        | 0x0E47..=0x0E4E | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x200B..=0x200F
        | 0x20D0..=0x20FF | 0xFE00..=0xFE0F | 0xFE20..=0xFE2F | 0xFEFF)
}
fn is_wide(cp: u32) -> bool {
    matches!(cp,
        0x1100..=0x115F | 0x2E80..=0x303E | 0x3041..=0x33FF | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF | 0xA000..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF
        | 0xFE10..=0xFE19 | 0xFE30..=0xFE6F | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6
        | 0x1F300..=0x1F64F | 0x20000..=0x2FFFD | 0x30000..=0x3FFFD)
}
/// `BLI_wcwidth_safe`: error counts as 1.
pub fn bli_wcwidth_safe(ucs: u32) -> i32 {
    let w = bli_wcwidth_or_error(ucs);
    if w < 0 {
        1
    } else {
        w
    }
}
/// `BLI_wcswidth_or_error`.
pub fn bli_wcswidth_or_error(pwcs: &[u32]) -> i32 {
    let mut total = 0;
    for &cp in pwcs {
        if cp == 0 {
            break;
        }
        let w = bli_wcwidth_or_error(cp);
        if w < 0 {
            return -1;
        }
        total += w;
    }
    total
}
/// `BLI_str_utf8_char_width_or_error` / `_safe`.
pub fn bli_str_utf8_char_width_or_error(s: &[u8]) -> i32 {
    let cp = bli_str_utf8_as_unicode_or_error(s);
    if cp == BLI_UTF8_ERR {
        -1
    } else {
        bli_wcwidth_or_error(cp)
    }
}
pub fn bli_str_utf8_char_width_safe(s: &[u8]) -> i32 {
    let w = bli_str_utf8_char_width_or_error(s);
    if w < 0 {
        1
    } else {
        w
    }
}

/// `BLI_str_utf32_char_to_upper` / `_to_lower`.
pub fn bli_str_utf32_char_to_upper(wc: u32) -> u32 {
    char::from_u32(wc)
        .and_then(|c| c.to_uppercase().next())
        .map_or(wc, |c| c as u32)
}
pub fn bli_str_utf32_char_to_lower(wc: u32) -> u32 {
    char::from_u32(wc)
        .and_then(|c| c.to_lowercase().next())
        .map_or(wc, |c| c as u32)
}
/// `BLI_str_utf32_char_is_breaking_space`.
pub fn bli_str_utf32_char_is_breaking_space(cp: u32) -> bool {
    matches!(cp, 0x20 | 0x1680 | 0x2000..=0x2006 | 0x2008..=0x200A | 0x205F | 0x3000)
}
/// `BLI_str_utf32_char_is_optional_break_after`.
pub fn bli_str_utf32_char_is_optional_break_after(cp: u32, cp_prev: u32) -> bool {
    if matches!(cp, 0x5C | 0x5F) {
        return true;
    }
    if cp == '/' as u32 && !(0x30..=0x39).contains(&cp_prev) {
        return true;
    }
    if matches!(cp, 0x2D | 0x2010 | 0x2014)
        && !bli_str_utf32_char_is_breaking_space(cp_prev)
    {
        return true;
    }
    matches!(cp,
        0x2E80..=0x2FFF | 0x3040..=0x309F | 0x30A2..=0x30FA | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF | 0x3130..=0x318F | 0x0F0D | 0x0F0B)
}
/// `BLI_str_utf32_char_is_optional_break_before`.
pub fn bli_str_utf32_char_is_optional_break_before(cp: u32, cp_prev: u32) -> bool {
    if bli_str_utf32_char_is_breaking_space(cp) {
        return false;
    }
    let is_digit = (0x30..=0x39).contains(&cp);
    // Infix numeric separators, unless a number follows.
    if matches!(cp_prev, 0x2C | 0x3A | 0x3B | 0x037E | 0x0589 | 0x060C | 0x060D | 0x07F8 | 0x2044)
        && !is_digit
    {
        return true;
    }
    if cp_prev == '.' as u32 && cp != '.' as u32 && !is_digit {
        return true;
    }
    // Close punctuation and exclamation/interrogation before.
    matches!(cp_prev,
        0x3001 | 0x3002 | 0xFE10 | 0xFE11 | 0xFE12 | 0xFE50 | 0xFE52 | 0xFF0C
        | 0xFF0E | 0xFF61 | 0xFF64 | 0x21 | 0x3F | 0x05C6 | 0x061B | 0x061E
        | 0x061F | 0x06D4 | 0x07F9 | 0x0F0D | 0xFF01 | 0xFF1F)
}
/// `BLI_str_utf32_char_is_terminal_punctuation`.
pub fn bli_str_utf32_char_is_terminal_punctuation(cp: u32) -> bool {
    matches!(cp,
        0x002E | 0x2024 | 0xFE52 | 0xFF0E | 0x0021 | 0x003F | 0x0589 | 0x061F
        | 0x06D4 | 0x0964 | 0x0965 | 0x104A | 0x104B | 0x1362 | 0x1367 | 0x1368
        | 0x17D4 | 0x17D5 | 0x203C | 0x203D | 0x2047 | 0x2048 | 0x2049 | 0x3002
        | 0xA9C8 | 0xA9C9 | 0xFE12 | 0xFE15 | 0xFE16 | 0xFE56 | 0xFE57 | 0xFF01
        | 0xFF1F | 0xFF61)
}

/// Partition at first/last delimiter code point
/// (`BLI_str_partition_utf8` / `_rpartition_` / `_ex_`):
/// returns (prefix_len, sep_len, suffix_start).
pub fn bli_str_partition_ex_utf8(
    s: &[u8],
    delim: &[u32],
    from_right: bool,
) -> (usize, usize, usize) {
    let mut pos = 0;
    let mut found = None;
    while pos < s.len() {
        let (cp, n) = decode(s, pos).unwrap_or((BLI_UTF8_ERR, 1));
        if delim.contains(&cp) {
            found = Some((pos, n));
            if !from_right {
                break;
            }
        }
        pos += n;
    }
    match found {
        Some((start, n)) => (start, n, start + n),
        None => (s.len(), 0, s.len()),
    }
}
pub fn bli_str_partition_utf8(s: &[u8], delim: &[u32]) -> (usize, usize, usize) {
    bli_str_partition_ex_utf8(s, delim, false)
}
pub fn bli_str_rpartition_utf8(s: &[u8], delim: &[u32]) -> (usize, usize, usize) {
    bli_str_partition_ex_utf8(s, delim, true)
}

/// `BLI_str_utf8_truncate_at_size`: if the buffer holds no NUL,
/// truncate the last partial code point; true when truncated.
pub fn bli_str_utf8_truncate_at_size(s: &mut [u8]) -> bool {
    if s.contains(&0) {
        return false;
    }
    let mut pos = 0;
    let mut last_good = 0;
    while pos < s.len() {
        match decode(s, pos) {
            Some((_, n)) => {
                pos += n;
                last_good = pos;
            }
            None => break,
        }
    }
    if last_good < s.len() {
        s[last_good] = 0;
        true
    } else {
        false
    }
}

/// Offset <-> index/column mapping family.
pub fn bli_str_utf8_offset_to_index(s: &[u8], offset_target: i32) -> i32 {
    let mut pos = 0usize;
    let mut index = 0i32;
    while pos < s.len() && (pos as i32) < offset_target {
        pos += bli_str_utf8_size_safe(&s[pos..]) as usize;
        index += 1;
    }
    index
}
pub fn bli_str_utf8_offset_from_index(s: &[u8], index_target: i32) -> i32 {
    let mut pos = 0usize;
    let mut index = 0i32;
    while pos < s.len() && index < index_target {
        pos += bli_str_utf8_size_safe(&s[pos..]) as usize;
        index += 1;
    }
    pos as i32
}
fn column_at(s: &[u8], offset_target: i32, tab_width: i32) -> i32 {
    let mut pos = 0usize;
    let mut column = 0i32;
    while pos < s.len() && (pos as i32) < offset_target {
        if s[pos] == b'\t' && tab_width > 0 {
            column += tab_width - (column % tab_width);
            pos += 1;
        } else {
            column += bli_str_utf8_char_width_safe(&s[pos..]);
            pos += bli_str_utf8_size_safe(&s[pos..]) as usize;
        }
    }
    column
}
fn offset_at_column(s: &[u8], column_target: i32, tab_width: i32) -> i32 {
    let mut pos = 0usize;
    let mut column = 0i32;
    while pos < s.len() && column < column_target {
        if s[pos] == b'\t' && tab_width > 0 {
            column += tab_width - (column % tab_width);
            pos += 1;
        } else {
            column += bli_str_utf8_char_width_safe(&s[pos..]);
            pos += bli_str_utf8_size_safe(&s[pos..]) as usize;
        }
    }
    pos as i32
}
pub fn bli_str_utf8_offset_to_column(s: &[u8], offset_target: i32) -> i32 {
    column_at(s, offset_target, 0)
}
pub fn bli_str_utf8_offset_from_column(s: &[u8], column_target: i32) -> i32 {
    offset_at_column(s, column_target, 0)
}
pub fn bli_str_utf8_offset_to_column_with_tabs(
    s: &[u8],
    offset_target: i32,
    tab_width: i32,
) -> i32 {
    column_at(s, offset_target, tab_width)
}
pub fn bli_str_utf8_offset_from_column_with_tabs(
    s: &[u8],
    column_target: i32,
    tab_width: i32,
) -> i32 {
    offset_at_column(s, column_target, tab_width)
}
/// `BLI_str_utf8_column_count`.
pub fn bli_str_utf8_column_count(s: &[u8]) -> i32 {
    column_at(s, s.len() as i32, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn utf8_basics() {
        let s = "héllo".as_bytes();
        assert_eq!(bli_strlen_utf8(s), 5);
        assert_eq!(bli_str_utf8_invalid_byte(s), -1);
        assert_eq!(bli_str_utf8_invalid_byte(&[b'a', 0xFF]), 1);
        let mut dst = [0u8; 4];
        assert_eq!(bli_strncpy_utf8_rlen(&mut dst, s), 3);
        assert_eq!(bli_wcwidth_or_error('a' as u32), 1);
        assert_eq!(bli_wcwidth_or_error(0x4E2D), 2);
        assert_eq!(bli_wcwidth_or_error(0x0301), 0);
        assert_eq!(bli_str_utf8_offset_to_index(s, 3), 2);
        assert_eq!(bli_str_utf8_offset_from_index(s, 2), 3);
        assert_eq!(bli_str_partition_utf8(b"a.b.c", &['.' as u32]), (1, 1, 2));
        assert_eq!(bli_str_rpartition_utf8(b"a.b.c", &['.' as u32]), (3, 1, 4));
    }
}
