//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_string_test.cc`.
//!
//! Upstream commit: 7d892b4e. Status: written.
//! Self-contained: module wiring is absent, so a minimal local subject
//! implementation sufficient for these tests lives below, clearly marked.
//! Every gtest case from the original is ported as a Rust #[test] with the
//! same inputs and assertions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_string_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1601;

/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---------------------------------------------------------------------------
// Minimal local subject implementation (test support only).
// Byte-oriented, mirroring the C string semantics of the originals: fixed
// size buffers including the terminator, truncation at buffer bounds.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod subject {
    pub const FORMAT_INT32_GROUPED_SIZE: usize = 15;
    pub const FORMAT_UINT64_GROUPED_SIZE: usize = 27;
    pub const FORMAT_INT64_BYTE_UNIT_SIZE: usize = 15;
    pub const FORMAT_INT64_BYTE_UNIT_COMPACT_SIZE: usize = 5;
    pub const FORMAT_INT32_DECIMAL_UNIT_SIZE: usize = 7;
    pub const FORMAT_INT32_INTEGER_UNIT_SIZE: usize = 5;

    pub fn cstr(buf: &[u8]) -> &[u8] {
        let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
        &buf[..end]
    }

    pub fn strnlen(s: &[u8], maxlen: usize) -> usize {
        let mut len = 0;
        while len < maxlen && len < s.len() && s[len] != 0 {
            len += 1;
        }
        len
    }

    pub fn strncpy(dst: &mut [u8], src: &[u8]) {
        let n = strnlen(src, dst.len() - 1);
        dst[..n].copy_from_slice(&src[..n]);
        dst[n] = 0;
    }

    pub fn strncat(dst: &mut [u8], src: &[u8]) {
        let len = strnlen(dst, dst.len());
        if len < dst.len() {
            let (head, tail) = dst.split_at_mut(len);
            let _ = head;
            strncpy(tail, src);
        }
    }

    pub fn strncpy_ensure_pad(dst: &mut [u8], src: &[u8], pad: u8) {
        let mut dst_maxncpy = dst.len();
        if src.first().copied().unwrap_or(0) == 0 {
            dst[0] = 0;
            return;
        }
        let mut idx = 0usize;
        dst_maxncpy -= 1;
        if dst_maxncpy != 0 && src[idx] != pad {
            dst[idx] = pad;
            idx += 1;
            dst_maxncpy -= 1;
        }
        let mut srclen = strnlen(src, dst_maxncpy);
        if srclen != 0 && srclen == dst_maxncpy && src[srclen - 1] != pad {
            srclen -= 1;
        }
        dst[idx..idx + srclen].copy_from_slice(&src[..srclen]);
        idx += srclen;
        if idx != 0 && dst[idx - 1] != pad {
            dst[idx] = pad;
            idx += 1;
        }
        dst[idx] = 0;
    }

    pub fn string_replace_range(string: &mut [u8], src_beg: i64, src_end: i64, dst: &[u8]) -> usize {
        let size = string.len() as i64;
        let mut string_len = cstr(string).len() as i64;
        let src_len = src_end - src_beg;
        let mut dst_len = cstr(dst).len() as i64;
        if src_len < dst_len {
            if size <= src_beg + dst_len {
                dst_len = (size - src_beg) - 1;
                string_len = src_end;
                string[string_len as usize] = 0;
            }
            let ofs = dst_len - src_len;
            if string_len + ofs >= size {
                string_len = (size - ofs) - 1;
                string[string_len as usize] = 0;
            }
            let count = (string_len - src_end + 1) as usize;
            string.copy_within(src_end as usize..src_end as usize + count, (src_end + ofs) as usize);
            string_len += ofs;
        } else if src_len > dst_len {
            let ofs = src_len - dst_len;
            let count = (string_len - src_end + 1) as usize;
            string.copy_within(src_end as usize..src_end as usize + count, (src_end - ofs) as usize);
            string_len -= ofs;
        }
        if dst_len > 0 {
            string[src_beg as usize..(src_beg + dst_len) as usize]
                .copy_from_slice(&dst[..dst_len as usize]);
        }
        string_len as usize
    }

    /// Returns (prefix length, separator index, suffix index).
    pub fn str_partition_ex(
        s: &[u8],
        end: Option<usize>,
        delim: &[u8],
        from_right: bool,
    ) -> (usize, Option<usize>, Option<usize>) {
        let mut sep: Option<usize> = None;
        for &d in delim.iter().take_while(|&&d| d != 0) {
            let tmp: Option<usize> = match end {
                Some(end) => {
                    if from_right {
                        (0..end).rev().find(|&i| s[i] == d)
                    } else {
                        s.iter().position(|&b| b == d).filter(|&i| i < end)
                    }
                }
                None => {
                    if from_right {
                        cstr(s).iter().rposition(|&b| b == d)
                    } else {
                        cstr(s).iter().position(|&b| b == d)
                    }
                }
            };
            if let Some(tmp) = tmp {
                let better = if from_right {
                    sep.map_or(true, |cur| cur < tmp)
                } else {
                    sep.map_or(true, |cur| cur > tmp)
                };
                if better {
                    sep = Some(tmp);
                }
            }
        }
        match sep {
            Some(sep) => (sep, Some(sep), Some(sep + 1)),
            None => (end.unwrap_or_else(|| cstr(s).len()), None, None),
        }
    }

    pub fn str_partition(s: &[u8], delim: &[u8]) -> (usize, Option<usize>, Option<usize>) {
        str_partition_ex(s, None, delim, false)
    }

    pub fn str_rpartition(s: &[u8], delim: &[u8]) -> (usize, Option<usize>, Option<usize>) {
        str_partition_ex(s, None, delim, true)
    }

    fn decode_utf8(s: &[u8], i: usize) -> (u32, usize) {
        let b = s[i];
        if b < 0x80 {
            (b as u32, 1)
        } else if b >> 5 == 0b110 {
            (((b as u32 & 0x1f) << 6) | (s[i + 1] as u32 & 0x3f), 2)
        } else if b >> 4 == 0b1110 {
            (
                ((b as u32 & 0x0f) << 12)
                    | ((s[i + 1] as u32 & 0x3f) << 6)
                    | (s[i + 2] as u32 & 0x3f),
                3,
            )
        } else {
            (
                ((b as u32 & 0x07) << 18)
                    | ((s[i + 1] as u32 & 0x3f) << 12)
                    | ((s[i + 2] as u32 & 0x3f) << 6)
                    | (s[i + 3] as u32 & 0x3f),
                4,
            )
        }
    }

    pub fn str_partition_ex_utf8(
        s: &[u8],
        end: Option<usize>,
        delim: &[u32],
        from_right: bool,
    ) -> (usize, Option<usize>, Option<usize>) {
        let str_len = end.unwrap_or_else(|| cstr(s).len());
        // Collect (byte index, code point, byte length) within the range.
        let mut chars = Vec::new();
        let mut i = 0;
        while i < str_len && s[i] != 0 {
            let (cp, n) = decode_utf8(s, i);
            chars.push((i, cp, n));
            i += n;
        }
        let found = if from_right {
            chars.iter().rev().find(|(_, cp, _)| delim.contains(cp))
        } else {
            chars.iter().find(|(_, cp, _)| delim.contains(cp))
        };
        match found {
            Some(&(idx, _, n)) => (idx, Some(idx), Some(idx + n)),
            None => (str_len, None, None),
        }
    }

    pub fn str_partition_utf8(s: &[u8], delim: &[u32]) -> (usize, Option<usize>, Option<usize>) {
        str_partition_ex_utf8(s, None, delim, false)
    }

    pub fn str_rpartition_utf8(s: &[u8], delim: &[u32]) -> (usize, Option<usize>, Option<usize>) {
        str_partition_ex_utf8(s, None, delim, true)
    }

    fn format_grouped(src: &str) -> String {
        let (sign, digits) = match src.strip_prefix('-') {
            Some(rest) => ("-", rest),
            None => ("", src),
        };
        let mut out = String::from(sign);
        for (i, ch) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i) % 3 == 0 {
                out.push(',');
            }
            out.push(ch);
        }
        out
    }

    pub fn str_format_int_grouped(num: i32) -> String {
        format_grouped(&num.to_string())
    }

    pub fn str_format_uint64_grouped(num: u64) -> String {
        format_grouped(&num.to_string())
    }

    fn abs_as_uint64(value: i64) -> u64 {
        if value < 0 {
            (value as i128).unsigned_abs() as u64
        } else {
            value as u64
        }
    }

    pub fn str_format_byte_unit(bytes: i64, base_10: bool) -> String {
        let bytes_abs = abs_as_uint64(bytes);
        let mut divisor: u64 = 1;
        let mut number = bytes_abs;
        let mut number_fraction: u64 = 0;
        let mut order = 0usize;
        let mut decimal_places_num = 0usize;
        let mut scale: u64 = 1;
        let base: u64 = if base_10 { 1000 } else { 1024 };
        let units_base_10 = ["B", "KB", "MB", "GB", "TB", "PB"];
        let units_base_2 = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
        let units_num = units_base_2.len();
        while number >= base && order + 1 < units_num {
            divisor *= base;
            decimal_places_num = order;
            order += 1;
            number = bytes_abs / divisor;
            number_fraction = (((bytes_abs % divisor) * scale) + (divisor / 2)) / divisor;
            if number_fraction == scale {
                number += 1;
                number_fraction = 0;
            }
            scale *= 10;
        }
        while decimal_places_num > 1 && number_fraction % 10 == 0 {
            number_fraction /= 10;
            decimal_places_num -= 1;
        }
        let sign = if bytes < 0 { "-" } else { "" };
        let unit = if base_10 { units_base_10[order] } else { units_base_2[order] };
        if decimal_places_num > 0 {
            format!(
                "{sign}{number}.{number_fraction:0width$} {unit}",
                width = decimal_places_num
            )
        } else {
            format!("{sign}{number} {unit}")
        }
    }

    fn str_format_unit_compact_impl(
        sign: &str,
        number_abs: u64,
        base: u64,
        units: &[&str],
    ) -> String {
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

    pub fn str_format_byte_unit_compact(bytes: i64, base_10: bool) -> String {
        let units = ["B", "K", "M", "G", "T", "P", "E"];
        str_format_unit_compact_impl(
            "",
            abs_as_uint64(bytes),
            if base_10 { 1000 } else { 1024 },
            &units,
        )
    }

    pub fn str_format_decimal_unit(number_to_format: i32) -> String {
        let number_abs = abs_as_uint64(number_to_format as i64);
        let mut divisor: u64 = 1;
        let mut number = number_abs;
        let mut order = 0usize;
        let base: u64 = 1000;
        let units = ["", "K", "M", "B"];
        while number >= base && order + 1 < units.len() {
            divisor *= base;
            order += 1;
            number = (number_abs + (divisor / 2)) / divisor;
        }
        let mut number_fraction: u64 = 0;
        let mut decimal_places_num = 0usize;
        if order > 0 {
            let tenths = ((number_abs * 10) + (divisor / 2)) / divisor;
            if tenths < 1000 {
                number = tenths / 10;
                number_fraction = tenths % 10;
                decimal_places_num = 1;
            }
        }
        let sign = if number_to_format < 0 { "-" } else { "" };
        if decimal_places_num > 0 {
            format!("{sign}{number}.{number_fraction}{}", units[order])
        } else {
            format!("{sign}{number}{}", units[order])
        }
    }

    pub fn str_format_integer_unit(number_to_format: i32) -> String {
        let units = ["", "K", "M", "B"];
        str_format_unit_compact_impl(
            if number_to_format < 0 { "-" } else { "" },
            abs_as_uint64(number_to_format as i64),
            1000,
            &units,
        )
    }

    pub fn string_join_array(result: &mut [u8], strings: &[&[u8]]) -> usize {
        let mut c = 0usize;
        let c_end = result.len() - 1;
        'outer: for s in strings {
            for &b in cstr(s) {
                if c >= c_end {
                    break 'outer;
                }
                result[c] = b;
                c += 1;
            }
        }
        result[c] = 0;
        c
    }

    pub fn string_join_array_by_sep_char(result: &mut [u8], sep: u8, strings: &[&[u8]]) -> usize {
        let mut c = 0usize;
        let c_end = result.len() - 1;
        'outer: for (i, s) in strings.iter().enumerate() {
            if i != 0 {
                if c >= c_end {
                    break;
                }
                result[c] = sep;
                c += 1;
            }
            for &b in cstr(s) {
                if c >= c_end {
                    break 'outer;
                }
                result[c] = b;
                c += 1;
            }
        }
        result[c] = 0;
        c
    }

    pub fn string_join_array_n(strings: &[&[u8]]) -> Vec<u8> {
        let mut out = Vec::new();
        for s in strings {
            out.extend_from_slice(cstr(s));
        }
        out
    }

    pub fn string_join_array_by_sep_char_n(sep: u8, strings: &[&[u8]]) -> Vec<u8> {
        let mut out = Vec::new();
        for (i, s) in strings.iter().enumerate() {
            if i != 0 {
                out.push(sep);
            }
            out.extend_from_slice(cstr(s));
        }
        out
    }

    /// Returns (start, length) word pairs.
    pub fn string_find_split_words(
        s: &[u8],
        str_maxlen: usize,
        delim: u8,
        words_max: usize,
    ) -> Vec<(i32, i32)> {
        let mut words: Vec<(i32, i32)> = Vec::new();
        let mut charsearch = true;
        let mut i = 0usize;
        while i < str_maxlen && i < s.len() && s[i] != 0 {
            if s[i] != delim {
                break;
            }
            i += 1;
        }
        let mut cur_start = 0i32;
        while i < str_maxlen && i < s.len() && s[i] != 0 && words.len() < words_max {
            if s[i] != delim && charsearch {
                cur_start = i as i32;
                charsearch = false;
            } else if s[i] == delim && !charsearch {
                words.push((cur_start, i as i32 - cur_start));
                charsearch = true;
            }
            i += 1;
        }
        if !charsearch {
            words.push((cur_start, i as i32 - cur_start));
        }
        words
    }

    pub fn string_elem_split_by_delim(haystack: &[u8], delim: u8, needle: &[u8]) -> bool {
        let hay = cstr(haystack);
        let needle = cstr(needle);
        let mut p = 0usize;
        loop {
            let p_next = hay[p..]
                .iter()
                .position(|&b| b == delim)
                .map(|off| p + off)
                .unwrap_or(hay.len());
            if p_next - p == needle.len() && &hay[p..p_next] == needle {
                return true;
            }
            if p_next == hay.len() {
                break;
            }
            p = p_next + 1;
        }
        false
    }

    fn tolower(b: u8) -> u8 {
        b.to_ascii_lowercase()
    }

    pub fn strncasecmp(s1: &[u8], s2: &[u8], len: usize) -> i32 {
        for i in 0..len {
            let c1 = tolower(s1.get(i).copied().unwrap_or(0));
            let c2 = tolower(s2.get(i).copied().unwrap_or(0));
            if c1 < c2 {
                return -1;
            }
            if c1 > c2 {
                return 1;
            }
            if c1 == 0 {
                break;
            }
        }
        0
    }

    pub fn strncasestr(s: &[u8], find: &[u8], len: usize) -> Option<usize> {
        let s = cstr(s);
        let first = find.first().copied().unwrap_or(0);
        if first == 0 {
            return Some(0);
        }
        let c = tolower(first);
        let mut idx = 0usize;
        loop {
            // Scan for the first character.
            let mut found = None;
            while idx < s.len() {
                let sc = tolower(s[idx]);
                idx += 1;
                if sc == c {
                    found = Some(idx - 1);
                    break;
                }
            }
            let start = found?;
            if len <= 1 {
                return Some(start);
            }
            if strncasecmp(&s[start + 1..], &find[1..], len - 1) == 0 {
                return Some(start);
            }
            idx = start + 1;
        }
    }

    pub fn string_max_possible_word_count(str_len: i32) -> i32 {
        (str_len / 2) + 1
    }

    pub fn string_is_decimal(s: &[u8]) -> bool {
        let s = cstr(s);
        if s.is_empty() {
            return false;
        }
        s.iter().all(|b| b.is_ascii_digit())
    }

    fn left_number_strcmp(s1: &[u8], s2: &[u8], tiebreaker: &mut i32) -> i32 {
        let mut p1 = 0usize;
        let mut p2 = 0usize;
        let mut numzero1 = 0i32;
        let mut numzero2 = 0i32;
        while s1.get(p1).copied().unwrap_or(0) == b'0' {
            numzero1 += 1;
            p1 += 1;
        }
        while s2.get(p2).copied().unwrap_or(0) == b'0' {
            numzero2 += 1;
            p2 += 1;
        }
        let mut numdigit = 0usize;
        loop {
            let d1 = s1.get(p1 + numdigit).copied().unwrap_or(0).is_ascii_digit();
            let d2 = s2.get(p2 + numdigit).copied().unwrap_or(0).is_ascii_digit();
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
            let a = &s1[p1..p1 + numdigit];
            let b = &s2[p2..p2 + numdigit];
            if a != b {
                return if a < b { -1 } else { 1 };
            }
        }
        if *tiebreaker == 0 {
            if numzero1 > numzero2 {
                *tiebreaker = 1;
            } else if numzero1 < numzero2 {
                *tiebreaker = -1;
            }
        }
        0
    }

    pub fn strcasecmp_natural(s1_in: &[u8], s2_in: &[u8]) -> i32 {
        let s1 = cstr(s1_in);
        let s2 = cstr(s2_in);
        let at = |s: &[u8], i: usize| s.get(i).copied().unwrap_or(0);
        let mut d1 = 0usize;
        let mut d2 = 0usize;
        let mut tiebreaker = 0i32;
        loop {
            if at(s1, d1).is_ascii_digit() && at(s2, d2).is_ascii_digit() {
                let numcompare = left_number_strcmp(&s1[d1..], &s2[d2..], &mut tiebreaker);
                if numcompare != 0 {
                    return numcompare;
                }
                d1 += 1;
                while at(s1, d1).is_ascii_digit() {
                    d1 += 1;
                }
                d2 += 1;
                while at(s2, d2).is_ascii_digit() {
                    d2 += 1;
                }
            }
            if at(s1, d1) == 0 || at(s2, d2) == 0 {
                break;
            }
            let c1 = tolower(at(s1, d1));
            let c2 = tolower(at(s2, d2));
            if c1 == c2 {
                // Continue.
            } else if c1 == b'.' {
                return -1;
            } else if c2 == b'.' {
                return 1;
            } else if c1 < c2 {
                return -1;
            } else if c1 > c2 {
                return 1;
            }
            d1 += 1;
            d2 += 1;
        }
        if tiebreaker != 0 {
            return tiebreaker;
        }
        match s1.cmp(s2) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Greater => 1,
            std::cmp::Ordering::Equal => 0,
        }
    }

    pub fn str_escape(dst: &mut [u8], src: &[u8]) -> usize {
        let dst_len_max = dst.len() - 1;
        let src = cstr(src);
        let mut dst_len = 0usize;
        for &raw in src {
            if dst_len >= dst_len_max {
                break;
            }
            let (needs_escape, c) = match raw {
                b'\\' => (true, b'\\'),
                b'"' => (true, b'"'),
                b'\t' => (true, b't'),
                b'\n' => (true, b'n'),
                b'\r' => (true, b'r'),
                0x07 => (true, b'a'),
                0x08 => (true, b'b'),
                0x0c => (true, b'f'),
                other => (false, other),
            };
            if needs_escape {
                if dst_len + 1 >= dst_len_max {
                    break;
                }
                dst[dst_len] = b'\\';
                dst_len += 1;
            }
            dst[dst_len] = c;
            dst_len += 1;
        }
        dst[dst_len] = 0;
        dst_len
    }

    fn str_unescape_pair(c_next: u8) -> Option<u8> {
        match c_next {
            b'"' => Some(b'"'),
            b'\\' => Some(b'\\'),
            b't' => Some(b'\t'),
            b'n' => Some(b'\n'),
            b'r' => Some(b'\r'),
            b'a' => Some(0x07),
            b'b' => Some(0x08),
            b'f' => Some(0x0c),
            _ => None,
        }
    }

    pub fn str_unescape_ex(dst: &mut [u8], src: &[u8]) -> (usize, bool) {
        let max_strlen = dst.len() - 1;
        let mut len = 0usize;
        let mut is_complete = true;
        let mut i = 0usize;
        while i < src.len() && src[i] != 0 {
            if len == max_strlen {
                is_complete = false;
                break;
            }
            let mut c = src[i];
            if c == b'\\' && i + 1 < src.len() {
                if let Some(unescaped) = str_unescape_pair(src[i + 1]) {
                    c = unescaped;
                    i += 1;
                }
            }
            dst[len] = c;
            len += 1;
            i += 1;
        }
        dst[len] = 0;
        (len, is_complete)
    }

    pub fn str_unescape(dst: &mut [u8], src: &[u8]) -> usize {
        let mut len = 0usize;
        let mut i = 0usize;
        while i < src.len() && src[i] != 0 {
            let mut c = src[i];
            if c == b'\\' && i + 1 < src.len() {
                if let Some(unescaped) = str_unescape_pair(src[i + 1]) {
                    c = unescaped;
                    i += 1;
                }
            }
            dst[len] = c;
            len += 1;
            i += 1;
        }
        dst[len] = 0;
        len
    }

    pub fn str_startswith(s: &[u8], start: &[u8]) -> bool {
        cstr(s).starts_with(cstr(start))
    }

    pub fn str_endswith(s: &[u8], end: &[u8]) -> bool {
        cstr(s).ends_with(cstr(end))
    }
}

