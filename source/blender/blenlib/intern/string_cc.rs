// Rust conversion of upstream Blender file
// `source/blender/blenlib/intern/string.cc`.
//
// Upstream commit: 7d892b4e. Original names in doc comments. Owned
// `String` replaces malloc'd `char*`; fixed buffers are `&mut [u8]`,
// NUL-terminated and truncated exactly as upstream. Case-insensitive
// comparisons fold ASCII only (upstream `tolower` in the "C" locale).
//
// Omission (why `written-partial`): the printf family (`BLI_vsnprintf`,
// `BLI_snprintf`, `BLI_sprintfN`, `va_list` forms) does not interpret C
// format strings — Rust callers format with `format!` and pass the result
// to `snprintf`/`snprintf_rlen`/`sprintf_n_with_buffer` here, which keep
// the upstream truncation/return-value semantics.

use std::cmp::Ordering;
use std::ops::Range;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/string.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1416;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// Upstream `BLI_strnlen(str, maxlen)`.
pub fn strnlen(s: &[u8], maxlen: usize) -> usize {
    let n = s.len().min(maxlen);
    s[..n].iter().position(|&c| c == 0).unwrap_or(n)
}
fn cstr(s: &[u8]) -> &[u8] {
    &s[..strnlen(s, s.len())]
}
fn write_cstr(dst: &mut [u8], src: &[u8]) -> usize {
    if dst.is_empty() {
        return 0;
    }
    let n = cstr(src).len().min(dst.len() - 1);
    dst[..n].copy_from_slice(&src[..n]);
    dst[n] = 0;
    n
}

/// Upstream `BLI_strdupn(str, len)`.
pub fn strdupn(s: &str, len: usize) -> String {
    s[..len.min(s.len())].to_string()
}
/// Upstream `BLI_strdup`.
pub fn strdup(s: &str) -> String {
    s.to_string()
}
/// Upstream `BLI_strdup_null`.
pub fn strdup_null(s: Option<&str>) -> Option<String> {
    s.map(str::to_string)
}
/// Upstream `BLI_strdupcat`.
pub fn strdupcat(a: &str, b: &str) -> String {
    format!("{a}{b}")
}
/// Upstream `BLI_strncpy(dst, src, dst_maxncpy)`; buffer length is the cap.
pub fn strncpy(dst: &mut [u8], src: &[u8]) {
    write_cstr(dst, src);
}
/// Upstream `BLI_strncpy_rlen`: returns bytes copied excl. terminator.
pub fn strncpy_rlen(dst: &mut [u8], src: &[u8]) -> usize {
    write_cstr(dst, src)
}
/// Upstream `BLI_strncpy_ensure_pad(dst, src, pad)`: copy ensuring `pad`
/// on both sides (empty source stays empty), truncating to fit.
pub fn strncpy_ensure_pad(dst: &mut [u8], src: &[u8], pad: u8) {
    if dst.is_empty() {
        return;
    }
    let src = cstr(src);
    if src.is_empty() {
        dst[0] = 0;
        return;
    }
    let mut out: Vec<u8> = Vec::new();
    if src[0] != pad {
        out.push(pad);
    }
    out.extend_from_slice(src);
    if *out.last().unwrap() != pad {
        out.push(pad);
    }
    // Upstream reserves room for the trailing pad when truncating.
    if out.len() > dst.len() - 1 {
        out.truncate(dst.len() - 1);
        if !out.is_empty() && *out.last().unwrap() != pad {
            let last = out.len() - 1;
            out[last] = pad;
        }
    }
    write_cstr(dst, &out);
}
/// Upstream `BLI_strncat(dst, src)`: append within the fixed buffer.
pub fn strncat(dst: &mut [u8], src: &[u8]) {
    let len = strnlen(dst, dst.len());
    if len < dst.len() {
        write_cstr(&mut dst[len..], src);
    }
}