#[cfg(test)]
mod tests {
    use super::subject::*;

    fn buf_with(init: &[u8], size: usize) -> Vec<u8> {
        let mut buf = vec![0u8; size];
        buf[..init.len()].copy_from_slice(init);
        buf
    }

    #[test]
    fn string_str_cat() {
        let cases: &[(&[u8], usize, &[u8], &[u8])] = &[
            (b"", 1, b"", b""),
            (b"", 1, b"Y", b""),
            (b"", 2, b"Y", b"Y"),
            (b"", 2, b"YZ", b"Y"),
            (b"X", 2, b"YZ", b"X"),
            (b"ABC", 4, b"XYZ", b"ABC"),
            (b"ABC", 7, b"XYZ", b"ABCXYZ"),
        ];
        for &(init, dst_size, src, expect) in cases {
            let mut dst = vec![0u8; dst_size + 1];
            dst[..init.len()].copy_from_slice(init);
            dst[dst_size] = 0xff;
            strncat(&mut dst[..dst_size], src);
            assert_eq!(cstr(&dst), expect);
            assert_eq!(dst[dst_size], 0xff);
        }
    }

    #[test]
    fn string_str_copy_ensure_pad() {
        let cases: &[(&[u8], &[u8], usize)] = &[
            (b"", b"", 1),
            (b"A", b"*A*", 4),
            (b"*A*", b"*A*", 4),
            (b"*ABC", b"*A*", 4),
            (b"ABC", b"*ABC*", 6),
            (b"ABC", b"*AB*", 5),
            (b"ABC", b"*A*", 4),
            (b"A", b"*", 3),
            (b"A", b"*", 2),
            (b"A", b"", 1),
            (b"*", b"*", 2),
            (b"*", b"", 1),
        ];
        for &(src, expect, dst_maxncpy) in cases {
            let mut dst = vec![0xffu8; dst_maxncpy + 5];
            let last = dst.len() - 1;
            dst[last] = 0;
            strncpy_ensure_pad(&mut dst[..dst_maxncpy], src, b'*');
            assert_eq!(cstr(&dst), expect);
            assert_eq!(cstr(&dst[dst_maxncpy..]), b"\xff\xff\xff\xff");
        }
    }

    #[test]
    fn string_str_replace_range() {
        let cases: &[(&[u8], usize, i64, i64, &[u8], &[u8])] = &[
            (b"a ", 5, 2, 2, b"b!", b"a b!"),
            (b"a ", 4, 2, 2, b"b!", b"a b"),
            (b"a ", 5, 1, 2, b"b!", b"ab!"),
            (b"XYZ", 5, 1, 1, b"A", b"XAYZ"),
            (b"XYZ", 5, 1, 1, b"AB", b"XABY"),
            (b"XYZ", 5, 1, 1, b"ABC", b"XABC"),
            (b"XYZA", 5, 4, 4, b"?", b"XYZA"),
            (b"XYZ", 4, 0, 0, b"ABC", b"ABC"),
            (b"XYZ", 7, 0, 0, b"ABC", b"ABCXYZ"),
            (b"XYZ", 4, 1, 3, b"", b"X"),
            (b"XYZ", 4, 0, 2, b"", b"Z"),
            (b"XYZ", 4, 0, 3, b"", b""),
            (b"", 4, 0, 0, b"XYZ", b"XYZ"),
            (b"", 4, 0, 0, b"XYZ?", b"XYZ"),
            (b"", 1, 0, 0, b"?", b""),
            (b"", 1, 0, 0, b"", b""),
        ];
        for &(src, size, beg, end, dst, expect) in cases {
            let mut string = buf_with(src, size);
            string_replace_range(&mut string, beg, end, dst);
            assert_eq!(cstr(&string), expect);
        }
    }