/// Upstream `BLI_snprintf`/`BLI_vsnprintf` return semantics for an
/// already-formatted string: writes truncated+NUL-terminated, returns the
/// length that would have been written (excluding terminator).
pub fn snprintf(dst: &mut [u8], formatted: &str) -> usize {
    write_cstr(dst, formatted.as_bytes());
    formatted.len()
}
/// Upstream `BLI_snprintf_rlen`/`BLI_vsnprintf_rlen`: returns bytes written.
pub fn snprintf_rlen(dst: &mut [u8], formatted: &str) -> usize {
    write_cstr(dst, formatted.as_bytes())
}
/// Upstream `BLI_sprintfN_with_buffer`/`BLI_vsprintfN_with_buffer`: use the
/// fixed buffer when the formatted text fits, else allocate. Returns
/// `(text, result_len)`; `text` is `None` when it was left in `fixed_buf`.
pub fn sprintf_n_with_buffer(fixed_buf: &mut [u8], formatted: &str) -> (Option<String>, usize) {
    if formatted.len() < fixed_buf.len() {
        write_cstr(fixed_buf, formatted.as_bytes());
        (None, formatted.len())
    } else {
        (Some(formatted.to_string()), formatted.len())
    }
}
/// Upstream `BLI_sprintfN`/`BLI_vsprintfN` for an already-formatted string.
pub fn sprintf_n(formatted: &str) -> String {
    formatted.to_string()
}

/// Escape one byte as upstream `BLI_str_escape` does; `None` = literal.
fn escape_pair(c: u8) -> Option<u8> {
    Some(match c {
        b'\\' => b'\\',
        b'"' => b'"',
        b'\t' => b't',
        b'\n' => b'n',
        b'\r' => b'r',
        0x07 => b'a',
        0x08 => b'b',
        0x0C => b'f',
        _ => return None,
    })
}
/// Upstream `BLI_str_escape(dst, src)`: returns bytes written. An escape
/// that would not fit whole is dropped with the rest of the string.
pub fn str_escape_into(dst: &mut [u8], src: &[u8]) -> usize {
    if dst.is_empty() {
        return 0;
    }
    let max = dst.len() - 1;
    let mut out: Vec<u8> = Vec::new();
    for &c in cstr(src) {
        match escape_pair(c) {
            Some(e) => {
                if out.len() + 2 > max {
                    break;
                }
                out.push(b'\\');
                out.push(e);
            }
            None => {
                if out.len() + 1 > max {
                    break;
                }
                out.push(c);
            }
        }
    }
    let n = out.len();
    dst[..n].copy_from_slice(&out);
    dst[n] = 0;
    n
}
/// Upstream `BLI_str_escape(StringRef) -> std::string`.
pub fn str_escape(src: &str) -> String {
    let mut buf = vec![0u8; src.len() * 2 + 1];
    let n = str_escape_into(&mut buf, src.as_bytes());
    String::from_utf8_lossy(&buf[..n]).into_owned()
}
/// Upstream `str_unescape_pair`.
fn unescape_pair(c_next: u8) -> Option<u8> {
    Some(match c_next {
        b'"' => b'"',
        b'\\' => b'\\',
        b't' => b'\t',
        b'n' => b'\n',
        b'r' => b'\r',
        b'a' => 0x07,
        b'b' => 0x08,
        b'f' => 0x0C,
        _ => return None,
    })
}
/// Upstream `BLI_str_unescape_ex(dst, src, src_len, r_is_complete)`:
/// unknown escapes keep the backslash. Returns `(len, is_complete)`.
pub fn str_unescape_ex(dst: &mut [u8], src: &[u8]) -> (usize, bool) {
    if dst.is_empty() {
        return (0, false);
    }
    let max = dst.len() - 1;
    let src = cstr(src);
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    let mut complete = true;
    while i < src.len() {
        if out.len() == max {
            complete = false;
            break;
        }
        let mut c = src[i];
        if c == b'\\' && i + 1 < src.len() {
            if let Some(u) = unescape_pair(src[i + 1]) {
                c = u;
                i += 1;
            }
        }
        out.push(c);
        i += 1;
    }
    let n = out.len();
    dst[..n].copy_from_slice(&out);
    dst[n] = 0;
    (n, complete)
}
/// Upstream `BLI_str_unescape(dst, src, src_len)` (dst at least src-sized).
pub fn str_unescape(src: &str) -> String {
    let mut buf = vec![0u8; src.len() + 1];
    let (n, _) = str_unescape_ex(&mut buf, src.as_bytes());
    String::from_utf8_lossy(&buf[..n]).into_owned()
}
/// Upstream `BLI_str_escape_find_quote`: index of the first unescaped `"`.
pub fn str_escape_find_quote(s: &str) -> Option<usize> {
    let mut escape = false;
    for (i, &c) in s.as_bytes().iter().enumerate() {
        if c == b'"' && !escape {
            return Some(i);
        }
        escape = !escape && c == b'\\';
    }
    None
}
/// Upstream `BLI_str_quoted_substr_range(str, prefix, r_start, r_end)`:
/// range inside the quotes following `prefix`, e.g. `pose["apples"]`.
pub fn str_quoted_substr_range(s: &str, prefix: &str) -> Option<Range<usize>> {
    if prefix.is_empty() || prefix.ends_with('"') {
        return None;
    }
    let start = s.find(prefix)? + prefix.len();
    if s.as_bytes().get(start) != Some(&b'"') {
        return None;
    }
    let inner = start + 1;
    let end = inner + str_escape_find_quote(&s[inner..])?;
    Some(inner..end)
}
/// Upstream `BLI_str_quoted_substrN` (disabled upstream with `#if 0`, kept
/// here as the owned form) and `BLI_str_quoted_substr` (buffer form below).
pub fn str_quoted_substr_n(s: &str, prefix: &str) -> Option<String> {
    let range = str_quoted_substr_range(s, prefix)?;
    Some(str_unescape(&s[range]))
}
/// Upstream `BLI_str_quoted_substr(str, prefix, result)`: false (and empty
/// result) when not found or the result does not fit.
pub fn str_quoted_substr(s: &str, prefix: &str, result: &mut [u8]) -> bool {
    let Some(range) = str_quoted_substr_range(s, prefix) else {
        return false;
    };
    let (_, complete) = str_unescape_ex(result, s[range].as_bytes());
    if !complete && !result.is_empty() {
        result[0] = 0;
    }
    complete
}