    const DELIM_EXACT: &[u8] = &[b'-', b'.', b'_', b'~', b'\\', 0];

    #[test]
    fn string_str_partition() {
        let s: &[u8] = b"mat.e-r_ial";
        let (pre_len, sep, suf) = str_partition(s, DELIM_EXACT);
        assert_eq!(pre_len, 3);
        assert_eq!(sep, Some(3));
        assert_eq!(&s[suf.unwrap()..], b"e-r_ial");

        let s: &[u8] = b".mate-rial--";
        let (pre_len, sep, suf) = str_partition(s, DELIM_EXACT);
        assert_eq!(pre_len, 0);
        assert_eq!(sep, Some(0));
        assert_eq!(&s[suf.unwrap()..], b"mate-rial--");

        let s: &[u8] = b".__.--_";
        let (pre_len, sep, suf) = str_partition(s, DELIM_EXACT);
        assert_eq!(pre_len, 0);
        assert_eq!(sep, Some(0));
        assert_eq!(&s[suf.unwrap()..], b"__.--_");

        let s: &[u8] = b"";
        let (pre_len, sep, suf) = str_partition(s, DELIM_EXACT);
        assert_eq!(pre_len, 0);
        assert_eq!(sep, None);
        assert_eq!(suf, None);

        let s: &[u8] = b"material";
        let (pre_len, sep, suf) = str_partition(s, DELIM_EXACT);
        assert_eq!(pre_len, 8);
        assert_eq!(sep, None);
        assert_eq!(suf, None);
    }

    #[test]
    fn string_str_r_partition() {
        let s: &[u8] = b"mat.e-r_ial";
        let (pre_len, sep, suf) = str_rpartition(s, DELIM_EXACT);
        assert_eq!(pre_len, 7);
        assert_eq!(sep, Some(7));
        assert_eq!(&s[suf.unwrap()..], b"ial");

        let s: &[u8] = b".mate-rial--";
        let (pre_len, sep, suf) = str_rpartition(s, DELIM_EXACT);
        assert_eq!(pre_len, 11);
        assert_eq!(sep, Some(11));
        assert_eq!(&s[suf.unwrap()..], b"");

        let s: &[u8] = b".__.--_";
        let (pre_len, sep, suf) = str_rpartition(s, DELIM_EXACT);
        assert_eq!(pre_len, 6);
        assert_eq!(sep, Some(6));
        assert_eq!(&s[suf.unwrap()..], b"");

        let s: &[u8] = b".material";
        let (pre_len, sep, suf) = str_rpartition(s, DELIM_EXACT);
        assert_eq!(pre_len, 0);
        assert_eq!(sep, Some(0));
        assert_eq!(&s[suf.unwrap()..], b"material");

        let s: &[u8] = b"";
        let (pre_len, sep, suf) = str_rpartition(s, DELIM_EXACT);
        assert_eq!(pre_len, 0);
        assert_eq!(sep, None);
        assert_eq!(suf, None);

        let s: &[u8] = b"material";
        let (pre_len, sep, suf) = str_rpartition(s, DELIM_EXACT);
        assert_eq!(pre_len, 8);
        assert_eq!(sep, None);
        assert_eq!(suf, None);
    }

    #[test]
    fn string_str_partition_ex() {
        let s: &[u8] = b"mat.e-r_ia.l";
        let (pre_len, sep, suf) = str_partition_ex(s, Some(6), DELIM_EXACT, true);
        assert_eq!(pre_len, 5);
        assert_eq!(sep, Some(5));
        assert_eq!(&s[suf.unwrap()..], b"r_ia.l");

        let s: &[u8] = b"mate.rial";
        let (pre_len, sep, suf) = str_partition_ex(s, Some(4), DELIM_EXACT, true);
        assert_eq!(pre_len, 4);
        assert_eq!(sep, None);
        assert_eq!(suf, None);
    }

    const DELIM_UTF8: &[u32] = &[b'-' as u32, b'.' as u32, b'_' as u32, 0x00f1, 0x262f, 0];

    #[test]
    fn string_str_partition_utf8() {
        let s: &[u8] = b"ma\xc3\xb1te-r\xe2\x98\xafial";
        let (pre_len, sep, suf) = str_partition_utf8(s, DELIM_UTF8);
        assert_eq!(pre_len, 2);
        assert_eq!(sep, Some(2));
        assert_eq!(&s[suf.unwrap()..], b"te-r\xe2\x98\xafial");

        let s: &[u8] = b"\xe2\x98\xafmate-rial-\xc3\xb1";
        let (pre_len, sep, suf) = str_partition_utf8(s, DELIM_UTF8);
        assert_eq!(pre_len, 0);
        assert_eq!(sep, Some(0));
        assert_eq!(&s[suf.unwrap()..], b"mate-rial-\xc3\xb1");

        let s: &[u8] = b"\xe2\x98\xaf.\xc3\xb1_.--\xc3\xb1";
        let (pre_len, sep, suf) = str_partition_utf8(s, DELIM_UTF8);
        assert_eq!(pre_len, 0);
        assert_eq!(sep, Some(0));
        assert_eq!(&s[suf.unwrap()..], b".\xc3\xb1_.--\xc3\xb1");

        let s: &[u8] = b"";
        let (pre_len, sep, suf) = str_partition_utf8(s, DELIM_UTF8);
        assert_eq!(pre_len, 0);
        assert_eq!(sep, None);
        assert_eq!(suf, None);

        let s: &[u8] = b"material";
        let (pre_len, sep, suf) = str_partition_utf8(s, DELIM_UTF8);
        assert_eq!(pre_len, 8);
        assert_eq!(sep, None);
        assert_eq!(suf, None);
    }

    #[test]
    fn string_str_r_partition_utf8() {
        let s: &[u8] = b"ma\xc3\xb1te-r\xe2\x98\xafial";
        let (pre_len, sep, suf) = str_rpartition_utf8(s, DELIM_UTF8);
        assert_eq!(pre_len, 8);
        assert_eq!(sep, Some(8));
        assert_eq!(&s[suf.unwrap()..], b"ial");

        let s: &[u8] = b"\xe2\x98\xafmate-rial-\xc3\xb1";
        let (pre_len, sep, suf) = str_rpartition_utf8(s, DELIM_UTF8);
        assert_eq!(pre_len, 13);
        assert_eq!(sep, Some(13));
        assert_eq!(&s[suf.unwrap()..], b"");

        let s: &[u8] = b"\xe2\x98\xaf.\xc3\xb1_.--\xc3\xb1";
        let (pre_len, sep, suf) = str_rpartition_utf8(s, DELIM_UTF8);
        assert_eq!(pre_len, 10);
        assert_eq!(sep, Some(10));
        assert_eq!(&s[suf.unwrap()..], b"");

        let s: &[u8] = b".material";
        let (pre_len, sep, suf) = str_rpartition_utf8(s, DELIM_UTF8);
        assert_eq!(pre_len, 0);
        assert_eq!(sep, Some(0));
        assert_eq!(&s[suf.unwrap()..], b"material");

        let s: &[u8] = b"\xc3\xb1material";
        let (pre_len, sep, suf) = str_rpartition_utf8(s, DELIM_UTF8);
        assert_eq!(pre_len, 0);
        assert_eq!(sep, Some(0));
        assert_eq!(&s[suf.unwrap()..], b"material");

        let s: &[u8] = b"";
        let (pre_len, sep, suf) = str_rpartition_utf8(s, DELIM_UTF8);
        assert_eq!(pre_len, 0);
        assert_eq!(sep, None);
        assert_eq!(suf, None);

        let s: &[u8] = b"material";
        let (pre_len, sep, suf) = str_rpartition_utf8(s, DELIM_UTF8);
        assert_eq!(pre_len, 8);
        assert_eq!(sep, None);
        assert_eq!(suf, None);
    }

    #[test]
    fn string_str_partition_ex_utf8() {
        let s: &[u8] = b"ma\xc3\xb1te-r\xe2\x98\xafial";
        let (pre_len, sep, suf) = str_partition_ex_utf8(s, Some(6), DELIM_UTF8, true);
        assert_eq!(pre_len, 2);
        assert_eq!(sep, Some(2));
        assert_eq!(&s[suf.unwrap()..], b"te-r\xe2\x98\xafial");

        let s: &[u8] = b"mate\xe2\x98\xafrial";
        let (pre_len, sep, suf) = str_partition_ex_utf8(s, Some(4), DELIM_UTF8, true);
        assert_eq!(pre_len, 4);
        assert_eq!(sep, None);
        assert_eq!(suf, None);
    }

    #[test]
    fn string_str_format_int_grouped() {
        assert_eq!(str_format_int_grouped(0), "0");
        assert_eq!(str_format_int_grouped(1), "1");
        assert_eq!(str_format_int_grouped(-1), "-1");
        assert_eq!(str_format_int_grouped(1000), "1,000");
        assert_eq!(str_format_int_grouped(-1000), "-1,000");
        assert_eq!(str_format_int_grouped(999), "999");
        assert_eq!(str_format_int_grouped(-999), "-999");
        assert_eq!(str_format_int_grouped(2147483647), "2,147,483,647");
        let number_str = str_format_int_grouped(-2147483648);
        assert_eq!(number_str, "-2,147,483,648");
        assert_eq!(FORMAT_INT32_GROUPED_SIZE, number_str.len() + 1);
    }

    #[test]
    fn string_str_format_uint64_grouped() {
        assert_eq!(str_format_uint64_grouped(0), "0");
        assert_eq!(str_format_uint64_grouped(1), "1");
        assert_eq!(str_format_uint64_grouped(999), "999");
        assert_eq!(str_format_uint64_grouped(1000), "1,000");
        let number_str = str_format_uint64_grouped(18446744073709551615);
        assert_eq!(number_str, "18,446,744,073,709,551,615");
        assert_eq!(FORMAT_UINT64_GROUPED_SIZE, number_str.len() + 1);
    }

    #[test]
    fn string_str_format_byte_units() {
        let fmt_fn = |size: i64, base_10: bool| -> String {
            let mut result = str_format_byte_unit(size, base_10);
            let negative = str_format_byte_unit(-size, base_10);
            if size != 0 && negative != format!("-{result}") {
                result += &format!(" (negative: {negative})");
            }
            result
        };
        let base_10 = true;
        assert_eq!(fmt_fn(0, base_10), "0 B");
        assert_eq!(fmt_fn(1, base_10), "1 B");
        assert_eq!(fmt_fn(999, base_10), "999 B");
        assert_eq!(fmt_fn(1_000, base_10), "1 KB");
        assert_eq!(fmt_fn(1_024, base_10), "1 KB");
        assert_eq!(fmt_fn(1_500_000, base_10), "1.5 MB");
        assert_eq!(fmt_fn(1_550_000_000, base_10), "1.55 GB");
        assert_eq!(fmt_fn(1_545_000_000_000, base_10), "1.545 TB");
        assert_eq!(fmt_fn(1_125_900_000_000_000, base_10), "1.1259 PB");
        assert_eq!(fmt_fn(1_500_000_000_000, base_10), "1.5 TB");
        assert_eq!(fmt_fn(1_000_000_000_000_000, base_10), "1.0 PB");
        assert_eq!(fmt_fn(1_500, base_10), "2 KB");
        assert_eq!(fmt_fn(1_999_999, base_10), "2.0 MB");
        assert_eq!(fmt_fn(999_999, base_10), "1.0 MB");
        assert_eq!(fmt_fn(999_999_999, base_10), "1.0 GB");
        assert_eq!(fmt_fn(i64::MAX, base_10), "9223.372 PB");

        let base_10 = false;
        assert_eq!(fmt_fn(0, base_10), "0 B");
        assert_eq!(fmt_fn(1, base_10), "1 B");
        assert_eq!(fmt_fn(1_000, base_10), "1000 B");
        assert_eq!(fmt_fn(1_023, base_10), "1023 B");
        assert_eq!(fmt_fn(1_024, base_10), "1 KiB");
        assert_eq!(fmt_fn(1_047_552, base_10), "1023 KiB");
        assert_eq!(fmt_fn(1_572_864, base_10), "1.5 MiB");
        assert_eq!(fmt_fn(2_560, base_10), "3 KiB");
        assert_eq!(fmt_fn(1_048_575, base_10), "1.0 MiB");
        assert_eq!(fmt_fn(1_073_741_823, base_10), "1.0 GiB");
        assert_eq!(fmt_fn(i64::MAX, base_10), "8192.0 PiB");

        assert_eq!(str_format_byte_unit(i64::MIN, true), "-9223.372 PB");
        assert_eq!(str_format_byte_unit(i64::MIN, false), "-8192.0 PiB");

        let size_str = str_format_byte_unit(-9_223_200_000_000_000_000, false);
        assert_eq!(size_str, "-8191.8472 PiB");
        assert_eq!(FORMAT_INT64_BYTE_UNIT_SIZE, size_str.len() + 1);
    }

    #[test]
    fn string_str_format_byte_units_compact() {
        let fmt_fn = |size: i64, base_10: bool| -> String {
            let mut result = str_format_byte_unit_compact(size, base_10);
            let negative = str_format_byte_unit_compact(-size, base_10);
            if negative != result {
                result += &format!(" (negative: {negative})");
            }
            result
        };
        let base_10 = true;
        assert_eq!(fmt_fn(0, base_10), "0B");
        assert_eq!(fmt_fn(155, base_10), "155B");
        assert_eq!(fmt_fn(999, base_10), "999B");
        assert_eq!(fmt_fn(1_000, base_10), "1K");
        assert_eq!(fmt_fn(1_000_000_000, base_10), "1G");
        assert_eq!(fmt_fn(1_000_000_000_000, base_10), "1T");
        assert_eq!(fmt_fn(1_000_000_000_000_000, base_10), "1P");
        assert_eq!(fmt_fn(1_555, base_10), "1K");
        assert_eq!(fmt_fn(99_999, base_10), "99K");
        assert_eq!(fmt_fn(155_555, base_10), ".1M");
        assert_eq!(fmt_fn(999_999, base_10), ".9M");
        assert_eq!(fmt_fn(550_000_000_000_000_000, base_10), ".5E");
        assert_eq!(fmt_fn(99_500_000, base_10), "99M");
        assert_eq!(fmt_fn(99_999_999_999, base_10), "99G");
        assert_eq!(fmt_fn(i64::MAX, base_10), "9E");

        let base_10 = false;
        assert_eq!(fmt_fn(0, base_10), "0B");
        assert_eq!(fmt_fn(999, base_10), "999B");
        assert_eq!(fmt_fn(1_024, base_10), "1K");
        assert_eq!(fmt_fn(102_400, base_10), ".1M");
        assert_eq!(fmt_fn(1_020, base_10), "1K");
        assert_eq!(fmt_fn(1_030_000, base_10), "1M");
        assert_eq!(fmt_fn(i64::MAX, base_10), "7E");

        assert_eq!(str_format_byte_unit_compact(i64::MIN, true), "9E");
        assert_eq!(str_format_byte_unit_compact(i64::MIN, false), "8E");

        let size_str = str_format_byte_unit_compact(999, true);
        assert_eq!(size_str, "999B");
        assert_eq!(FORMAT_INT64_BYTE_UNIT_COMPACT_SIZE, size_str.len() + 1);
    }

    #[test]
    fn string_str_format_decimal_units() {
        let fmt_fn = |size: i32| -> String {
            let mut result = str_format_decimal_unit(size);
            let negative = str_format_decimal_unit(-size);
            if size != 0 && negative != format!("-{result}") {
                result += &format!(" (negative: {negative})");
            }
            result
        };
        assert_eq!(fmt_fn(0), "0");
        assert_eq!(fmt_fn(1), "1");
        assert_eq!(fmt_fn(10), "10");
        assert_eq!(fmt_fn(15), "15");
        assert_eq!(fmt_fn(100), "100");
        assert_eq!(fmt_fn(155), "155");
        assert_eq!(fmt_fn(999), "999");
        assert_eq!(fmt_fn(1_000), "1.0K");
        assert_eq!(fmt_fn(1_555), "1.6K");
        assert_eq!(fmt_fn(10_000), "10.0K");
        assert_eq!(fmt_fn(15_555), "15.6K");
        assert_eq!(fmt_fn(100_000), "100K");
        assert_eq!(fmt_fn(155_555), "156K");
        assert_eq!(fmt_fn(1_000_000), "1.0M");
        assert_eq!(fmt_fn(1_555_555), "1.6M");
        assert_eq!(fmt_fn(10_000_000), "10.0M");
        assert_eq!(fmt_fn(15_555_555), "15.6M");
        assert_eq!(fmt_fn(100_000_000), "100M");
        assert_eq!(fmt_fn(155_555_555), "156M");
        assert_eq!(fmt_fn(1_000_000_000), "1.0B");
        assert_eq!(fmt_fn(1_550_000), "1.6M");
        assert_eq!(fmt_fn(1_999_999), "2.0M");
        assert_eq!(fmt_fn(99_949), "99.9K");
        assert_eq!(fmt_fn(99_999), "100K");
        assert_eq!(fmt_fn(999_499), "999K");
        assert_eq!(fmt_fn(999_999), "1.0M");
        assert_eq!(fmt_fn(1_449_999_999), "1.4B");
        assert_eq!(fmt_fn(i32::MAX), "2.1B");

        assert_eq!(str_format_decimal_unit(i32::MIN), "-2.1B");

        let size_str = str_format_decimal_unit(-15_555);
        assert_eq!(size_str, "-15.6K");
        assert_eq!(FORMAT_INT32_DECIMAL_UNIT_SIZE, size_str.len() + 1);
    }