/// Upstream `BLI_strcasecmp`: ASCII case-insensitive, -1/0/1.
pub fn strcasecmp(a: &str, b: &str) -> i32 {
    cmp_i32(a.to_ascii_lowercase().as_bytes(), b.to_ascii_lowercase().as_bytes())
}
/// Upstream `BLI_strncasecmp(a, b, len)`.
pub fn strncasecmp(a: &str, b: &str, len: usize) -> i32 {
    let a = &a.as_bytes()[..len.min(a.len())];
    let b = &b.as_bytes()[..len.min(b.len())];
    cmp_i32(&a.to_ascii_lowercase(), &b.to_ascii_lowercase())
}
fn cmp_i32(a: &[u8], b: &[u8]) -> i32 {
    match a.cmp(b) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}
/// Upstream `BLI_strcaseeq`.
pub fn strcaseeq(a: &str, b: &str) -> bool {
    strcasecmp(a, b) == 0
}
/// Upstream `BLI_strcasestr`: first case-insensitive match index.
pub fn strcasestr(s: &str, find: &str) -> Option<usize> {
    strncasestr(s, find, find.len())
}
/// Upstream `BLI_strncasestr(s, find, len)`: match the first `len` bytes of
/// `find` case-insensitively.
pub fn strncasestr(s: &str, find: &str, len: usize) -> Option<usize> {
    let needle = &find.as_bytes()[..len.min(find.len())];
    if needle.is_empty() {
        return Some(0);
    }
    let hay = s.as_bytes();
    if needle.len() > hay.len() {
        return None;
    }
    hay.windows(needle.len())
        .position(|w| w.eq_ignore_ascii_case(needle))
}
/// Upstream `BLI_string_max_possible_word_count`.
pub fn string_max_possible_word_count(str_len: i32) -> i32 {
    str_len / 2 + 1
}
/// Upstream `BLI_string_has_word_prefix`: case-insensitive match of the
/// needle at a word start (string start, after space or punctuation).
pub fn string_has_word_prefix(haystack: &str, needle: &str) -> bool {
    let mut offset = 0;
    while let Some(rel) = strncasestr(&haystack[offset..], needle, needle.len()) {
        let m = offset + rel;
        if m == 0 || haystack.as_bytes()[m - 1] == b' ' || haystack.as_bytes()[m - 1].is_ascii_punctuation() {
            return true;
        }
        offset = m + 1;
        if offset > haystack.len() {
            break;
        }
    }
    false
}
/// Upstream `BLI_string_all_words_matched(name, str, words)`: every
/// `[index, len]` word of `str` prefix-matches a word in `name`.
pub fn string_all_words_matched(name: &str, s: &str, words: &[(usize, usize)]) -> bool {
    words
        .iter()
        .all(|&(index, len)| string_has_word_prefix(name, &s[index..index + len]))
}