    #[test]
    fn string_str_format_integer_units() {
        let fmt_fn = |size: i32| -> String {
            let mut result = str_format_integer_unit(size);
            let negative = str_format_integer_unit(-size);
            if size != 0 && negative != format!("-{result}") {
                result += &format!(" (negative: {negative})");
            }
            result
        };
        assert_eq!(fmt_fn(0), "0");
        assert_eq!(fmt_fn(1), "1");
        assert_eq!(fmt_fn(10), "10");
        assert_eq!(fmt_fn(15), "15");
        assert_eq!(fmt_fn(100), "100");
        assert_eq!(fmt_fn(155), "155");
        assert_eq!(fmt_fn(999), "999");
        assert_eq!(fmt_fn(1_000), "1K");
        assert_eq!(fmt_fn(10_000), "10K");
        assert_eq!(fmt_fn(1_000_000), "1M");
        assert_eq!(fmt_fn(10_000_000), "10M");
        assert_eq!(fmt_fn(1_000_000_000), "1B");
        assert_eq!(fmt_fn(1_555), "1K");
        assert_eq!(fmt_fn(15_555), "15K");
        assert_eq!(fmt_fn(99_999), "99K");
        assert_eq!(fmt_fn(1_555_555), "1M");
        assert_eq!(fmt_fn(2_555_555), "2M");
        assert_eq!(fmt_fn(15_555_555), "15M");
        assert_eq!(fmt_fn(100_000), ".1M");
        assert_eq!(fmt_fn(155_555), ".1M");
        assert_eq!(fmt_fn(999_999), ".9M");
        assert_eq!(fmt_fn(100_000_000), ".1B");
        assert_eq!(fmt_fn(155_555_555), ".1B");
        assert_eq!(fmt_fn(255_555_555), ".2B");
        assert_eq!(fmt_fn(99_500_000), "99M");
        assert_eq!(fmt_fn(1_999_999_998), "1B");
        assert_eq!(fmt_fn(i32::MAX), "2B");

        assert_eq!(str_format_integer_unit(i32::MIN), "-2B");

        let size_str = str_format_integer_unit(-155_555);
        assert_eq!(size_str, "-.1M");
        assert_eq!(FORMAT_INT32_INTEGER_UNIT_SIZE, size_str.len() + 1);
    }

    #[test]
    fn string_string_n_len() {
        assert_eq!(0, strnlen(b"", 0));
        assert_eq!(0, strnlen(b"", 1));
        assert_eq!(0, strnlen(b"", 100));
        assert_eq!(0, strnlen(b"x", 0));
        assert_eq!(1, strnlen(b"x", 1));
        assert_eq!(1, strnlen(b"x", 100));
        assert_eq!(2, strnlen("ü".as_bytes(), 100));
        assert_eq!(0, strnlen(b"this is a longer string", 0));
        assert_eq!(1, strnlen(b"this is a longer string", 1));
        assert_eq!(5, strnlen(b"this is a longer string", 5));
        assert_eq!(
            47,
            strnlen(b"This string writes about an agent without name.", 100)
        );
    }

    const BUFFER_SIZE: usize = 128;

    fn string_join_array_test_truncate(strings: &[&[u8]], buffer: &mut [u8; BUFFER_SIZE]) {
        let buffer_len = string_join_array(buffer, strings);
        assert_eq!(string_join_array_n(strings), cstr(buffer));
        for dst_size in (1..=buffer_len + 1).rev() {
            let mut dst_tmp = [0u8; BUFFER_SIZE];
            let dst_tmp_len = string_join_array(&mut dst_tmp[..dst_size], strings);
            assert_eq!(dst_tmp_len + 1, dst_size);
            assert_eq!(&dst_tmp[..dst_tmp_len], &buffer[..dst_tmp_len]);
        }
    }

    fn string_join_array_with_sep_char_test_truncate(
        strings: &[&[u8]],
        buffer: &mut [u8; BUFFER_SIZE],
    ) {
        let buffer_len = string_join_array_by_sep_char(buffer, b'|', strings);
        assert_eq!(string_join_array_by_sep_char_n(b'|', strings), cstr(buffer));
        for dst_size in (1..=buffer_len + 1).rev() {
            let mut dst_tmp = [0u8; BUFFER_SIZE];
            let dst_tmp_len =
                string_join_array_by_sep_char(&mut dst_tmp[..dst_size], b'|', strings);
            assert_eq!(dst_tmp_len + 1, dst_size);
            assert_eq!(&dst_tmp[..dst_tmp_len], &buffer[..dst_tmp_len]);
        }
    }

    #[test]
    fn string_str_join_truncate() {
        let mut buffer = [0u8; BUFFER_SIZE];
        {
            let strings: &[&[u8]] = &[b"a", b"b", b"c", b"d", b"e", b"f"];
            string_join_array_test_truncate(strings, &mut buffer);
            assert_eq!(cstr(&buffer), b"abcdef");
            string_join_array_with_sep_char_test_truncate(strings, &mut buffer);
            assert_eq!(cstr(&buffer), b"a|b|c|d|e|f");
        }
        {
            let strings: &[&[u8]] = &[b"aa", b"bb", b"cc", b"dd", b"ee", b"ff"];
            string_join_array_test_truncate(strings, &mut buffer);
            assert_eq!(cstr(&buffer), b"aabbccddeeff");
            string_join_array_with_sep_char_test_truncate(strings, &mut buffer);
            assert_eq!(cstr(&buffer), b"aa|bb|cc|dd|ee|ff");
        }
        {
            let strings: &[&[u8]] = &[b"", b"", b"", b"", b"", b""];
            string_join_array_test_truncate(strings, &mut buffer);
            assert_eq!(cstr(&buffer), b"");
            string_join_array_with_sep_char_test_truncate(strings, &mut buffer);
            assert_eq!(cstr(&buffer), b"|||||");
        }
        {
            let strings: &[&[u8]] = &[b"test"];
            string_join_array_test_truncate(strings, &mut buffer);
            assert_eq!(cstr(&buffer), b"test");
            string_join_array_with_sep_char_test_truncate(strings, &mut buffer);
            assert_eq!(cstr(&buffer), b"test");
        }
        {
            let strings: &[&[u8]] = &[b""];
            string_join_array_test_truncate(strings, &mut buffer);
            assert_eq!(cstr(&buffer), b"");
            string_join_array_with_sep_char_test_truncate(strings, &mut buffer);
            assert_eq!(cstr(&buffer), b"");
        }
        {
            let strings: &[&[u8]] = &[];
            string_join_array_test_truncate(strings, &mut buffer);
            assert_eq!(cstr(&buffer), b"");
            string_join_array_with_sep_char_test_truncate(strings, &mut buffer);
            assert_eq!(cstr(&buffer), b"");
        }
    }

    fn test_string_find_split_words(
        s: &str,
        max_length: usize,
        expected: &[(i32, i32)],
        max_words: Option<usize>,
    ) {
        if let Some(max_words) = max_words {
            assert!(max_words <= expected.len() - 1);
        }
        let effective_max_words = max_words.unwrap_or(expected.len());
        let mut actual = string_find_split_words(s.as_bytes(), max_length, b' ', effective_max_words);
        assert!(actual.len() <= effective_max_words);
        actual.push((-1, -1));
        assert_eq!(actual, expected);
    }

    fn split_words(s: &str, expected: &[(i32, i32)]) {
        test_string_find_split_words(s, s.len(), expected, None);
    }

    #[test]
    fn string_find_split_words_simple() {
        split_words("t", &[(0, 1), (-1, -1)]);
        split_words("test", &[(0, 4), (-1, -1)]);
    }

    #[test]
    fn string_find_split_words_triple() {
        split_words("f t w", &[(0, 1), (2, 1), (4, 1), (-1, -1)]);
        split_words("find three words", &[(0, 4), (5, 5), (11, 5), (-1, -1)]);
    }

    #[test]
    fn string_find_split_words_spacing() {
        split_words("# ## ### ####", &[(0, 1), (2, 2), (5, 3), (9, 4), (-1, -1)]);
        split_words("#  #   #    #", &[(0, 1), (3, 1), (7, 1), (12, 1), (-1, -1)]);
    }

    #[test]
    fn string_find_split_words_trailing_left() {
        split_words("   t", &[(3, 1), (-1, -1)]);
        split_words("   test", &[(3, 4), (-1, -1)]);
    }

    #[test]
    fn string_find_split_words_trailing_right() {
        split_words("t   ", &[(0, 1), (-1, -1)]);
        split_words("test   ", &[(0, 4), (-1, -1)]);
    }

    #[test]
    fn string_find_split_words_trailing_left_right() {
        split_words(
            "   surrounding space test   123   ",
            &[(3, 11), (15, 5), (21, 4), (28, 3), (-1, -1)],
        );
    }

    #[test]
    fn string_find_split_words_blank() {
        split_words("", &[(-1, -1)]);
    }

    #[test]
    fn string_find_split_words_whitespace() {
        split_words(" ", &[(-1, -1)]);
        split_words("    ", &[(-1, -1)]);
    }

    #[test]
    fn string_find_split_words_limit_words() {
        let words = "too many chars";
        let words_len = words.len();
        test_string_find_split_words(
            words,
            words_len,
            &[(0, 3), (4, 4), (9, 5), (-1, -1)],
            Some(3),
        );
        test_string_find_split_words(words, words_len, &[(0, 3), (4, 4), (-1, -1)], Some(2));
        test_string_find_split_words(words, words_len, &[(0, 3), (-1, -1)], Some(1));
        test_string_find_split_words(words, words_len, &[(-1, -1)], Some(0));
    }

    #[test]
    fn string_find_split_words_limit_chars() {
        let words = "too many chars";
        let words_len = words.len();
        test_string_find_split_words(
            words,
            words_len,
            &[(0, 3), (4, 4), (9, 5), (-1, -1)],
            None,
        );
        test_string_find_split_words(
            words,
            words_len - 1,
            &[(0, 3), (4, 4), (9, 4), (-1, -1)],
            None,
        );
        test_string_find_split_words(words, words_len - 5, &[(0, 3), (4, 4), (-1, -1)], None);
        test_string_find_split_words(words, 1, &[(0, 1), (-1, -1)], None);
        test_string_find_split_words(words, 0, &[(-1, -1)], None);
    }

    #[test]
    fn string_string_elem_empty() {
        assert!(!string_elem_split_by_delim(b"A", b':', b""));
        assert!(string_elem_split_by_delim(b"", b':', b""));
        assert!(string_elem_split_by_delim(b":", b':', b""));
        assert!(string_elem_split_by_delim(b"::", b':', b""));
        assert!(string_elem_split_by_delim(b"A:", b':', b""));
        assert!(string_elem_split_by_delim(b":A", b':', b""));
    }

    #[test]
    fn string_string_elem_single() {
        assert!(string_elem_split_by_delim(b"A", b':', b"A"));
        assert!(!string_elem_split_by_delim(b"A", b':', b"B"));
        assert!(string_elem_split_by_delim(b"B", b'A', b"B"));
        assert!(!string_elem_split_by_delim(b"A", b'A', b"A"));
    }

    #[test]
    fn string_string_elem_complex() {
        assert!(string_elem_split_by_delim(b"TEST", b':', b"TEST"));
        assert!(string_elem_split_by_delim(b":TEST", b':', b"TEST"));
        assert!(string_elem_split_by_delim(b"TEST:", b':', b"TEST"));
        assert!(string_elem_split_by_delim(b":TEST:", b':', b"TEST"));
        assert!(string_elem_split_by_delim(b"::TEST", b':', b"TEST"));
        assert!(string_elem_split_by_delim(b"TEST::", b':', b"TEST"));
        assert!(string_elem_split_by_delim(b"::TEST::", b':', b"TEST"));
        assert!(!string_elem_split_by_delim(b":TEST ", b':', b"TEST"));
        assert!(!string_elem_split_by_delim(b" TEST:", b':', b"TEST"));
        assert!(!string_elem_split_by_delim(b": TEST :", b':', b"TEST"));
        assert!(string_elem_split_by_delim(b"A:B:TEST", b':', b"TEST"));
        assert!(string_elem_split_by_delim(b"TEST:A:B", b':', b"TEST"));
        assert!(string_elem_split_by_delim(b"A:TEST:B", b':', b"TEST"));
        assert!(string_elem_split_by_delim(b":A:TEST:B:", b':', b"TEST"));
    }

    #[test]
    fn string_string_strncasestr() {
        let str_test0: &[u8] = b"search here";
        assert_eq!(strncasestr(str_test0, b"", 0), Some(0));
        assert_eq!(strncasestr(str_test0, b" ", 1), Some(6));
        assert_eq!(strncasestr(str_test0, b"her", 3), Some(7));
        assert_eq!(strncasestr(str_test0, b"ARCh", 4), Some(2));
        assert_eq!(strncasestr(str_test0, b"earcq", 4), Some(1));
        assert_eq!(strncasestr(str_test0, b"not there", 9), None);
    }

    #[test]
    fn string_string_max_possible_word_count() {
        assert_eq!(string_max_possible_word_count(0), 1);
        assert_eq!(string_max_possible_word_count(1), 1);
        assert_eq!(string_max_possible_word_count(2), 2);
        assert_eq!(string_max_possible_word_count(3), 2);
        assert_eq!(string_max_possible_word_count(10), 6);
    }

    #[test]
    fn string_str_is_decimal() {
        assert!(!string_is_decimal(b""));
        assert!(!string_is_decimal("je moeder".as_bytes()));
        assert!(!string_is_decimal("je møder".as_bytes()));
        assert!(!string_is_decimal(b"Agent 327"));
        assert!(!string_is_decimal(b"Agent\x00327"));
        assert!(!string_is_decimal(b"\x00327"));
        assert!(!string_is_decimal(b"0x16"));
        assert!(!string_is_decimal(b"16.4"));
        assert!(!string_is_decimal(b"-1"));
        assert!(string_is_decimal(b"0"));
        assert!(string_is_decimal(b"1"));
        assert!(string_is_decimal(b"001"));
        assert!(string_is_decimal(
            b"11342908713948713498745980171334059871345098713405981734"
        ));
    }