/// Upstream `left_number_strcmp` helper for natural comparison.
fn left_number_strcmp(s1: &[u8], s2: &[u8], tiebreaker: &mut i32) -> i32 {
    let zeros1 = s1.iter().take_while(|&&c| c == b'0').count();
    let zeros2 = s2.iter().take_while(|&&c| c == b'0').count();
    let p1 = &s1[zeros1..];
    let p2 = &s2[zeros2..];
    let mut numdigit = 0;
    loop {
        let d1 = p1.get(numdigit).is_some_and(|c| c.is_ascii_digit());
        let d2 = p2.get(numdigit).is_some_and(|c| c.is_ascii_digit());
        if d1 && d2 {
            numdigit += 1;
            continue;
        }
        if d1 {
            return 1;
        }
        if d2 {
            return -1;
        }
        break;
    }
    if numdigit > 0 {
        let compare = cmp_i32(&p1[..numdigit], &p2[..numdigit]);
        if compare != 0 {
            return compare;
        }
    }
    if *tiebreaker == 0 {
        if zeros1 > zeros2 {
            *tiebreaker = 1;
        } else if zeros1 < zeros2 {
            *tiebreaker = -1;
        }
    }
    0
}
/// Upstream `BLI_strcasecmp_natural`: case-insensitive natural sort order
/// (embedded numbers compared numerically, `.` sorts before other chars,
/// leading zeros and finally case break ties).
pub fn strcasecmp_natural(s1: &str, s2: &str) -> i32 {
    let (a, b) = (s1.as_bytes(), s2.as_bytes());
    let (mut d1, mut d2) = (0usize, 0usize);
    let mut tiebreaker = 0;
    loop {
        if a.get(d1).is_some_and(|c| c.is_ascii_digit())
            && b.get(d2).is_some_and(|c| c.is_ascii_digit())
        {
            let numcompare = left_number_strcmp(&a[d1..], &b[d2..], &mut tiebreaker);
            if numcompare != 0 {
                return numcompare;
            }
            while a.get(d1).is_some_and(|c| c.is_ascii_digit()) {
                d1 += 1;
            }
            while b.get(d2).is_some_and(|c| c.is_ascii_digit()) {
                d2 += 1;
            }
        }
        if d1 >= a.len() || d2 >= b.len() {
            break;
        }
        let c1 = a[d1].to_ascii_lowercase();
        let c2 = b[d2].to_ascii_lowercase();
        if c1 != c2 {
            if c1 == b'.' {
                return -1;
            }
            if c2 == b'.' {
                return 1;
            }
            return cmp_i32(&[c1], &[c2]);
        }
        d1 += 1;
        d2 += 1;
    }
    if tiebreaker != 0 {
        return tiebreaker;
    }
    cmp_i32(a, b)
}
/// Upstream `BLI_strcmp_ignore_pad`: compare ignoring leading/trailing pad.
pub fn strcmp_ignore_pad(str1: &str, str2: &str, pad: u8) -> i32 {
    fn trim<'a>(s: &'a str, pad: u8) -> &'a [u8] {
        let b = s.as_bytes();
        let start = b.iter().take_while(|&&c| c == pad).count();
        let end = b.len() - b.iter().rev().take_while(|&&c| c == pad).count();
        &b[start..end.max(start)]
    }
    cmp_i32(trim(str1, pad), trim(str2, pad))
}
/// Upstream `BLI_str_index_in_array_n` / `BLI_str_index_in_array`.
pub fn str_index_in_array(s: &str, array: &[&str]) -> i32 {
    array.iter().position(|&x| x == s).map_or(-1, |i| i as i32)
}
/// Upstream `BLI_str_startswith`.
pub fn str_startswith(s: &str, start: &str) -> bool {
    s.starts_with(start)
}
/// Upstream `BLI_strn_endswith(str, end, str_len)` / `BLI_str_endswith`.
pub fn strn_endswith(s: &str, end: &str, str_len: usize) -> bool {
    s[..str_len.min(s.len())].ends_with(end)
}
pub fn str_endswith(s: &str, end: &str) -> bool {
    s.ends_with(end)
}
/// Upstream `BLI_strchr_or_end`: index of `ch` or of the string end.
pub fn strchr_or_end(s: &str, ch: u8) -> usize {
    s.as_bytes().iter().position(|&c| c == ch).unwrap_or(s.len())
}
/// Upstream `BLI_tolower_ascii` / `BLI_toupper_ascii`.
pub fn tolower_ascii(c: u8) -> u8 {
    c.to_ascii_lowercase()
}
pub fn toupper_ascii(c: u8) -> u8 {
    c.to_ascii_uppercase()
}
/// Upstream `BLI_str_tolower_ascii(str, len)` / `BLI_str_toupper_ascii`.
pub fn str_tolower_ascii(s: &mut [u8], len: usize) {
    let n = len.min(s.len());
    for c in &mut s[..n] {
        if *c == 0 {
            break;
        }
        *c = tolower_ascii(*c);
    }
}
pub fn str_toupper_ascii(s: &mut [u8], len: usize) {
    let n = len.min(s.len());
    for c in &mut s[..n] {
        if *c == 0 {
            break;
        }
        *c = toupper_ascii(*c);
    }
}
/// Upstream `BLI_str_rstrip`: strip trailing whitespace in a C buffer.
pub fn str_rstrip(s: &mut [u8]) {
    let mut len = strnlen(s, s.len());
    while len > 0 && s[len - 1].is_ascii_whitespace() {
        len -= 1;
        s[len] = 0;
    }
}
/// Upstream `BLI_str_rstrip_float_zero(str, pad)`: replace trailing zeros
/// after the decimal point (keeping one decimal digit) with `pad`;
/// returns how many were replaced.
pub fn str_rstrip_float_zero(s: &mut [u8], pad: u8) -> i32 {
    let len = strnlen(s, s.len());
    let Some(dot) = s[..len].iter().position(|&c| c == b'.') else {
        return 0;
    };
    let mut totstrip = 0;
    let mut end = len as i64 - 1;
    // Upstream: end_p starts at last char, stops at first decimal place.
    while end > (dot + 1) as i64 && s[end as usize] == b'0' {
        s[end as usize] = pad;
        end -= 1;
        totstrip += 1;
    }
    totstrip
}
/// Upstream `BLI_str_rstrip_digits`: strip trailing digits, return count.
pub fn str_rstrip_digits(s: &mut [u8]) -> i32 {
    let mut len = strnlen(s, s.len());
    let mut totstrip = 0;
    while len > 0 && s[len - 1].is_ascii_digit() {
        len -= 1;
        s[len] = 0;
        totstrip += 1;
    }
    totstrip
}
/// Upstream `BLI_str_partition_ex` (+ `BLI_str_partition`/`_rpartition`):
/// split at the first (or last) occurrence of any delimiter char.
/// Returns `(prefix_len, sep_index, suffix_index)`; sep/suffix `None` when
/// no delimiter is found. `end` bounds the search.
pub fn str_partition_ex(
    s: &str,
    end: Option<usize>,
    delim: &[u8],
    from_right: bool,
) -> (usize, Option<usize>, Option<usize>) {
    let limit = end.unwrap_or(s.len()).min(s.len());
    let bytes = &s.as_bytes()[..limit];
    let sep = if from_right {
        bytes.iter().rposition(|c| delim.contains(c))
    } else {
        bytes.iter().position(|c| delim.contains(c))
    };
    match sep {
        Some(i) => (i, Some(i), Some(i + 1)),
        None => (limit, None, None),
    }
}
pub fn str_partition(s: &str, delim: &[u8]) -> (usize, Option<usize>, Option<usize>) {
    str_partition_ex(s, None, delim, false)
}
pub fn str_rpartition(s: &str, delim: &[u8]) -> (usize, Option<usize>, Option<usize>) {
    str_partition_ex(s, None, delim, true)
}
/// Upstream `BLI_string_find_split_words`: `[index, len]` of each
/// delimiter-separated word, at most `words_max` words.
pub fn string_find_split_words(s: &str, delim: u8, words_max: usize) -> Vec<(usize, usize)> {
    let bytes = s.as_bytes();
    let mut words = Vec::new();
    let mut i = 0;
    while i < bytes.len() && bytes[i] == delim {
        i += 1;
    }
    let mut charsearch = true;
    let mut start = 0;
    while i < bytes.len() && words.len() < words_max {
        if bytes[i] != delim && charsearch {
            start = i;
            charsearch = false;
        } else if bytes[i] == delim && !charsearch {
            words.push((start, i - start));
            charsearch = true;
        }
        i += 1;
    }
    if !charsearch && words.len() < words_max {
        words.push((start, i - start));
    }
    words
}
/// Upstream `BLI_string_elem_split_by_delim`: exact element match in a
/// delimiter-split haystack (empty needle matches an empty element).
pub fn string_elem_split_by_delim(haystack: &str, delim: char, needle: &str) -> bool {
    haystack.split(delim).any(|elem| elem == needle)
}