    fn returns_zero_for_all(items: &[(&[u8], &[u8])]) {
        for &(a, b) in items {
            assert_eq!(strcasecmp_natural(a, b), 0);
        }
    }
    fn returns_less_than_zero_for_all(items: &[(&[u8], &[u8])]) {
        for &(a, b) in items {
            assert!(strcasecmp_natural(a, b) < 0);
        }
    }
    fn returns_more_than_zero_for_all(items: &[(&[u8], &[u8])]) {
        for &(a, b) in items {
            assert!(strcasecmp_natural(a, b) > 0);
        }
    }
    fn swapped<'a>(items: &[(&'a [u8], &'a [u8])]) -> Vec<(&'a [u8], &'a [u8])> {
        items.iter().map(|&(a, b)| (b, a)).collect()
    }
    fn check_natural(equal: &[(&[u8], &[u8])], negative: &[(&[u8], &[u8])]) {
        returns_zero_for_all(equal);
        returns_less_than_zero_for_all(negative);
        returns_more_than_zero_for_all(&swapped(negative));
    }

    #[test]
    fn string_casecmp_natural_empty() {
        check_natural(&[(b"", b"")], &[(b"", b"a"), (b"", b"A")]);
    }

    #[test]
    fn string_casecmp_natural_whitespace() {
        check_natural(
            &[(b" ", b" "), (b" a", b" a"), (b" a ", b" a ")],
            &[(b"", b" "), (b"", b" a"), (b"", b" a "), (b" ", b" a")],
        );
    }

    #[test]
    fn string_casecmp_natural_text_only_lower_case() {
        check_natural(
            &[
                (b"a", b"a"),
                (b"aa", b"aa"),
                (b"ab", b"ab"),
                (b"ba", b"ba"),
                ("je møder".as_bytes(), "je møder".as_bytes()),
            ],
            &[
                (b"a", b"b"),
                (b"a", b"aa"),
                (b"a", b"ab"),
                (b"aa", b"b"),
                ("je møda".as_bytes(), "je møder".as_bytes()),
            ],
        );
    }

    #[test]
    fn string_casecmp_natural_text_mixed_case() {
        check_natural(
            &[
                (b"A", b"A"),
                (b"AA", b"AA"),
                (b"AB", b"AB"),
                (b"Ab", b"Ab"),
                (b"aB", b"aB"),
            ],
            &[
                (b"A", b"a"),
                (b"A", b"B"),
                (b"A", b"b"),
                (b"a", b"B"),
                (b"AA", b"aA"),
                (b"AA", b"aA"),
                (b"Ab", b"ab"),
                (b"AB", b"Ab"),
                (b"A", b"ab"),
                (b"Aa", b"b"),
                (b"aA", b"b"),
                (b"AA", b"b"),
                (b"A", b"Ab"),
                (b"A", b"aB"),
                (b"Aa", b"B"),
                (b"aA", b"B"),
                (b"AA", b"B"),
            ],
        );
    }

    #[test]
    fn string_casecmp_natural_period() {
        check_natural(
            &[(b".", b"."), (b". ", b". "), (b" .", b" ."), (b" . ", b" . ")],
            &[(b".", b". "), (b" .", b" . "), (b"foo.bar", b"foo 1.bar")],
        );
    }

    #[test]
    fn string_casecmp_natural_only_numbers() {
        check_natural(
            &[(b"0", b"0"), (b"0001", b"0001"), (b"42", b"42"), (b"0042", b"0042")],
            &[(b"1", b"0001"), (b"01", b"001"), (b"0042", b"0043"), (b"0042", b"43")],
        );
    }

    #[test]
    fn string_casecmp_natural_text_and_numbers() {
        check_natural(
            &[
                ("00je møder1".as_bytes(), "00je møder1".as_bytes()),
                (b".0 ", b".0 "),
                (b" 1.", b" 1."),
                (b" .0 ", b" .0 "),
            ],
            &[
                ("00je møder0".as_bytes(), "00je møder1".as_bytes()),
                ("05je møder0".as_bytes(), "06je møder1".as_bytes()),
                (b"Cube", b"Cube.001"),
                (b"Cube.001", b"Cube.002"),
                (b"CUbe.001", b"Cube.002"),
                (b"CUbe.002", b"Cube.002"),
            ],
        );
    }

    fn test_escape_words(items: &[(&[u8], &[u8])]) {
        for &(src, expect) in items {
            assert!((src.len() * 2) + 1 < 64);
            let mut dst_test = [0u8; 64];
            let dst_test_len = str_escape(&mut dst_test, src);
            assert_eq!(cstr(&dst_test), expect);
            assert_eq!(dst_test_len, cstr(&dst_test).len());
            let mut dst_back = [0u8; 64];
            let dst_back_len = str_unescape(&mut dst_back, expect);
            assert_eq!(cstr(&dst_back), src);
            assert_eq!(dst_back_len, cstr(&dst_back).len());
        }
    }

    #[test]
    fn string_escape_simple() {
        test_escape_words(&[(b"", b""), (b"/", b"/"), (b"'", b"'"), (b"?", b"?")]);
        test_escape_words(&[
            (b"\\", b"\\\\"),
            (b"A\\", b"A\\\\"),
            (b"\\A", b"\\\\A"),
            (b"A\\B", b"A\\\\B"),
            (b"?", b"?"),
            (b"\"\\", b"\\\"\\\\"),
            (b"\\\"", b"\\\\\\\""),
            (b"\"\\\"", b"\\\"\\\\\\\""),
            (b"\"\"\"", b"\\\"\\\"\\\""),
            (b"\\\\\\", b"\\\\\\\\\\\\"),
        ]);
    }

    #[test]
    fn string_escape_control() {
        test_escape_words(&[
            (b"\n", b"\\n"),
            (b"\r", b"\\r"),
            (b"\t", b"\\t"),
            (b"\x07", b"\\a"),
            (b"\x08", b"\\b"),
            (b"\x0c", b"\\f"),
            (b"A\n", b"A\\n"),
            (b"\nA", b"\\nA"),
            (b"\n\r\t\x07\x08\x0c", b"\\n\\r\\t\\a\\b\\f"),
            (b"\n_\r_\t_\x07_\x08_\x0c", b"\\n_\\r_\\t_\\a_\\b_\\f"),
            (
                b"\n\\\r\\\t\\\x07\\\x08\\\x0c",
                b"\\n\\\\\\r\\\\\\t\\\\\\a\\\\\\b\\\\\\f",
            ),
        ]);
    }

    #[test]
    fn string_escape_truncate() {
        let cases: &[(&[u8], &[u8], usize)] = &[
            (b"A", b"", 1),
            (b"AB", b"AB", 3),
            (b"AB", b"A", 2),
            (b"\n", b"\\n", 3),
            (b"\n", b"", 2),
            (b"A\n", b"A\\n", 4),
            (b"A\n", b"A", 3),
            (b"\nA", b"\\n", 3),
            (b"\n\n\n", b"\\n\\n\\n", 7),
            (b"\n\n\n", b"\\n\\n", 6),
            (b"\n\n\n", b"\\n\\n", 5),
            (b"\n\n\n", b"\\n", 4),
            (b"\n\n\n", b"\\n", 3),
            (b"\n\n\n", b"", 2),
            (b"\n\n\n", b"", 1),
            (b"\"", b"\\\"", 3),
            (b"\"", b"", 2),
            (b"A\"", b"A\\\"", 4),
            (b"A\"", b"A", 3),
        ];
        for &(src, expect, dst_maxncpy) in cases {
            let mut dst = vec![0u8; dst_maxncpy + 1];
            dst[dst_maxncpy] = 0xff;
            let len = str_escape(&mut dst[..dst_maxncpy], src);
            assert_eq!(len, cstr(&dst).len());
            assert_eq!(cstr(&dst), expect);
            assert_eq!(dst[dst_maxncpy], 0xff);
        }
    }

    #[test]
    fn string_escape_unescape_trailing_backslash() {
        let src: &[u8] = b"A\\n";
        let mut dst = [0u8; 8];
        let dst_len = str_unescape(&mut dst, &src[..2]);
        assert_eq!(cstr(&dst), b"A\\");
        assert_eq!(dst_len, 2);

        let mut dst = [0u8; 8];
        let (dst_len, is_complete) = str_unescape_ex(&mut dst, &src[..2]);
        assert_eq!(cstr(&dst), b"A\\");
        assert_eq!(dst_len, 2);
        assert!(is_complete);
    }

    #[test]
    fn string_escape_unescape_len() {
        let cases: &[(&[u8], &[u8], usize)] = &[
            (b"AB", b"AB", 2),
            (b"AB", b"A", 1),
            (b"AB", b"", 0),
            (b"A\\n", b"A\n", 3),
            (b"A\\n", b"A\\", 2),
        ];
        for &(src, expect, src_len) in cases {
            let mut dst = vec![0u8; src_len + 2];
            dst[src_len + 1] = 0xff;
            let len = str_unescape(&mut dst, &src[..src_len]);
            assert_eq!(len, cstr(&dst).len());
            assert_eq!(cstr(&dst), expect);
            assert_eq!(dst[src_len + 1], 0xff);
        }

        let mut dst = [0u8; 8];
        let (len, is_complete) = str_unescape_ex(&mut dst, &b"AB"[..1]);
        assert_eq!(cstr(&dst), b"A");
        assert_eq!(len, 1);
        assert!(is_complete);
    }

    #[test]
    fn bli_string_bounded_strcpy() {
        let mut s = [0u8; 8];
        strncpy(&mut s, b"Hello");
        assert_eq!(cstr(&s), b"Hello");

        let mut s = [0u8; 8];
        strncpy(&mut s, b"Hello, World!");
        assert_eq!(cstr(&s), b"Hello, ");
    }

    #[test]
    fn bli_string_starts_with() {
        assert!(str_startswith(b"ab", b"a"));
        assert!(!str_startswith(b"ab", b"b"));
        assert!(str_startswith(b"ab", b"ab"));
        assert!(str_startswith(b"ab", b""));
        assert!(str_startswith(b"", b""));
    }

    #[test]
    fn bli_string_ends_with() {
        assert!(str_endswith(b"ab", b"b"));
        assert!(!str_endswith(b"ab", b"a"));
        assert!(str_endswith(b"ab", b"ab"));
        assert!(str_endswith(b"ab", b""));
        assert!(str_endswith(b"", b""));
    }
}