/// Upstream `BLI_str_format_int_grouped_ex`: insert `,` every 3 digits.
fn format_grouped(src: &str) -> String {
    let (sign, digits) = match src.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", src),
    };
    let mut out = String::from(sign);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}
/// Upstream `BLI_str_format_int_grouped`.
pub fn str_format_int_grouped(num: i32) -> String {
    format_grouped(&num.to_string())
}
/// Upstream `BLI_str_format_uint64_grouped`.
pub fn str_format_uint64_grouped(num: u64) -> String {
    format_grouped(&num.to_string())
}
/// Upstream `BLI_str_format_int64_grouped`.
pub fn str_format_int64_grouped(num: i64) -> String {
    format_grouped(&num.to_string())
}
/// Upstream `BLI_str_format_byte_unit(dst, bytes, base_10)`: e.g.
/// `"1.5 MB"`; decimal places grow with the unit (none for KB/KiB) and
/// rounding may carry into the next unit.
pub fn str_format_byte_unit(bytes: i64, base_10: bool) -> String {
    let bytes_abs = bytes.unsigned_abs();
    let base: u64 = if base_10 { 1000 } else { 1024 };
    let units: [&str; 6] = if base_10 {
        ["B", "KB", "MB", "GB", "TB", "PB"]
    } else {
        ["B", "KiB", "MiB", "GiB", "TiB", "PiB"]
    };
    let mut divisor: u64 = 1;
    let mut number = bytes_abs;
    let mut fraction: u64 = 0;
    let mut order = 0usize;
    let mut decimal_places = 0usize;
    let mut scale: u64 = 1;
    while number >= base && order + 1 < units.len() {
        divisor *= base;
        decimal_places = order;
        order += 1;
        number = bytes_abs / divisor;
        fraction = ((bytes_abs % divisor) * scale + divisor / 2) / divisor;
        if fraction == scale {
            number += 1;
            fraction = 0;
        }
        scale *= 10;
    }
    while decimal_places > 1 && fraction % 10 == 0 {
        fraction /= 10;
        decimal_places -= 1;
    }
    let sign = if bytes < 0 { "-" } else { "" };
    if decimal_places == 0 {
        format!("{sign}{number} {}", units[order])
    } else {
        format!(
            "{sign}{number}.{fraction:0width$} {}",
            units[order],
            width = decimal_places
        )
    }
}
/// Upstream `str_format_unit_compact_impl`.
fn format_unit_compact(sign: &str, number_abs: u64, base: u64, units: &[&str]) -> String {
    let mut number = number_abs;
    let mut order = 0usize;
    while number >= 1000 && order + 1 < units.len() {
        number /= base;
        order += 1;
    }
    let add_dot = order > 0 && number >= 100 && order + 1 < units.len();
    if add_dot {
        number /= 100;
        order += 1;
    } else if order > 0 {
        number = number.max(1);
    }
    format!("{sign}{}{number}{}", if add_dot { "." } else { "" }, units[order])
}
/// Upstream `BLI_str_format_byte_unit_compact`: max 4 chars, e.g. `".1G"`;
/// sign is not shown upstream.
pub fn str_format_byte_unit_compact(bytes: i64, base_10: bool) -> String {
    format_unit_compact(
        "",
        bytes.unsigned_abs(),
        if base_10 { 1000 } else { 1024 },
        &["B", "K", "M", "G", "T", "P", "E"],
    )
}
/// Upstream `BLI_str_format_decimal_unit`: e.g. `"15.6M"`, `"100K"`.
pub fn str_format_decimal_unit(number_to_format: i32) -> String {
    let number_abs = (number_to_format as i64).unsigned_abs();
    let units = ["", "K", "M", "B"];
    let mut divisor: u64 = 1;
    let mut number = number_abs;
    let mut order = 0usize;
    while number >= 1000 && order + 1 < units.len() {
        divisor *= 1000;
        order += 1;
        number = (number_abs + divisor / 2) / divisor;
    }
    let mut fraction = 0u64;
    let mut decimal_places = 0usize;
    if order > 0 {
        let tenths = (number_abs * 10 + divisor / 2) / divisor;
        if tenths < 1000 {
            number = tenths / 10;
            fraction = tenths % 10;
            decimal_places = 1;
        }
    }
    let sign = if number_to_format < 0 { "-" } else { "" };
    if decimal_places == 0 {
        format!("{sign}{number}{}", units[order])
    } else {
        format!("{sign}{number}.{fraction}{}", units[order])
    }
}
/// Upstream `BLI_str_format_integer_unit`: e.g. `"15B"`, `"-3K"`.
pub fn str_format_integer_unit(number_to_format: i32) -> String {
    format_unit_compact(
        if number_to_format < 0 { "-" } else { "" },
        (number_to_format as i64).unsigned_abs(),
        1000,
        &["", "K", "M", "B"],
    )
}
/// Upstream `BLI_string_debug_size_after_nil` (`WITH_STRSIZE_DEBUG` only
/// upstream): fill after the terminator with `0xff`.
pub fn string_debug_size_after_nil(s: &mut [u8]) {
    let tail = (strnlen(s, s.len()) + 2).min(s.len());
    s[tail..].fill(0xff);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copy_and_pad() {
        assert_eq!(strdupcat("ab", "cd"), "abcd");
        assert_eq!(strdup_null(None), None);
        let mut buf = [0u8; 8];
        strncpy_ensure_pad(&mut buf, b"abc", b'*');
        assert_eq!(&buf[..6], b"*abc*\0");
        strncpy_ensure_pad(&mut buf, b"*abc*", b'*');
        assert_eq!(&buf[..6], b"*abc*\0");
        strncpy_ensure_pad(&mut buf, b"", b'*');
        assert_eq!(buf[0], 0);
        let mut buf = [0u8; 8];
        strncpy(&mut buf, b"ab");
        strncat(&mut buf, b"cdefghij");
        assert_eq!(&buf, b"abcdefg\0");
    }
    #[test]
    fn escape_roundtrip() {
        assert_eq!(str_escape("a\"b\\c\td\ne"), "a\\\"b\\\\c\\td\\ne");
        assert_eq!(str_unescape("a\\\"b\\\\c\\td\\ne"), "a\"b\\c\td\ne");
        assert_eq!(str_unescape("a\\qb"), "a\\qb"); // unknown escape kept
        assert_eq!(str_quoted_substr_n("pose[\"apples\"]", "pose[").unwrap(), "apples");
        assert_eq!(str_quoted_substr_n("pose[\"a\\\"b\"]", "pose[").unwrap(), "a\"b");
        assert!(str_quoted_substr_n("pose[apples]", "pose[").is_none());
    }
    #[test]
    fn compare_family() {
        assert!(strcaseeq("AbC", "aBc"));
        assert_eq!(strcasestr("Hello World", "world"), Some(6));
        assert_eq!(strcasecmp_natural("file2", "file10"), -1);
        assert_eq!(strcasecmp_natural("file10", "file2"), 1);
        assert_eq!(strcasecmp_natural("a01", "a1"), 1); // leading-zero tiebreak
        assert_eq!(strcasecmp_natural("foo.bar", "foo 1.bar"), -1);
        assert_eq!(strcmp_ignore_pad("  abc  ", "abc", b' '), 0);
        assert!(string_has_word_prefix("the Cube object", "cub"));
        assert!(!string_has_word_prefix("theCube", "cub"));
        assert_eq!(str_index_in_array("b", &["a", "b"]), 1);
        assert!(str_endswith("file.blend", ".blend"));
    }
    #[test]
    fn strip_partition_words() {
        let mut buf = *b"abc123\0\0";
        assert_eq!(str_rstrip_digits(&mut buf), 3);
        assert_eq!(&buf[..4], b"abc\0");
        let mut buf = *b"1.500\0";
        assert_eq!(str_rstrip_float_zero(&mut buf, b' '), 2);
        assert_eq!(&buf, b"1.5  \0");
        assert_eq!(str_partition("a/b/c", b"/"), (1, Some(1), Some(2)));
        assert_eq!(str_rpartition("a/b/c", b"/"), (3, Some(3), Some(4)));
        assert_eq!(str_partition("abc", b"/"), (3, None, None));
        assert_eq!(string_find_split_words("  one two  three", b' ', 8), vec![(2, 3), (6, 3), (11, 5)]);
        assert!(string_elem_split_by_delim("a,,b", ',', ""));
        assert!(string_elem_split_by_delim("a,b", ',', "b"));
        assert!(!string_elem_split_by_delim("a,b", ',', "c"));
    }
    #[test]
    fn numeric_format() {
        assert_eq!(str_format_int_grouped(1234567), "1,234,567");
        assert_eq!(str_format_int64_grouped(-1234), "-1,234");
        assert_eq!(str_format_uint64_grouped(0), "0");
        assert_eq!(str_format_byte_unit(512, false), "512 B");
        // Decimal places grow with the unit: KiB/KB have none, MB one.
        assert_eq!(str_format_byte_unit(1536, false), "2 KiB");
        assert_eq!(str_format_byte_unit(1_500_000, true), "1.5 MB");
        assert_eq!(str_format_byte_unit(1000, true), "1 KB");
        assert_eq!(str_format_byte_unit_compact(100, false), "100B");
        assert_eq!(str_format_decimal_unit(999), "999");
        assert_eq!(str_format_decimal_unit(15600), "15.6K");
        assert_eq!(str_format_integer_unit(-3000), "-3K");
    }
}
