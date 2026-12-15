//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_string_utf8_test.cc`.
//!
//! Upstream commit: 7d892b4e. Status: written.
//! Self-contained: module wiring is absent, so a minimal local subject
//! implementation sufficient for these tests lives below, clearly marked.
//! Every gtest case from the original is ported as a Rust test function with
//! the same inputs and assertions; the invalid-byte stress table is
//! converted as data.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_string_utf8_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1741;

/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---------------------------------------------------------------------------
// Minimal local subject implementation (test support only).
// Byte-oriented RFC-3629 UTF-8 handling mirroring the original semantics:
// invalid bytes fall back to one byte / Latin-1 code points where the
// original does so.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod subject {
    pub const UTF8_MAX: usize = 4;
    pub const UTF8_ERR: u32 = u32::MAX;
    const REPLACEMENT: u32 = 0xfffd;

    pub fn cstr(buf: &[u8]) -> &[u8] {
        let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
        &buf[..end]
    }

    fn at(p: &[u8], i: usize) -> u8 {
        p.get(i).copied().unwrap_or(0)
    }

    fn utf8_char_compute_skip(c: u8) -> i32 {
        if c >= 192 {
            if c & 0xe0 == 0xc0 {
                return 2;
            }
            if c & 0xf0 == 0xe0 {
                return 3;
            }
            if c & 0xf8 == 0xf0 {
                return 4;
            }
        }
        1
    }

    /// Size of the sequence at `p`, -1 when invalid, 0 when `p_len` cuts
    /// off a sequence which may be valid.
    fn utf8_char_size_checked(p: &[u8], p_len: usize) -> i32 {
        let c = at(p, 0);
        if c < 0x80 {
            return 1;
        }
        if c < 0xc2 || c > 0xf4 {
            return -1;
        }
        if p_len < 2 {
            return 0;
        }
        let second = at(p, 1);
        if c < 0xe0 {
            return if (0x80..=0xbf).contains(&second) { 2 } else { -1 };
        }
        if c < 0xf0 {
            let second_min = if c == 0xe0 { 0xa0 } else { 0x80 };
            let second_max = if c == 0xed { 0x9f } else { 0xbf };
            if second < second_min || second > second_max {
                return -1;
            }
            if p_len < 3 {
                return 0;
            }
            return if at(p, 2) & 0xc0 == 0x80 { 3 } else { -1 };
        }
        let second_min = if c == 0xf0 { 0x90 } else { 0x80 };
        let second_max = if c == 0xf4 { 0x8f } else { 0xbf };
        if second < second_min || second > second_max {
            return -1;
        }
        if p_len < 3 {
            return 0;
        }
        if at(p, 2) & 0xc0 != 0x80 {
            return -1;
        }
        if p_len < 4 {
            return 0;
        }
        if at(p, 3) & 0xc0 == 0x80 { 4 } else { -1 }
    }

    fn utf8_char_compute_skip_or_error_with_mask(c: u8) -> (i32, u8) {
        if c < 128 {
            (1, 0x7f)
        } else if c & 0xe0 == 0xc0 {
            (2, 0x1f)
        } else if c & 0xf0 == 0xe0 {
            (3, 0x0f)
        } else if c & 0xf8 == 0xf0 {
            (4, 0x07)
        } else {
            (-1, 0)
        }
    }

    fn utf8_char_decode(p: &[u8], mask: u8, len: i32, err: u32) -> u32 {
        let mut result = (at(p, 0) & mask) as u32;
        for count in 1..len as usize {
            if at(p, count) & 0xc0 != 0x80 {
                return err;
            }
            result <<= 6;
            result |= (at(p, count) & 0x3f) as u32;
        }
        match len {
            2 => {
                if result >= 0x80 { result } else { err }
            }
            3 => {
                if result >= 0x800 && !(0xd800..=0xdfff).contains(&result) {
                    result
                } else {
                    err
                }
            }
            4 => {
                if (0x10000..=0x10ffff).contains(&result) {
                    result
                } else {
                    err
                }
            }
            _ => result,
        }
    }

    /// Index of the first invalid byte within `str_len`, or -1.
    pub fn str_utf8_invalid_byte(s: &[u8], str_len: usize) -> i64 {
        let mut p = 0usize;
        let mut remaining = str_len;
        while p < str_len {
            let c = s[p];
            let perr = p;
            if c == 0 {
                return perr as i64;
            }
            if c < 128 {
                p += 1;
                remaining -= 1;
                continue;
            }
            if c & 0xc0 != 0xc0 {
                return perr as i64;
            }
            if c > 0xf4 {
                return perr as i64;
            }
            let mut ab = utf8_char_compute_skip(c) - 1;
            if remaining <= ab as usize {
                return perr as i64;
            }
            p += 1;
            remaining -= 1;
            if s[p] & 0xc0 != 0x80 {
                return perr as i64;
            }
            match ab {
                1 => {
                    if c & 0x3e == 0 {
                        return perr as i64;
                    }
                    p += 1;
                    remaining -= 1;
                    continue;
                }
                2 => {
                    if c == 0xe0 && s[p] & 0x20 == 0 {
                        return perr as i64;
                    }
                    if c == 0xed && s[p] >= 0xa0 {
                        return perr as i64;
                    }
                }
                3 => {
                    if c == 0xf0 && s[p] & 0x30 == 0 {
                        return perr as i64;
                    }
                    if c == 0xf4 && s[p] >= 0x90 {
                        return perr as i64;
                    }
                }
                _ => {}
            }
            let mut bad = false;
            while ab > 1 {
                ab -= 1;
                p += 1;
                remaining -= 1;
                if s[p] & 0xc0 != 0x80 {
                    bad = true;
                    break;
                }
            }
            if bad {
                return perr as i64;
            }
            p += 1;
            remaining -= 1;
        }
        -1
    }

    pub fn str_utf8_invalid_strip(s: &mut [u8], str_len: usize) -> i32 {
        let mut dst = 0usize;
        let mut src = 0usize;
        loop {
            let bad = str_utf8_invalid_byte(&s[src..], str_len - src);
            if bad == -1 {
                break;
            }
            let bad = bad as usize;
            s.copy_within(src..src + bad, dst);
            dst += bad;
            src += bad + 1;
        }
        if dst != src {
            let count = str_len - src + 1;
            s.copy_within(src..src + count, dst);
        }
        (src - dst) as i32
    }

    pub fn str_utf8_invalid_substitute(s: &mut [u8], str_len: usize, substitute: u8) -> i32 {
        let mut offset = 0usize;
        let mut remaining = str_len;
        let mut tot = 0;
        loop {
            let bad = str_utf8_invalid_byte(&s[offset..], remaining);
            if bad == -1 {
                break;
            }
            let bad = bad as usize;
            s[offset + bad] = substitute;
            offset += bad + 1;
            remaining -= bad + 1;
            tot += 1;
        }
        tot
    }

    fn str_utf8_copy_max_bytes(dst: &mut [u8], src: &[u8], mut dst_maxncpy: usize) -> usize {
        let mut written = 0usize;
        let mut src_idx = 0usize;
        while dst_maxncpy > 0 {
            let mut utf8_size = 1usize;
            if at(src, src_idx) >= 0x80 {
                let size = utf8_char_size_checked(&src[src_idx..], dst_maxncpy);
                if size == 0 {
                    break;
                }
                utf8_size = size.max(1) as usize;
            }
            dst_maxncpy -= utf8_size;
            for _ in 0..utf8_size {
                let b = at(src, src_idx);
                dst[written] = b;
                if b == 0 {
                    return written;
                }
                written += 1;
                src_idx += 1;
            }
        }
        written
    }

    pub fn strncpy_utf8(dst: &mut [u8], src: &[u8]) {
        let dst_maxncpy = dst.len();
        let end = str_utf8_copy_max_bytes(dst, src, dst_maxncpy - 1);
        dst[end] = 0;
    }

    pub fn strncpy_utf8_rlen(dst: &mut [u8], src: &[u8]) -> usize {
        let dst_maxncpy = dst.len();
        let end = str_utf8_copy_max_bytes(dst, src, dst_maxncpy - 1);
        dst[end] = 0;
        end
    }

    pub fn str_utf8_as_unicode_or_error(p: &[u8]) -> u32 {
        let (len, mask) = utf8_char_compute_skip_or_error_with_mask(at(p, 0));
        if len == -1 {
            return UTF8_ERR;
        }
        utf8_char_decode(p, mask, len, UTF8_ERR)
    }

    pub fn str_utf8_as_unicode_step_or_error(p: &[u8], p_len: usize, index: &mut usize) -> u32 {
        let c = at(p, *index);
        let (len, mask) = utf8_char_compute_skip_or_error_with_mask(c);
        if len == -1 || *index + len as usize > p_len {
            return UTF8_ERR;
        }
        let result = utf8_char_decode(&p[*index..], mask, len, UTF8_ERR);
        if result == UTF8_ERR {
            return UTF8_ERR;
        }
        *index += len as usize;
        result
    }

    pub fn str_utf8_as_unicode_step_safe(p: &[u8], p_len: usize, index: &mut usize) -> u32 {
        let mut result = str_utf8_as_unicode_step_or_error(p, p_len, index);
        if result == UTF8_ERR {
            result = at(p, *index) as u32;
            *index += 1;
        }
        result
    }

    fn str_utf8_len(s: &[u8], str_len: usize) -> usize {
        let mut len = 0;
        let mut index = 0;
        while index < str_len {
            str_utf8_as_unicode_step_safe(s, str_len, &mut index);
            len += 1;
        }
        len
    }

    /// Returns (character count, byte length).
    pub fn strlen_utf8_ex(s: &[u8]) -> (usize, usize) {
        let str_len = cstr(s).len();
        (str_utf8_len(s, str_len), str_len)
    }

    pub fn strlen_utf8(s: &[u8]) -> usize {
        strlen_utf8_ex(s).0
    }

    /// Returns (character count, byte length within the bound).
    pub fn strnlen_utf8_ex(s: &[u8], strc_maxlen: usize) -> (usize, usize) {
        let mut strc_len = 0;
        while strc_len < strc_maxlen && at(s, strc_len) != 0 {
            strc_len += 1;
        }
        if strc_len == strc_maxlen && strc_len != 0 {
            let last = str_find_prev_char_utf8(s, strc_len);
            if utf8_char_size_checked(&s[last..], strc_len - last) == 0 {
                strc_len = last;
            }
        }
        (str_utf8_len(s, strc_len), strc_len)
    }

    pub fn strnlen_utf8(s: &[u8], strc_maxlen: usize) -> usize {
        strnlen_utf8_ex(s, strc_maxlen).0
    }

    fn str_utf8_truncate_at_size_unchecked(s: &mut [u8], str_size: usize) -> usize {
        let (_, trim) = strnlen_utf8_ex(s, str_size - 1);
        s[trim] = 0;
        trim
    }

    /// Formatted-copy equivalent for a single `%s` argument, returning the
    /// would-be length like the original non-`rlen` variant.
    pub fn snprintf_utf8(dst: &mut [u8], src: &[u8]) -> usize {
        let dst_maxncpy = dst.len();
        let formatted = cstr(src);
        let n = formatted.len();
        let copy = n.min(dst_maxncpy);
        dst[..copy].copy_from_slice(&formatted[..copy]);
        if n < dst_maxncpy {
            dst[n] = 0;
        } else {
            str_utf8_truncate_at_size_unchecked(dst, dst_maxncpy);
        }
        n
    }

    pub fn snprintf_utf8_rlen(dst: &mut [u8], src: &[u8]) -> usize {
        let dst_maxncpy = dst.len();
        let formatted = cstr(src);
        let mut n = formatted.len();
        let copy = n.min(dst_maxncpy);
        dst[..copy].copy_from_slice(&formatted[..copy]);
        if n < dst_maxncpy {
            dst[n] = 0;
        } else {
            n = str_utf8_truncate_at_size_unchecked(dst, dst_maxncpy);
        }
        n
    }

    pub fn str_utf8_size_or_error(p: &[u8]) -> i32 {
        utf8_char_size_checked(p, UTF8_MAX)
    }

    pub fn str_utf8_size_safe(p: &[u8]) -> i32 {
        str_utf8_size_or_error(p).max(1)
    }

    fn utf8_from_unicode_vars(mut c: u32) -> (u32, u8, usize) {
        if (0xd800..=0xdfff).contains(&c) || c > 0x10ffff {
            c = REPLACEMENT;
        }
        if c < 0x80 {
            (c, 0, 1)
        } else if c < 0x800 {
            (c, 0xc0, 2)
        } else if c < 0x10000 {
            (c, 0xe0, 3)
        } else {
            (c, 0xf0, 4)
        }
    }

    pub fn str_utf8_from_unicode_len(c: u32) -> usize {
        utf8_from_unicode_vars(c).2
    }

    pub fn str_utf8_from_unicode(c: u32, dst: &mut [u8]) -> usize {
        let (mut c, first, len) = utf8_from_unicode_vars(c);
        if dst.len() < len {
            for b in dst.iter_mut() {
                *b = 0;
            }
            return dst.len();
        }
        for i in (1..len).rev() {
            dst[i] = ((c & 0x3f) | 0x80) as u8;
            c >>= 6;
        }
        dst[0] = (c as u8) | first;
        len
    }

    pub fn str_utf8_as_utf32(dst: &mut [u32], src: &[u8], dst_maxncpy: usize) -> usize {
        let maxlen = dst_maxncpy - 1;
        let src_len = cstr(src).len();
        let mut len = 0;
        let mut index = 0;
        while index < src_len && len != maxlen {
            dst[len] = str_utf8_as_unicode_step_safe(src, src_len, &mut index);
            len += 1;
        }
        dst[len] = 0;
        len
    }

    pub fn str_utf32_as_utf8(dst: &mut [u8], src: &[u32]) -> usize {
        let dst_len_max = dst.len() - 1;
        let mut len = 0;
        for &cp in src {
            if cp == 0 || len >= dst_len_max {
                break;
            }
            len += str_utf8_from_unicode(cp, &mut dst[len..dst_len_max]);
        }
        dst[len] = 0;
        while len > 0 && dst[len - 1] == 0 {
            len -= 1;
        }
        len
    }

    pub fn str_utf32_as_utf8_len(src: &[u32]) -> usize {
        let mut len = 0;
        for &cp in src {
            if cp == 0 {
                break;
            }
            len += str_utf8_from_unicode_len(cp);
        }
        len
    }

    pub fn str_utf32_char_is_valid(codepoint: u32) -> bool {
        codepoint < 0xd800 || (codepoint > 0xdfff && codepoint <= 0x10ffff)
    }

    /// Byte index of the start of the character before `p` (start is 0).
    pub fn str_find_prev_char_utf8(s: &[u8], p: usize) -> usize {
        if p > 0 {
            let mut i = p - 1;
            while i > 0 {
                if s[i] & 0xc0 != 0x80 {
                    return i;
                }
                i -= 1;
            }
            return 0;
        }
        p
    }

    fn str_find_next_char_utf8(s: &[u8], p: usize, str_end: usize) -> usize {
        if p < str_end && at(s, p) != 0 {
            let mut i = p + 1;
            while i < str_end && at(s, i) & 0xc0 == 0x80 {
                i += 1;
            }
            return i;
        }
        p
    }

    pub fn str_utf8_offset_to_index(s: &[u8], str_len: usize, offset_target: i32) -> i32 {
        let target = offset_target as usize;
        let mut offset = 0;
        let mut index = 0;
        while offset < str_len && offset < target {
            str_utf8_as_unicode_step_safe(s, str_len, &mut offset);
            index += 1;
        }
        index
    }

    pub fn str_utf8_offset_from_index(s: &[u8], str_len: usize, index_target: i32) -> i32 {
        let mut offset = 0;
        let mut index = 0;
        while offset < str_len && index < index_target {
            str_utf8_as_unicode_step_safe(s, str_len, &mut offset);
            index += 1;
        }
        offset as i32
    }

    /// Width used by cursor stepping: 0 for combining marks, -1 for
    /// control characters, 1 or 2 otherwise. Only the zero / non-zero
    /// distinction is exercised by these tests, so the combining ranges
    /// cover the common blocks rather than the full width table.
    pub fn wcwidth_or_error(ucs: u32) -> i32 {
        if ucs >= 0xf0000 || (0xe000..0xf8ff).contains(&ucs) || (0x1f300..0x1fbff).contains(&ucs) {
            return 2;
        }
        if ucs == 0 {
            return 0;
        }
        if ucs < 0x20 || (0x7f..0xa0).contains(&ucs) {
            return -1;
        }
        const COMBINING: &[(u32, u32)] = &[
            (0x0300, 0x036f),
            (0x0483, 0x0489),
            (0x0591, 0x05bd),
            (0x064b, 0x0652),
            (0x0670, 0x0670),
            (0x06d6, 0x06dc),
            (0x0e31, 0x0e3a),
            (0x0e47, 0x0e4e),
            (0x1ab0, 0x1aff),
            (0x1dc0, 0x1dff),
            (0x20d0, 0x20ff),
            (0x3099, 0x309a),
            (0xfe00, 0xfe0f),
            (0xfe20, 0xfe2f),
        ];
        if COMBINING.iter().any(|&(lo, hi)| (lo..=hi).contains(&ucs)) {
            return 0;
        }
        1
    }

    pub fn str_utf8_char_width_or_error(p: &[u8]) -> i32 {
        let unicode = str_utf8_as_unicode_or_error(p);
        if unicode == UTF8_ERR {
            return -1;
        }
        wcwidth_or_error(unicode)
    }

    pub fn str_cursor_step_next_utf32(s: &[u32], str_maxlen: usize, pos: &mut i32) -> bool {
        if *pos >= str_maxlen as i32 {
            return false;
        }
        loop {
            *pos += 1;
            if !((*pos as usize) < str_maxlen
                && s[*pos as usize] != 0
                && wcwidth_or_error(s[*pos as usize]) == 0)
            {
                break;
            }
        }
        true
    }

    pub fn str_cursor_step_prev_utf32(s: &[u32], _str_maxlen: usize, pos: &mut i32) -> bool {
        if *pos <= 0 {
            return false;
        }
        loop {
            *pos -= 1;
            if !(*pos > 0 && wcwidth_or_error(s[*pos as usize]) == 0) {
                break;
            }
        }
        true
    }

    pub fn str_cursor_step_next_utf8(s: &[u8], str_maxlen: usize, pos: &mut i32) -> bool {
        if *pos >= str_maxlen as i32 {
            return false;
        }
        let str_end = str_maxlen + 1;
        let str_pos = *pos as usize;
        let mut str_next = str_pos;
        loop {
            str_next = str_find_next_char_utf8(s, str_next, str_end);
            if !(str_next < str_end
                && at(s, str_next) != 0
                && str_utf8_char_width_or_error(&s[str_next..]) == 0)
            {
                break;
            }
        }
        *pos += (str_next - str_pos) as i32;
        *pos = (*pos).min(str_maxlen as i32);
        true
    }

    pub fn str_cursor_step_prev_utf8(s: &[u8], str_maxlen: usize, pos: &mut i32) -> bool {
        if *pos > 0 && *pos <= str_maxlen as i32 {
            let str_pos = *pos as usize;
            let mut str_prev = str_pos;
            loop {
                str_prev = str_find_prev_char_utf8(s, str_prev);
                if !(str_prev > 0 && str_utf8_char_width_or_error(&s[str_prev..]) == 0) {
                    break;
                }
            }
            *pos -= (str_pos - str_prev) as i32;
            return true;
        }
        false
    }

    /// Deterministic generator matching the original seeded byte source.
    pub struct Rng {
        x: u64,
    }

    impl Rng {
        pub fn new(seed: u32) -> Self {
            Rng {
                x: ((seed as u64) << 16) | 0x330e,
            }
        }
        fn step(&mut self) {
            self.x = (0x5deece66du64.wrapping_mul(self.x) + 0xb) & 0x0000_ffff_ffff_ffff;
        }
        pub fn get_char_n(&mut self, bytes: &mut [u8]) {
            let rand_stride = 6usize;
            let (trim_len, last_len) = if bytes.len() > rand_stride {
                let last = bytes.len() % rand_stride;
                (bytes.len() - last, last)
            } else {
                (0, bytes.len())
            };
            let mut i = 0;
            while i != trim_len {
                let data = self.x.to_le_bytes();
                for &b in &data[..rand_stride] {
                    bytes[i] = b;
                    i += 1;
                }
                self.step();
            }
            if last_len > 0 {
                let data = self.x.to_le_bytes();
                for &b in &data[..last_len] {
                    bytes[i] = b;
                    i += 1;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::subject::*;

    const STR_MB_ALPHA_1: &[u8] = b"\x41";
    const STR_MB_ALPHA_2: &[u8] = b"\xc2\xaa";
    const STR_MB_ALPHA_3: &[u8] = b"\xe0\xa0\x80";
    const STR_MB_ALPHA_4: &[u8] = b"\xf0\x90\x80\x80";
    const STR_MB_ALPHA_1_TO_4: &[u8] = b"\x41\xc2\xaa\xe0\xa0\x80\xf0\x90\x80\x80";

    // Each row: 79-byte input, expected stripped result, expected error count.
    const UTF8_INVALID_TESTS: &[(&[u8], &[u8], i32)] = &[
        (b"You should see the Greek word 'kosme':       \"\xce\xba\xe1\xbd\xb9\xcf\x83\xce\xbc\xce\xb5\"                    |", b"You should see the Greek word 'kosme':       \"\xce\xba\xe1\xbd\xb9\xcf\x83\xce\xbc\xce\xb5\"                    |", 0),
        (b"2.1.1  1 byte  (U-00000000):        \"\x00\"                                       |", b"2.1.1  1 byte  (U-00000000):        \"\"                                       |", 1),
        (b"2.1.2  2 bytes (U-00000080):        \"\xc2\x80\"                                      |", b"2.1.2  2 bytes (U-00000080):        \"\xc2\x80\"                                      |", 0),
        (b"2.1.3  3 bytes (U-00000800):        \"\xe0\xa0\x80\"                                     |", b"2.1.3  3 bytes (U-00000800):        \"\xe0\xa0\x80\"                                     |", 0),
        (b"2.1.4  4 bytes (U-00010000):        \"\xf0\x90\x80\x80\"                                    |", b"2.1.4  4 bytes (U-00010000):        \"\xf0\x90\x80\x80\"                                    |", 0),
        (b"2.1.5  5 bytes (U-00200000):        \"\xf8\x88\x80\x80\x80\"                                   |", b"2.1.5  5 bytes (U-00200000):        \"\"                                   |", 5),
        (b"2.1.6  6 bytes (U-04000000):        \"\xfc\x84\x80\x80\x80\x80\"                                  |", b"2.1.6  6 bytes (U-04000000):        \"\"                                  |", 6),
        (b"2.2.1  1 byte  (U-0000007F):        \"\x7f\"                                       |", b"2.2.1  1 byte  (U-0000007F):        \"\x7f\"                                       |", 0),
        (b"2.2.2  2 bytes (U-000007FF):        \"\xdf\xbf\"                                      |", b"2.2.2  2 bytes (U-000007FF):        \"\xdf\xbf\"                                      |", 0),
        (b"2.2.3  3 bytes (U-0000FFFF):        \"\xef\xbf\xbf\"                                     |", b"2.2.3  3 bytes (U-0000FFFF):        \"\xef\xbf\xbf\"                                     |", 0),
        (b"2.2.4  4 bytes (U-001FFFFF):        \"\xf7\xbf\xbf\xbf\"                                    |", b"2.2.4  4 bytes (U-001FFFFF):        \"\"                                    |", 4),
        (b"2.2.5  5 bytes (U-03FFFFFF):        \"\xfb\xbf\xbf\xbf\xbf\"                                   |", b"2.2.5  5 bytes (U-03FFFFFF):        \"\"                                   |", 5),
        (b"2.2.6  6 bytes (U-7FFFFFFF):        \"\xfd\xbf\xbf\xbf\xbf\xbf\"                                  |", b"2.2.6  6 bytes (U-7FFFFFFF):        \"\"                                  |", 6),
        (b"2.3.1  U-0000D7FF = ed 9f bf = \"\xed\x9f\xbf\"                                          |", b"2.3.1  U-0000D7FF = ed 9f bf = \"\xed\x9f\xbf\"                                          |", 0),
        (b"2.3.2  U-0000E000 = ee 80 80 = \"\xee\x80\x80\"                                          |", b"2.3.2  U-0000E000 = ee 80 80 = \"\xee\x80\x80\"                                          |", 0),
        (b"2.3.3  U-0000FFFD = ef bf bd = \"\xef\xbf\xbd\"                                          |", b"2.3.3  U-0000FFFD = ef bf bd = \"\xef\xbf\xbd\"                                          |", 0),
        (b"2.3.4  U-0010FFFF = f4 8f bf bf = \"\xf4\x8f\xbf\xbf\"                                      |", b"2.3.4  U-0010FFFF = f4 8f bf bf = \"\xf4\x8f\xbf\xbf\"                                      |", 0),
        (b"2.3.5  U-00110000 = f4 90 80 80 = \"\xf4\x90\x80\x80\"                                      |", b"2.3.5  U-00110000 = f4 90 80 80 = \"\"                                      |", 4),
        (b"3.1.1  First continuation byte 0x80: \"\x80\"                                      |", b"3.1.1  First continuation byte 0x80: \"\"                                      |", 1),
        (b"3.1.2  Last  continuation byte 0xbf: \"\xbf\"                                      |", b"3.1.2  Last  continuation byte 0xbf: \"\"                                      |", 1),
        (b"3.1.3  2 continuation bytes: \"\x80\xbf\"                                             |", b"3.1.3  2 continuation bytes: \"\"                                             |", 2),
        (b"3.1.4  3 continuation bytes: \"\x80\xbf\x80\"                                            |", b"3.1.4  3 continuation bytes: \"\"                                            |", 3),
        (b"3.1.5  4 continuation bytes: \"\x80\xbf\x80\xbf\"                                           |", b"3.1.5  4 continuation bytes: \"\"                                           |", 4),
        (b"3.1.6  5 continuation bytes: \"\x80\xbf\x80\xbf\x80\"                                          |", b"3.1.6  5 continuation bytes: \"\"                                          |", 5),
        (b"3.1.7  6 continuation bytes: \"\x80\xbf\x80\xbf\x80\xbf\"                                         |", b"3.1.7  6 continuation bytes: \"\"                                         |", 6),
        (b"3.1.8  7 continuation bytes: \"\x80\xbf\x80\xbf\x80\xbf\x80\"                                        |", b"3.1.8  7 continuation bytes: \"\"                                        |", 7),
        (b"3.1.9      \"\x80\x81\x82\x83\x84\x85\x86\x87\x88\x89\x8a\x8b\x8c\x8d\x8e\x8f\x90\x91\x92\x93\x94\x95\x96\x97\x98\x99\x9a\x9b\x9c\x9d\x9e\x9f\xa0\xa1\xa2\xa3\xa4\xa5\xa6\xa7\xa8\xa9\xaa\xab\xac\xad\xae\xaf\xb0\xb1\xb2\xb3\xb4\xb5\xb6\xb7\xb8\xb9\xba\xbb\xbc\xbd\xbe\xbf\" |", b"3.1.9      \"\" |", 64),
        (b"3.2.1      \"\xc0 \xc1 \xc2 \xc3 \xc4 \xc5 \xc6 \xc7 \xc8 \xc9 \xca \xcb \xcc \xcd \xce \xcf \xd0 \xd1 \xd2 \xd3 \xd4 \xd5 \xd6 \xd7 \xd8 \xd9 \xda \xdb \xdc \xdd \xde \xdf \" |", b"3.2.1      \"                                \" |", 32),
        (b"3.2.2      \"\xe0 \xe1 \xe2 \xe3 \xe4 \xe5 \xe6 \xe7 \xe8 \xe9 \xea \xeb \xec \xed \xee \xef \"                                 |", b"3.2.2      \"                \"                                 |", 16),
        (b"3.2.3      \"\xf0 \xf1 \xf2 \xf3 \xf4 \xf5 \xf6 \xf7 \"                                                 |", b"3.2.3      \"        \"                                                 |", 8),
        (b"3.2.4      \"\xf8 \xf9 \xfa \xfb \"                                                         |", b"3.2.4      \"    \"                                                         |", 4),
        (b"3.2.4      \"\xfc \xfd \"                                                             |", b"3.2.4      \"  \"                                                             |", 2),
        (b"3.3.1  2-byte sequence with last byte missing (U+0000):     \"\xc0\"               |", b"3.3.1  2-byte sequence with last byte missing (U+0000):     \"\"               |", 1),
        (b"3.3.2  3-byte sequence with last byte missing (U+0000):     \"\xe0\x80\"              |", b"3.3.2  3-byte sequence with last byte missing (U+0000):     \"\"              |", 2),
        (b"3.3.3  4-byte sequence with last byte missing (U+0000):     \"\xf0\x80\x80\"             |", b"3.3.3  4-byte sequence with last byte missing (U+0000):     \"\"             |", 3),
        (b"3.3.4  5-byte sequence with last byte missing (U+0000):     \"\xf8\x80\x80\x80\"            |", b"3.3.4  5-byte sequence with last byte missing (U+0000):     \"\"            |", 4),
        (b"3.3.5  6-byte sequence with last byte missing (U+0000):     \"\xfc\x80\x80\x80\x80\"           |", b"3.3.5  6-byte sequence with last byte missing (U+0000):     \"\"           |", 5),
        (b"3.3.6  2-byte sequence with last byte missing (U-000007FF): \"\xdf\"               |", b"3.3.6  2-byte sequence with last byte missing (U-000007FF): \"\"               |", 1),
        (b"3.3.7  3-byte sequence with last byte missing (U-0000FFFF): \"\xef\xbf\"              |", b"3.3.7  3-byte sequence with last byte missing (U-0000FFFF): \"\"              |", 2),
        (b"3.3.8  4-byte sequence with last byte missing (U-001FFFFF): \"\xf7\xbf\xbf\"             |", b"3.3.8  4-byte sequence with last byte missing (U-001FFFFF): \"\"             |", 3),
        (b"3.3.9  5-byte sequence with last byte missing (U-03FFFFFF): \"\xfb\xbf\xbf\xbf\"            |", b"3.3.9  5-byte sequence with last byte missing (U-03FFFFFF): \"\"            |", 4),
        (b"3.3.10 6-byte sequence with last byte missing (U-7FFFFFFF): \"\xfd\xbf\xbf\xbf\xbf\"           |", b"3.3.10 6-byte sequence with last byte missing (U-7FFFFFFF): \"\"           |", 5),
        (b"3.4      \"\xc0\xe0\x80\xf0\x80\x80\xf8\x80\x80\x80\xfc\x80\x80\x80\x80\xdf\xef\xbf\xf7\xbf\xbf\xfb\xbf\xbf\xbf\xfd\xbf\xbf\xbf\xbf\"                                     |", b"3.4      \"\"                                     |", 30),
        (b"3.5.1  fe = \"\xfe\"                                                               |", b"3.5.1  fe = \"\"                                                               |", 1),
        (b"3.5.2  ff = \"\xff\"                                                               |", b"3.5.2  ff = \"\"                                                               |", 1),
        (b"3.5.3  fe fe ff ff = \"\xfe\xfe\xff\xff\"                                                   |", b"3.5.3  fe fe ff ff = \"\"                                                   |", 4),
        (b"4.1.1  U+002F     = c0 af             = \"\xc0\xaf\"                                  |", b"4.1.1  U+002F     = c0 af             = \"\"                                  |", 2),
        (b"4.1.2  U+002F     = e0 80 af          = \"\xe0\x80\xaf\"                                 |", b"4.1.2  U+002F     = e0 80 af          = \"\"                                 |", 3),
        (b"4.1.3  U+002F     = f0 80 80 af       = \"\xf0\x80\x80\xaf\"                                |", b"4.1.3  U+002F     = f0 80 80 af       = \"\"                                |", 4),
        (b"4.1.4  U+002F     = f8 80 80 80 af    = \"\xf8\x80\x80\x80\xaf\"                               |", b"4.1.4  U+002F     = f8 80 80 80 af    = \"\"                               |", 5),
        (b"4.1.5  U+002F     = fc 80 80 80 80 af = \"\xfc\x80\x80\x80\x80\xaf\"                              |", b"4.1.5  U+002F     = fc 80 80 80 80 af = \"\"                              |", 6),
        (b"4.2.1  U-0000007F = c1 bf             = \"\xc1\xbf\"                                  |", b"4.2.1  U-0000007F = c1 bf             = \"\"                                  |", 2),
        (b"4.2.2  U-000007FF = e0 9f bf          = \"\xe0\x9f\xbf\"                                 |", b"4.2.2  U-000007FF = e0 9f bf          = \"\"                                 |", 3),
        (b"4.2.3  U-0000FFFF = f0 8f bf bf       = \"\xf0\x8f\xbf\xbf\"                                |", b"4.2.3  U-0000FFFF = f0 8f bf bf       = \"\"                                |", 4),
        (b"4.2.4  U-001FFFFF = f8 87 bf bf bf    = \"\xf8\x87\xbf\xbf\xbf\"                               |", b"4.2.4  U-001FFFFF = f8 87 bf bf bf    = \"\"                               |", 5),
        (b"4.2.5  U+0000     = fc 83 bf bf bf bf = \"\xfc\x83\xbf\xbf\xbf\xbf\"                              |", b"4.2.5  U+0000     = fc 83 bf bf bf bf = \"\"                              |", 6),
        (b"4.3.1  U+0000     = c0 80             = \"\xc0\x80\"                                  |", b"4.3.1  U+0000     = c0 80             = \"\"                                  |", 2),
        (b"4.3.2  U+0000     = e0 80 80          = \"\xe0\x80\x80\"                                 |", b"4.3.2  U+0000     = e0 80 80          = \"\"                                 |", 3),
        (b"4.3.3  U+0000     = f0 80 80 80       = \"\xf0\x80\x80\x80\"                                |", b"4.3.3  U+0000     = f0 80 80 80       = \"\"                                |", 4),
        (b"4.3.4  U+0000     = f8 80 80 80 80    = \"\xf8\x80\x80\x80\x80\"                               |", b"4.3.4  U+0000     = f8 80 80 80 80    = \"\"                               |", 5),
        (b"4.3.5  U+0000     = fc 80 80 80 80 80 = \"\xfc\x80\x80\x80\x80\x80\"                              |", b"4.3.5  U+0000     = fc 80 80 80 80 80 = \"\"                              |", 6),
        (b"5.1.1  U+D800 = ed a0 80 = \"\xed\xa0\x80\"                                              |", b"5.1.1  U+D800 = ed a0 80 = \"\"                                              |", 3),
        (b"5.1.2  U+DB7F = ed ad bf = \"\xed\xad\xbf\"                                              |", b"5.1.2  U+DB7F = ed ad bf = \"\"                                              |", 3),
        (b"5.1.3  U+DB80 = ed ae 80 = \"\xed\xae\x80\"                                              |", b"5.1.3  U+DB80 = ed ae 80 = \"\"                                              |", 3),
        (b"5.1.4  U+DBFF = ed af bf = \"\xed\xaf\xbf\"                                              |", b"5.1.4  U+DBFF = ed af bf = \"\"                                              |", 3),
        (b"5.1.5  U+DC00 = ed b0 80 = \"\xed\xb0\x80\"                                              |", b"5.1.5  U+DC00 = ed b0 80 = \"\"                                              |", 3),
        (b"5.1.6  U+DF80 = ed be 80 = \"\xed\xbe\x80\"                                              |", b"5.1.6  U+DF80 = ed be 80 = \"\"                                              |", 3),
        (b"5.1.7  U+DFFF = ed bf bf = \"\xed\xbf\xbf\"                                              |", b"5.1.7  U+DFFF = ed bf bf = \"\"                                              |", 3),
        (b"5.2.1  U+D800 U+DC00 = ed a0 80 ed b0 80 = \"\xed\xa0\x80\xed\xb0\x80\"                           |", b"5.2.1  U+D800 U+DC00 = ed a0 80 ed b0 80 = \"\"                           |", 6),
        (b"5.2.2  U+D800 U+DFFF = ed a0 80 ed bf bf = \"\xed\xa0\x80\xed\xbf\xbf\"                           |", b"5.2.2  U+D800 U+DFFF = ed a0 80 ed bf bf = \"\"                           |", 6),
        (b"5.2.3  U+DB7F U+DC00 = ed ad bf ed b0 80 = \"\xed\xad\xbf\xed\xb0\x80\"                           |", b"5.2.3  U+DB7F U+DC00 = ed ad bf ed b0 80 = \"\"                           |", 6),
        (b"5.2.4  U+DB7F U+DFFF = ed ad bf ed bf bf = \"\xed\xad\xbf\xed\xbf\xbf\"                           |", b"5.2.4  U+DB7F U+DFFF = ed ad bf ed bf bf = \"\"                           |", 6),
        (b"5.2.5  U+DB80 U+DC00 = ed ae 80 ed b0 80 = \"\xed\xae\x80\xed\xb0\x80\"                           |", b"5.2.5  U+DB80 U+DC00 = ed ae 80 ed b0 80 = \"\"                           |", 6),
        (b"5.2.6  U+DB80 U+DFFF = ed ae 80 ed bf bf = \"\xed\xae\x80\xed\xbf\xbf\"                           |", b"5.2.6  U+DB80 U+DFFF = ed ae 80 ed bf bf = \"\"                           |", 6),
        (b"5.2.7  U+DBFF U+DC00 = ed af bf ed b0 80 = \"\xed\xaf\xbf\xed\xb0\x80\"                           |", b"5.2.7  U+DBFF U+DC00 = ed af bf ed b0 80 = \"\"                           |", 6),
        (b"5.2.8  U+DBFF U+DFFF = ed af bf ed bf bf = \"\xed\xaf\xbf\xed\xbf\xbf\"                           |", b"5.2.8  U+DBFF U+DFFF = ed af bf ed bf bf = \"\"                           |", 6),
        (b"5.3.1  U+FFFE = ef bf be = \"\xef\xbf\xbe\"                                              |", b"5.3.1  U+FFFE = ef bf be = \"\xef\xbf\xbe\"                                              |", 0),
        (b"5.3.2  U+FFFF = ef bf bf = \"\xef\xbf\xbf\"                                              |", b"5.3.2  U+FFFF = ef bf bf = \"\xef\xbf\xbf\"                                              |", 0),
    ];

    #[test]
    fn string_utf8_invalid_bytes_strip() {
        for &(tst, tst_stripped, errors_num) in UTF8_INVALID_TESTS {
            let mut buff = [0u8; 80];
            buff[..79].copy_from_slice(tst);
            let errors_found_num = str_utf8_invalid_strip(&mut buff, 79);
            assert_eq!(errors_found_num, errors_num);
            assert_eq!(cstr(&buff), tst_stripped);
        }
    }

    #[test]
    fn string_utf8_invalid_bytes_substitute() {
        for &(tst, _, errors_num) in UTF8_INVALID_TESTS {
            let mut buff = [0u8; 80];
            buff[..79].copy_from_slice(tst);
            let errors_found_num = str_utf8_invalid_substitute(&mut buff, 79, b'?');
            assert_eq!(errors_found_num, errors_num);
            assert_eq!(str_utf8_invalid_byte(&buff, 79), -1);
            assert_eq!(cstr(&buff).len(), 79);
        }
    }

    #[test]
    fn string_utf8_invalid_bytes_substitute_patterns() {
        let cases: &[(&[u8], i32, &[u8])] = &[
            (b"\x00", 0, b""),
            (b"A\x00", 0, b"A"),
            (b"\xff\x00", 1, b"?"),
            (b"\xe0\xef\x00", 2, b"??"),
            (b"\xe0A\x00", 1, b"?A"),
            (b"A\xef\x00", 1, b"A?"),
            (b"\xe0A\xed\x00", 2, b"?A?"),
            (b"\xf5\x80\x80\x80\x00", 4, b"????"),
            (b"\xf6\x80\x80\x80\x00", 4, b"????"),
            (b"\xed\xa0\x81\x00", 3, b"???"),
            (b"\xed\xbf\xbe\x00", 3, b"???"),
        ];
        for &(src, expected_error_count, expected_str) in cases {
            let mut buff = src.to_vec();
            let len = cstr(&buff).len();
            assert_eq!(
                str_utf8_invalid_substitute(&mut buff, len, b'?'),
                expected_error_count
            );
            assert_eq!(cstr(&buff), expected_str);
        }
    }

    #[test]
    fn string_string_n_len_utf8() {
        assert_eq!(strnlen_utf8(b"", 0), 0);
        assert_eq!(strnlen_utf8(b"", 1), 0);
        assert_eq!(strnlen_utf8(STR_MB_ALPHA_4, 4), 1);
        {
            let s: &[u8] = b"A\xf0";
            assert_eq!(strnlen_utf8(s, s.len() + 1), 2);
        }
        {
            let (nchars, len_bytes) = strnlen_utf8_ex(b"A\xc3\xb1", 2);
            assert_eq!(nchars, 1);
            assert_eq!(len_bytes, 1);
        }
        {
            let (nchars, len_bytes) = strnlen_utf8_ex(b"\xe2AB", 2);
            assert_eq!(nchars, 2);
            assert_eq!(len_bytes, 2);
            let (nchars, len_bytes) = strnlen_utf8_ex(b"\xf0\x9fAB", 3);
            assert_eq!(nchars, 3);
            assert_eq!(len_bytes, 3);
        }
        {
            let (nchars, len_bytes) = strnlen_utf8_ex(b"A\xe2\x98", 3);
            assert_eq!(nchars, 1);
            assert_eq!(len_bytes, 1);
            assert_eq!(strlen_utf8(b"A\xe2\x98"), 3);
        }
    }

    #[test]
    fn string_string_n_len_utf8_truncate_max_len() {
        let cases: &[(usize, usize, usize)] = &[
            (0, 0, 0),
            (1, 1, 1),
            (2, 1, 1),
            (3, 2, 3),
            (4, 2, 3),
            (5, 2, 3),
            (6, 3, 6),
            (7, 3, 6),
            (8, 3, 6),
            (9, 3, 6),
            (10, 4, 10),
            (11, 4, 10),
        ];
        for &(maxlen, expect_nchars, expect_len_bytes) in cases {
            let (nchars, len_bytes) = strnlen_utf8_ex(STR_MB_ALPHA_1_TO_4, maxlen);
            assert_eq!(nchars, expect_nchars);
            assert_eq!(len_bytes, expect_len_bytes);
        }
    }

    #[test]
    fn string_string_n_len_utf8_no_nil() {
        let s: &[u8] = b"ABC";
        let (nchars, len_bytes) = strnlen_utf8_ex(s, s.len());
        assert_eq!(nchars, 3);
        assert_eq!(len_bytes, 3);
    }

    #[test]
    fn string_string_n_len_utf8_incomplete() {
        let ref_str_len = STR_MB_ALPHA_1_TO_4.len();
        let cases: &[(usize, usize)] = &[
            (0, 0),
            (1, 1),
            (2, 2),
            (3, 2),
            (4, 3),
            (5, 4),
            (6, 3),
            (7, 4),
            (8, 5),
            (9, 6),
            (10, 4),
        ];
        for &(truncate_ofs, expect_nchars) in cases {
            let mut buf = [0u8; 11];
            buf[..10].copy_from_slice(STR_MB_ALPHA_1_TO_4);
            buf[truncate_ofs] = 0;
            let (nchars, buf_ofs) = strnlen_utf8_ex(&buf, ref_str_len);
            assert_eq!(nchars, expect_nchars);
            assert_eq!(buf_ofs, truncate_ofs);
            let (nchars, buf_ofs) = strlen_utf8_ex(&buf);
            assert_eq!(nchars, expect_nchars);
            assert_eq!(buf_ofs, truncate_ofs);
            let mut buf_utf32 = [0u32; 11];
            assert_eq!(
                str_utf8_as_utf32(&mut buf_utf32, &buf, 11),
                expect_nchars
            );
        }
    }

    #[test]
    fn string_string_n_len_utf8_bounded() {
        let (nchars, len_bytes) = strnlen_utf8_ex(b"\xe2\x82\xac", 2);
        assert_eq!(nchars, 0);
        assert_eq!(len_bytes, 0);
        let (nchars, len_bytes) = strnlen_utf8_ex(b"\xe2\x82\xac", 3);
        assert_eq!(nchars, 1);
        assert_eq!(len_bytes, 3);
        let (nchars, len_bytes) = strnlen_utf8_ex(b"\xe2\x41", 2);
        assert_eq!(nchars, 2);
        assert_eq!(len_bytes, 2);
        let (nchars, len_bytes) = strnlen_utf8_ex(b"\xf4\x90\x80\x80", 2);
        assert_eq!(nchars, 2);
        assert_eq!(len_bytes, 2);

        for s in [&b"\xe2\x82\xac"[..], &b"\xe2\x41"[..], &b"\xf4\x90\x80\x80"[..]] {
            for limit in 0..=s.len() {
                let mut dst = [0u8; 8];
                let (_, len_bytes) = strnlen_utf8_ex(s, limit);
                assert_eq!(strncpy_utf8_rlen(&mut dst[..limit + 1], s), len_bytes);
            }
        }
    }

    #[test]
    fn string_str_copy_utf8_ascii() {
        for src in [&b"a"[..], &b"abc"[..]] {
            let mut dst = vec![0xffu8; src.len() + 1];
            strncpy_utf8(&mut dst, src);
            assert_eq!(cstr(&dst).len(), dst.len() - 1);
            assert_eq!(cstr(&dst), src);
        }
    }

    #[test]
    fn string_str_copy_utf8_ascii_truncate() {
        // (maxncpy, src bytes without terminator)
        let cases: &[(usize, &[u8])] = &[(1, b""), (3, b"AAAA")];
        for &(maxncpy, src) in cases {
            // Original array holds exactly the listed bytes; the first
            // case lists a single null byte.
            let src_full: Vec<u8> = if src.is_empty() { vec![0] } else { src.to_vec() };
            let mut dst = vec![0xffu8; src_full.len()];
            strncpy_utf8(&mut dst[..maxncpy], &src_full);
            let len_expect = src_full.len().min(maxncpy) - 1;
            assert_eq!(cstr(&dst).len(), len_expect);
            assert_eq!(cstr(&dst), &src_full[..len_expect]);
        }
    }

    #[test]
    fn string_str_copy_utf8_truncate_encoding() {
        let cases: &[(i32, &[u8])] = &[
            (4, b"\xf0\x90\x80\x80"),
            (3, b"\xe0\xa0\x80"),
            (2, b"\xc2\x80"),
            (1, b"\x60"),
        ];
        for &(byte_size, src) in cases {
            assert_eq!(str_utf8_size_or_error(src), byte_size);
            let mut dst = vec![0xffu8; src.len() + 1];
            strncpy_utf8(&mut dst, src);
            assert_eq!(cstr(&dst).len(), dst.len() - 1);
            assert_eq!(cstr(&dst), src);
            let dst_len = dst.len();
            strncpy_utf8(&mut dst[..dst_len - 1], src);
            assert_eq!(cstr(&dst), b"");
        }
    }

    #[test]
    fn string_str_copy_utf8_truncate_encoding_multi() {
        let a1 = STR_MB_ALPHA_1;
        let a2 = STR_MB_ALPHA_2;
        let a3 = STR_MB_ALPHA_3;
        let a4 = STR_MB_ALPHA_4;
        let a2a2: &[u8] = b"\xc2\xaa\xc2\xaa";
        let a3a3: &[u8] = b"\xe0\xa0\x80\xe0\xa0\x80";
        let a4a4: &[u8] = b"\xf0\x90\x80\x80\xf0\x90\x80\x80";
        let cases: &[(&[u8], &[u8], usize)] = &[
            (a1, a1, 2),
            (a1, b"", 1),
            (a2, a2, 3),
            (a2, b"", 2),
            (a2, b"", 1),
            (a3, a3, 4),
            (a3, b"", 3),
            (a3, b"", 2),
            (a3, b"", 1),
            (a4, a4, 5),
            (a4, b"", 4),
            (a4, b"", 3),
            (a4, b"", 2),
            (a4, b"", 1),
            (a2a2, a2a2, 5),
            (a2a2, a2, 4),
            (a2a2, a2, 3),
            (a2, b"", 2),
            (a2, b"", 1),
            (a3a3, a3a3, 7),
            (a3a3, a3, 6),
            (a3a3, a3, 5),
            (a3a3, a3, 4),
            (a3a3, b"", 3),
            (a3a3, b"", 2),
            (a3a3, b"", 1),
            (a4a4, a4a4, 9),
            (a4a4, a4, 8),
            (a4a4, a4, 7),
            (a4a4, a4, 6),
            (a4a4, a4, 5),
            (a4a4, b"", 4),
            (a4a4, b"", 3),
            (a4a4, b"", 2),
            (a4a4, b"", 1),
        ];
        for &(src, dst_expect, dst_maxncpy) in cases {
            let mut dst = vec![0u8; dst_maxncpy + 1];
            dst[dst_maxncpy] = 0xff;
            let len = strncpy_utf8_rlen(&mut dst[..dst_maxncpy], src);
            assert_eq!(len, cstr(&dst).len());
            assert_eq!(cstr(&dst), dst_expect);
            assert_eq!(dst[dst_maxncpy], 0xff);
        }
    }

    #[test]
    fn string_str_copy_utf8_terminate_encoding_early() {
        let cases: &[(i32, &[u8])] = &[
            (4, b"\xf0\x90\x80\x80"),
            (3, b"\xe0\xa0\x80"),
            (2, b"\xc2\x80"),
            (1, b"\x60"),
        ];
        for &(byte_size, src_bytes) in cases {
            let mut src = src_bytes.to_vec();
            src.push(0);
            assert_eq!(str_utf8_size_or_error(&src), byte_size);
            let mut dst = vec![0xffu8; src.len()];
            strncpy_utf8(&mut dst, &src);
            assert_eq!(cstr(&dst).len(), dst.len() - 1);
            assert_eq!(cstr(&dst), cstr(&src));
            for i in (2..src.len()).rev() {
                src[i] = 0;
                let mut dst = vec![0xffu8; src.len()];
                let dst_copied = strncpy_utf8_rlen(&mut dst, &src);
                assert_eq!(cstr(&dst), cstr(&src));
                assert_eq!(cstr(&dst).len(), i);
                assert_eq!(dst_copied, i);
            }
        }
    }

    fn str_utf8_as_utf32_expect(s: &[u8], expect: &[u32]) {
        let str_len = cstr(s).len();
        let (nchars, len_bytes) = strlen_utf8_ex(s);
        assert_eq!(nchars, expect.len());
        assert_eq!(len_bytes, str_len);
        let (nchars, len_bytes) = strnlen_utf8_ex(s, str_len + 1);
        assert_eq!(nchars, expect.len());
        assert_eq!(len_bytes, str_len);
        assert_eq!(
            str_utf8_offset_to_index(s, str_len, str_len as i32),
            expect.len() as i32
        );
        let guard = 0xffffffffu32;
        let mut dst = vec![guard; str_len + 2];
        let dst_len = str_utf8_as_utf32(&mut dst, s, str_len + 1);
        assert_eq!(dst_len, expect.len());
        assert_eq!(&dst[..dst_len], expect);
        assert_eq!(dst[dst_len], 0);
        assert_eq!(*dst.last().unwrap(), guard);
    }

    #[test]
    fn string_str_utf8_as_utf32() {
        str_utf8_as_utf32_expect(b"", &[]);
        str_utf8_as_utf32_expect(b"A\xc3\xb1", &[b'A' as u32, 0xf1]);
        str_utf8_as_utf32_expect(b"\xf0\x9f\x98\x80A", &[0x1f600, b'A' as u32]);
        str_utf8_as_utf32_expect(b"\xc3A", &[0xc3, b'A' as u32]);
        str_utf8_as_utf32_expect(b"\x80B", &[0x80, b'B' as u32]);
        str_utf8_as_utf32_expect(b"A\xe2\x98", &[b'A' as u32, 0xe2, 0x98]);
        str_utf8_as_utf32_expect(b"\xf0\x9fA", &[0xf0, 0x9f, b'A' as u32]);
        str_utf8_as_utf32_expect(b"\xf8A", &[0xf8, b'A' as u32]);
        str_utf8_as_utf32_expect(b"\xfc\x80A", &[0xfc, 0x80, b'A' as u32]);
        str_utf8_as_utf32_expect(b"\xc3\xc3\xb1", &[0xc3, 0xf1]);
        str_utf8_as_utf32_expect(b"\x80\x80\x80", &[0x80, 0x80, 0x80]);
        str_utf8_as_utf32_expect(b"\xff\xfeA", &[0xff, 0xfe, b'A' as u32]);

        let mut dst = [0u32; 3];
        assert_eq!(str_utf8_as_utf32(&mut dst, b"\x80\x80\x80\x80", 3), 2);
        assert_eq!(dst, [0x80, 0x80, 0]);
    }

    #[test]
    fn string_str_utf32_as_utf8_truncate() {
        let cases: &[(&[u32], &[u8], usize)] = &[
            (&[0x41], STR_MB_ALPHA_1, 2),
            (&[0x41], b"", 1),
            (&[0x41, 0x41], STR_MB_ALPHA_1, 2),
            (&[0xaa], STR_MB_ALPHA_2, 3),
            (&[0xaa], b"", 2),
            (&[0xaa], b"", 1),
            (&[0xaa, 0xaa], STR_MB_ALPHA_2, 4),
            (&[0xaa, 0xaa], STR_MB_ALPHA_2, 3),
            (&[0x800], STR_MB_ALPHA_3, 4),
            (&[0x800], b"", 3),
            (&[0x800, 0x800], STR_MB_ALPHA_3, 6),
            (&[0x800, 0x800], STR_MB_ALPHA_3, 4),
            (&[0x10000], STR_MB_ALPHA_4, 5),
            (&[0x10000], b"", 4),
            (&[0x10000, 0x10000], STR_MB_ALPHA_4, 8),
            (&[0x10000, 0x10000], STR_MB_ALPHA_4, 5),
        ];
        for &(src, dst_expect, dst_maxncpy) in cases {
            let mut dst = vec![0u8; dst_maxncpy + 1];
            dst[dst_maxncpy] = 0xff;
            let len = str_utf32_as_utf8(&mut dst[..dst_maxncpy], src);
            assert_eq!(len, cstr(&dst).len());
            assert_eq!(cstr(&dst), dst_expect);
            assert_eq!(dst[dst_maxncpy], 0xff);
        }
    }

    #[test]
    fn string_str_utf32_as_utf8_above_max() {
        let src: &[u32] = &[0x10ffff, 0x110000, 0x7fffffff, 0];
        let mut dst = [0u8; 16];
        assert_eq!(str_utf32_as_utf8(&mut dst, src), 10);
        assert_eq!(cstr(&dst), b"\xf4\x8f\xbf\xbf\xef\xbf\xbd\xef\xbf\xbd");
        assert_eq!(str_utf32_as_utf8_len(src), 10);
    }

    #[test]
    fn string_str_utf32_as_utf8_surrogates() {
        let src: &[u32] = &[0xd7ff, 0xd800, 0xdfff, 0xe000, 0];
        let mut dst = [0u8; 16];
        assert_eq!(str_utf32_as_utf8(&mut dst, src), 12);
        assert_eq!(cstr(&dst), b"\xed\x9f\xbf\xef\xbf\xbd\xef\xbf\xbd\xee\x80\x80");
        assert_eq!(str_utf32_as_utf8_len(src), 12);
    }

    #[test]
    fn string_str_utf32_char_is_valid() {
        assert!(str_utf32_char_is_valid(0x0));
        assert!(str_utf32_char_is_valid(0xd7ff));
        assert!(!str_utf32_char_is_valid(0xd800));
        assert!(!str_utf32_char_is_valid(0xdfff));
        assert!(str_utf32_char_is_valid(0xe000));
        assert!(str_utf32_char_is_valid(0x10ffff));
        assert!(!str_utf32_char_is_valid(0x110000));
        assert!(!str_utf32_char_is_valid(0xffffffff));
    }

    #[test]
    fn string_str_printf_utf8_ascii() {
        for src in [&b"a"[..], &b"abc"[..]] {
            let mut dst = vec![0xffu8; src.len() + 1];
            snprintf_utf8(&mut dst, src);
            assert_eq!(cstr(&dst).len(), dst.len() - 1);
            assert_eq!(cstr(&dst), src);
        }
    }

    #[test]
    fn string_str_printf_utf8_terminate_encoding_early() {
        let cases: &[(i32, &[u8])] = &[
            (4, b"\xf0\x90\x80\x80"),
            (3, b"\xe0\xa0\x80"),
            (2, b"\xc2\x80"),
            (1, b"\x60"),
        ];
        for &(byte_size, src_bytes) in cases {
            let mut src = src_bytes.to_vec();
            src.push(0);
            assert_eq!(str_utf8_size_or_error(&src), byte_size);
            let mut dst = vec![0xffu8; src.len()];
            snprintf_utf8(&mut dst, &src);
            assert_eq!(cstr(&dst).len(), dst.len() - 1);
            assert_eq!(cstr(&dst), cstr(&src));
            for i in (2..src.len()).rev() {
                src[i] = 0;
                let mut dst = vec![0xffu8; src.len()];
                let dst_copied = snprintf_utf8_rlen(&mut dst, &src);
                assert_eq!(cstr(&dst), cstr(&src));
                assert_eq!(cstr(&dst).len(), i);
                assert_eq!(dst_copied, i);
            }
        }
    }

    #[test]
    fn string_str_printf_utf8_truncate_encoding_multi() {
        let cases: &[(&[u8], &[u8], usize)] = &[
            (STR_MB_ALPHA_1, STR_MB_ALPHA_1, 2),
            (STR_MB_ALPHA_1, b"", 1),
            (STR_MB_ALPHA_2, STR_MB_ALPHA_2, 3),
            (STR_MB_ALPHA_2, b"", 2),
            (STR_MB_ALPHA_2, b"", 1),
            (STR_MB_ALPHA_3, STR_MB_ALPHA_3, 4),
            (STR_MB_ALPHA_3, b"", 3),
            (STR_MB_ALPHA_3, b"", 2),
            (STR_MB_ALPHA_3, b"", 1),
            (STR_MB_ALPHA_4, STR_MB_ALPHA_4, 5),
            (STR_MB_ALPHA_4, b"", 4),
            (STR_MB_ALPHA_4, b"", 3),
            (STR_MB_ALPHA_4, b"", 2),
            (STR_MB_ALPHA_4, b"", 1),
        ];
        for &(src, dst_expect, dst_maxncpy) in cases {
            let mut dst = vec![0u8; dst_maxncpy + 1];
            dst[dst_maxncpy] = 0xff;
            let len = snprintf_utf8_rlen(&mut dst[..dst_maxncpy], src);
            assert_eq!(len, cstr(&dst).len());
            assert_eq!(cstr(&dst), dst_expect);
            assert_eq!(dst[dst_maxncpy], 0xff);
        }
    }

    #[test]
    fn string_utf8_offset_from_index_clamped_index() {
        let test_strings: &[&[u8]] = &[
            b"",
            b"TEST",
            STR_MB_ALPHA_1,
            STR_MB_ALPHA_2,
            STR_MB_ALPHA_3,
            STR_MB_ALPHA_4,
            STR_MB_ALPHA_1_TO_4,
            b"\xf0\x90\x80\x80\xe0\xa0\x80\xc2\xaa\x41",
        ];
        for &s in test_strings {
            let str_len = cstr(s).len();
            let str_len_utf8 = strlen_utf8(s) as i32;
            let str_offset = str_utf8_offset_from_index(s, str_len, str_len_utf8);
            assert_eq!(
                str_utf8_offset_from_index(s, str_len, str_len_utf8 + 1),
                str_offset
            );
            assert_eq!(
                str_utf8_offset_from_index(s, str_len, str_len_utf8 + 10),
                str_offset
            );
        }
    }

    #[test]
    fn string_str_find_prev_char_utf8() {
        let s: &[u8] = b"\x41\xc2\xaa\xe0\xa0\x80";
        assert_eq!(str_find_prev_char_utf8(s, 6), 3);
        assert_eq!(str_find_prev_char_utf8(s, 5), 3);
        assert_eq!(str_find_prev_char_utf8(s, 3), 1);
        assert_eq!(str_find_prev_char_utf8(s, 2), 1);
        assert_eq!(str_find_prev_char_utf8(s, 1), 0);
        assert_eq!(str_find_prev_char_utf8(s, 0), 0);
    }

    #[test]
    fn string_str_find_prev_char_utf8_continuation_only() {
        let s: &[u8] = b"\x80\x80A\x00";
        assert_eq!(str_find_prev_char_utf8(s, 2), 0);
        assert_eq!(str_find_prev_char_utf8(s, 1), 0);
    }

    fn utf8_as_char32(s: &[u8], str_len: usize, result: &mut [u32]) -> usize {
        let mut i = 0;
        let mut result_len = 0;
        while i < str_len && s[i] != 0 {
            result[result_len] = str_utf8_as_unicode_step_safe(s, str_len, &mut i);
            result_len += 1;
        }
        i
    }

    fn utf8_as_char32_test_compare_with_pad_bytes(src: &[u8], padded_size: usize) {
        let size = src.len();
        let mut src_with_pad = vec![0u8; padded_size];
        src_with_pad[..size].copy_from_slice(src);
        let mut dst_a = vec![0xffffffffu32; size];
        let index_a = utf8_as_char32(src, size, &mut dst_a);
        for pass in 0..2 {
            let mut dst_b = vec![0xffffffffu32; size];
            let index_b = utf8_as_char32(
                &src_with_pad,
                if pass == 1 { size } else { padded_size },
                &mut dst_b,
            );
            assert_eq!(dst_a, dst_b);
            assert_eq!(index_a, index_b);
        }
    }

    fn utf8_as_char32_test_compare(src: &[u8]) {
        utf8_as_char32_test_compare_with_pad_bytes(src, src.len() + 1);
        utf8_as_char32_test_compare_with_pad_bytes(src, src.len() + 5);
    }

    fn utf8_as_char32_test_at_buffer_size(size: usize) {
        let mut src = vec![0u8; size];
        for i in 0..=0xffu32 {
            for b in src.iter_mut() {
                *b = i as u8;
            }
            utf8_as_char32_test_compare(&src);
            if size > 1 {
                let mut mul = 1i32;
                while mul < 256 {
                    for ofs in 1..size {
                        src[ofs] = (i as i32 + ofs as i32 * mul) as u8;
                    }
                    utf8_as_char32_test_compare(&src);
                    for ofs in 1..size {
                        src[ofs] = (i as i32 - ofs as i32 * mul) as u8;
                    }
                    utf8_as_char32_test_compare(&src);
                    mul *= 2;
                }
            }
        }
        let mut rng = Rng::new(1);
        for _ in 0..256 {
            rng.get_char_n(&mut src);
            utf8_as_char32_test_compare(&src);
        }
    }

    #[test]
    fn string_utf8_as_unicode_5_and_6_bytes() {
        let str_5: &[u8] = b"\xf8\x88\x80\x80\x80";
        let str_6: &[u8] = b"\xfc\x84\x80\x80\x80\x80";
        assert_eq!(str_utf8_size_or_error(str_5), -1);
        assert_eq!(str_utf8_size_or_error(str_6), -1);
        assert_eq!(str_utf8_size_safe(str_5), 1);
        assert_eq!(str_utf8_size_safe(str_6), 1);
        assert_eq!(str_utf8_as_unicode_or_error(str_5), UTF8_ERR);
        assert_eq!(str_utf8_as_unicode_or_error(str_6), UTF8_ERR);
    }

    #[test]
    fn string_utf8_as_unicode_rfc3629() {
        assert_eq!(str_utf8_as_unicode_or_error(b"\xc2\x80"), 0x80);
        assert_eq!(str_utf8_as_unicode_or_error(b"\xe0\xa0\x80"), 0x800);
        assert_eq!(str_utf8_as_unicode_or_error(b"\xed\x9f\xbf"), 0xd7ff);
        assert_eq!(str_utf8_as_unicode_or_error(b"\xee\x80\x80"), 0xe000);
        assert_eq!(str_utf8_as_unicode_or_error(b"\xf0\x90\x80\x80"), 0x10000);
        assert_eq!(str_utf8_as_unicode_or_error(b"\xf4\x8f\xbf\xbf"), 0x10ffff);

        assert_eq!(str_utf8_as_unicode_or_error(b"\xc0\xaf"), UTF8_ERR);
        assert_eq!(str_utf8_as_unicode_or_error(b"\xe0\x80\xaf"), UTF8_ERR);
        assert_eq!(str_utf8_as_unicode_or_error(b"\xf0\x80\x80\xaf"), UTF8_ERR);
        assert_eq!(str_utf8_as_unicode_or_error(b"\xc1\xbf"), UTF8_ERR);
        assert_eq!(str_utf8_as_unicode_or_error(b"\xe0\x9f\xbf"), UTF8_ERR);
        assert_eq!(str_utf8_as_unicode_or_error(b"\xf0\x8f\xbf\xbf"), UTF8_ERR);

        assert_eq!(str_utf8_as_unicode_or_error(b"\xed\xa0\x80"), UTF8_ERR);
        assert_eq!(str_utf8_as_unicode_or_error(b"\xed\xbf\xbf"), UTF8_ERR);

        assert_eq!(str_utf8_as_unicode_or_error(b"\xf4\x90\x80\x80"), UTF8_ERR);
        assert_eq!(str_utf8_as_unicode_or_error(b"\xf7\xbf\xbf\xbf"), UTF8_ERR);

        let s: &[u8] = b"\xed\xa0\x80";
        let mut index = 0;
        assert_eq!(str_utf8_as_unicode_step_or_error(s, 3, &mut index), UTF8_ERR);
        assert_eq!(index, 0);
        assert_eq!(str_utf8_as_unicode_step_safe(s, 3, &mut index), 0xed);
        assert_eq!(index, 1);
    }

    #[test]
    fn string_utf8_decode_and_size_matches_invalid_byte() {
        let second: &[u8] = &[0x00, 0x7f, 0x80, 0x8f, 0x90, 0x9f, 0xa0, 0xbf, 0xc0];
        let trailing: &[u8] = &[0x00, 0x7f, 0x80, 0xbf, 0xc0];
        for a in 1..256u32 {
            for &b in second {
                for &c in trailing {
                    for &d in trailing {
                        let s: [u8; 5] = [a as u8, b, c, d, 0];
                        let str_len = cstr(&s).len();
                        let mut index = 0;
                        let result = str_utf8_as_unicode_step_or_error(&s, str_len, &mut index);
                        let is_valid = result != UTF8_ERR;
                        assert_eq!(str_utf8_as_unicode_or_error(&s), result);
                        assert_eq!(
                            str_utf8_invalid_byte(&s, if is_valid { index } else { str_len }),
                            if is_valid { -1 } else { 0 }
                        );
                        assert_eq!(
                            str_utf8_size_or_error(&s),
                            if is_valid { index as i32 } else { -1 }
                        );
                        assert_eq!(
                            str_utf8_size_safe(&s),
                            if is_valid { index as i32 } else { 1 }
                        );
                        if is_valid {
                            let mut encoded = [0u8; UTF8_MAX];
                            assert_eq!(str_utf8_from_unicode(result, &mut encoded), index);
                            assert_eq!(&encoded[..index], &s[..index]);
                        }
                        let len = str_utf8_offset_to_index(&s, str_len, str_len as i32) as usize;
                        let (nchars, len_bytes) = strlen_utf8_ex(&s);
                        assert_eq!(nchars, len);
                        assert_eq!(len_bytes, str_len);
                        assert_eq!(strnlen_utf8(&s, str_len + 1), len);
                    }
                }
            }
        }
    }

    #[test]
    fn string_utf8_as_unicode_step() {
        for size in 1..=12 {
            utf8_as_char32_test_at_buffer_size(size);
        }
    }

    #[test]
    fn string_str_cursor_step_next_utf32_empty() {
        let empty: &[u32] = &[];
        let len = 0;
        let mut pos = 0;
        assert!(!str_cursor_step_next_utf32(empty, len, &mut pos));
        pos = 1;
        assert!(!str_cursor_step_next_utf32(empty, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_next_utf32_single() {
        let single: &[u32] = &[b'0' as u32];
        let len = 1;
        let mut pos = 0;
        assert!(str_cursor_step_next_utf32(single, len, &mut pos) && pos == 1);
        assert!(!str_cursor_step_next_utf32(single, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_next_utf32_simple() {
        let simple: &[u32] = &[b'0' as u32, b'1' as u32, b'2' as u32];
        let len = 3;
        let mut pos = 0;
        assert!(str_cursor_step_next_utf32(simple, len, &mut pos) && pos == 1);
        assert!(str_cursor_step_next_utf32(simple, len, &mut pos) && pos == 2);
        assert!(!str_cursor_step_next_utf32(simple, len - 1, &mut pos));
        assert!(str_cursor_step_next_utf32(simple, len, &mut pos) && pos == 3);
        assert!(!str_cursor_step_next_utf32(simple, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_next_utf32_all_combining() {
        let allcombining: &[u32] = &[0x0300, 0x0300, 0x0300];
        let len = 3;
        let mut pos = 0;
        assert!(str_cursor_step_next_utf32(allcombining, len, &mut pos) && pos == 3);
        pos = 1;
        assert!(str_cursor_step_next_utf32(allcombining, len, &mut pos) && pos == 3);
        pos = 2;
        assert!(str_cursor_step_next_utf32(allcombining, len, &mut pos) && pos == 3);
        pos = 3;
        assert!(!str_cursor_step_next_utf32(allcombining, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_next_utf32_complex() {
        let complex: &[u32] = &[0x0300, 0x0041, 0x0300, 0x0320, 0x0042];
        let len = 5;
        let mut pos = 0;
        assert!(str_cursor_step_next_utf32(complex, len, &mut pos) && pos == 1);
        pos = 1;
        assert!(str_cursor_step_next_utf32(complex, len, &mut pos) && pos == 4);
        pos = 2;
        assert!(str_cursor_step_next_utf32(complex, len, &mut pos) && pos == 4);
        pos = 3;
        assert!(str_cursor_step_next_utf32(complex, len, &mut pos) && pos == 4);
        pos = 4;
        assert!(str_cursor_step_next_utf32(complex, len, &mut pos) && pos == 5);
        pos = 5;
        assert!(!str_cursor_step_next_utf32(complex, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_next_utf32_invalid() {
        let invalid: &[u32] = &[0x00c0, 0x0300, 0x0009, 0x0300, 0x000d, 0x0300, 0x000a, 0x0300];
        let len = 8;
        let mut pos = 0;
        assert!(str_cursor_step_next_utf32(invalid, len, &mut pos) && pos == 2);
        pos = 1;
        assert!(str_cursor_step_next_utf32(invalid, len, &mut pos) && pos == 2);
        pos = 2;
        assert!(str_cursor_step_next_utf32(invalid, len, &mut pos) && pos == 4);
        pos = 3;
        assert!(str_cursor_step_next_utf32(invalid, len, &mut pos) && pos == 4);
        pos = 4;
        assert!(str_cursor_step_next_utf32(invalid, len, &mut pos) && pos == 6);
        pos = 5;
        assert!(str_cursor_step_next_utf32(invalid, len, &mut pos) && pos == 6);
        pos = 6;
        assert!(str_cursor_step_next_utf32(invalid, len, &mut pos) && pos == 8);
        pos = 7;
        assert!(str_cursor_step_next_utf32(invalid, len, &mut pos) && pos == 8);
        pos = 8;
        assert!(!str_cursor_step_next_utf32(invalid, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_prev_utf32_empty() {
        let empty: &[u32] = &[];
        let len = 0;
        let mut pos = 0;
        assert!(!str_cursor_step_prev_utf32(empty, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_prev_utf32_single() {
        let single: &[u32] = &[b'0' as u32];
        let len = 1;
        let mut pos = 1;
        assert!(str_cursor_step_prev_utf32(single, len, &mut pos) && pos == 0);
        assert!(!str_cursor_step_prev_utf32(single, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_prev_utf32_simple() {
        let simple: &[u32] = &[b'0' as u32, b'1' as u32, b'2' as u32];
        let len = 3;
        let mut pos = 3;
        assert!(str_cursor_step_prev_utf32(simple, len, &mut pos) && pos == 2);
        assert!(str_cursor_step_prev_utf32(simple, len, &mut pos) && pos == 1);
        assert!(str_cursor_step_prev_utf32(simple, len, &mut pos) && pos == 0);
        assert!(!str_cursor_step_prev_utf32(simple, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_prev_utf32_all_combining() {
        let allcombining: &[u32] = &[0x0300, 0x0300, 0x0300];
        let len = 3;
        let mut pos = 3;
        assert!(str_cursor_step_prev_utf32(allcombining, len, &mut pos) && pos == 0);
        pos = 2;
        assert!(str_cursor_step_prev_utf32(allcombining, len, &mut pos) && pos == 0);
        pos = 1;
        assert!(str_cursor_step_prev_utf32(allcombining, len, &mut pos) && pos == 0);
        pos = 0;
        assert!(!str_cursor_step_prev_utf32(allcombining, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_prev_utf32_complex() {
        let complex: &[u32] = &[0x0300, 0x0041, 0x0300, 0x0320, 0x0042];
        let len = 5;
        let mut pos = 5;
        assert!(str_cursor_step_prev_utf32(complex, len, &mut pos) && pos == 4);
        pos = 4;
        assert!(str_cursor_step_prev_utf32(complex, len, &mut pos) && pos == 1);
        pos = 3;
        assert!(str_cursor_step_prev_utf32(complex, len, &mut pos) && pos == 1);
        pos = 2;
        assert!(str_cursor_step_prev_utf32(complex, len, &mut pos) && pos == 1);
        pos = 1;
        assert!(str_cursor_step_prev_utf32(complex, len, &mut pos) && pos == 0);
        pos = 0;
        assert!(!str_cursor_step_prev_utf32(complex, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_prev_utf32_invalid() {
        let invalid: &[u32] = &[0x00c0, 0x0300, 0x0009, 0x0300, 0x000d, 0x0300, 0x000a, 0x0300];
        let len = 8;
        let mut pos = 8;
        assert!(str_cursor_step_prev_utf32(invalid, len, &mut pos) && pos == 6);
        pos = 7;
        assert!(str_cursor_step_prev_utf32(invalid, len, &mut pos) && pos == 6);
        pos = 6;
        assert!(str_cursor_step_prev_utf32(invalid, len, &mut pos) && pos == 4);
        pos = 5;
        assert!(str_cursor_step_prev_utf32(invalid, len, &mut pos) && pos == 4);
        pos = 4;
        assert!(str_cursor_step_prev_utf32(invalid, len, &mut pos) && pos == 2);
        pos = 3;
        assert!(str_cursor_step_prev_utf32(invalid, len, &mut pos) && pos == 2);
        pos = 2;
        assert!(str_cursor_step_prev_utf32(invalid, len, &mut pos) && pos == 0);
        pos = 1;
        assert!(str_cursor_step_prev_utf32(invalid, len, &mut pos) && pos == 0);
        pos = 0;
        assert!(!str_cursor_step_prev_utf32(invalid, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_next_utf8_empty() {
        let empty: &[u8] = b"";
        let len = 0;
        let mut pos = 0;
        assert!(!str_cursor_step_next_utf8(empty, len, &mut pos));
        pos = 1;
        assert!(!str_cursor_step_next_utf8(empty, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_next_utf8_single() {
        let single: &[u8] = b"0";
        let len = 1;
        let mut pos = 0;
        assert!(str_cursor_step_next_utf8(single, len, &mut pos) && pos == 1);
        assert!(!str_cursor_step_next_utf8(single, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_next_utf8_simple() {
        let simple: &[u8] = b"012";
        let len = 3;
        let mut pos = 0;
        assert!(str_cursor_step_next_utf8(simple, len, &mut pos) && pos == 1);
        assert!(str_cursor_step_next_utf8(simple, len, &mut pos) && pos == 2);
        assert!(!str_cursor_step_next_utf8(simple, len - 1, &mut pos));
        assert!(str_cursor_step_next_utf8(simple, len, &mut pos) && pos == 3);
        assert!(!str_cursor_step_next_utf8(simple, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_next_utf8_all_combining() {
        let allcombining: &[u8] = b"\xcc\x80\xcc\x80\xcc\x80";
        let len = 6;
        let mut pos = 0;
        assert!(str_cursor_step_next_utf8(allcombining, len, &mut pos) && pos == 6);
        pos = 1;
        assert!(str_cursor_step_next_utf8(allcombining, len, &mut pos) && pos == 6);
        pos = 2;
        assert!(str_cursor_step_next_utf8(allcombining, len, &mut pos) && pos == 6);
        pos = 3;
        assert!(str_cursor_step_next_utf8(allcombining, len, &mut pos) && pos == 6);
        pos = 4;
        assert!(str_cursor_step_next_utf8(allcombining, len, &mut pos) && pos == 6);
        pos = 5;
        assert!(str_cursor_step_next_utf8(allcombining, len, &mut pos) && pos == 6);
        pos = 6;
        assert!(!str_cursor_step_next_utf8(allcombining, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_next_utf8_all_complex() {
        let complex: &[u8] = b"\xcc\x80\x41\xc2\xa9\xcc\x80\xcc\xa0\x42";
        let len = 10;
        let mut pos = 0;
        assert!(str_cursor_step_next_utf8(complex, len, &mut pos) && pos == 2);
        pos = 1;
        assert!(str_cursor_step_next_utf8(complex, len, &mut pos) && pos == 2);
        pos = 2;
        assert!(str_cursor_step_next_utf8(complex, len, &mut pos) && pos == 3);
        pos = 3;
        assert!(str_cursor_step_next_utf8(complex, len, &mut pos) && pos == 9);
        pos = 4;
        assert!(str_cursor_step_next_utf8(complex, len, &mut pos) && pos == 9);
        pos = 5;
        assert!(str_cursor_step_next_utf8(complex, len, &mut pos) && pos == 9);
        pos = 6;
        assert!(str_cursor_step_next_utf8(complex, len, &mut pos) && pos == 9);
        pos = 7;
        assert!(str_cursor_step_next_utf8(complex, len, &mut pos) && pos == 9);
        pos = 8;
        assert!(str_cursor_step_next_utf8(complex, len, &mut pos) && pos == 9);
        pos = 9;
        assert!(str_cursor_step_next_utf8(complex, len, &mut pos) && pos == 10);
        pos = 10;
        assert!(!str_cursor_step_next_utf8(complex, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_next_utf8_invalid() {
        let invalid: &[u8] = b"\xc0\xcc\x80\x09\x0d\x0a\xcc\x80";
        let len = 8;
        let mut pos = 0;
        assert_eq!(if str_cursor_step_next_utf8(invalid, len, &mut pos) { pos } else { -1 }, 3);
        pos = 1;
        assert_eq!(if str_cursor_step_next_utf8(invalid, len, &mut pos) { pos } else { -1 }, 3);
        pos = 2;
        assert_eq!(if str_cursor_step_next_utf8(invalid, len, &mut pos) { pos } else { -1 }, 3);
        pos = 3;
        assert_eq!(if str_cursor_step_next_utf8(invalid, len, &mut pos) { pos } else { -1 }, 4);
        pos = 4;
        assert_eq!(if str_cursor_step_next_utf8(invalid, len, &mut pos) { pos } else { -1 }, 5);
        pos = 5;
        assert_eq!(if str_cursor_step_next_utf8(invalid, len, &mut pos) { pos } else { -1 }, 8);
        pos = 6;
        assert_eq!(if str_cursor_step_next_utf8(invalid, len, &mut pos) { pos } else { -1 }, 8);
        pos = 7;
        assert_eq!(if str_cursor_step_next_utf8(invalid, len, &mut pos) { pos } else { -1 }, 8);
        pos = 8;
        assert!(!str_cursor_step_next_utf8(invalid, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_prev_utf8_empty() {
        let empty: &[u8] = b"";
        let len = 0;
        let mut pos = 0;
        assert!(!str_cursor_step_prev_utf8(empty, len, &mut pos));
        pos = 1;
        assert!(!str_cursor_step_prev_utf8(empty, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_prev_utf8_single() {
        let single: &[u8] = b"0";
        let len = 1;
        let mut pos = 1;
        assert!(str_cursor_step_prev_utf8(single, len, &mut pos) && pos == 0);
        assert!(!str_cursor_step_prev_utf8(single, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_prev_utf8_simple() {
        let simple: &[u8] = b"012";
        let len = 3;
        let mut pos = 3;
        assert!(str_cursor_step_prev_utf8(simple, len, &mut pos) && pos == 2);
        assert!(str_cursor_step_prev_utf8(simple, len, &mut pos) && pos == 1);
        assert!(str_cursor_step_prev_utf8(simple, len, &mut pos) && pos == 0);
        assert!(!str_cursor_step_prev_utf8(simple, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_prev_utf8_all_combining() {
        let allcombining: &[u8] = b"\xcc\x80\xcc\x80\xcc\x80";
        let len = 6;
        let mut pos = 6;
        assert!(str_cursor_step_prev_utf8(allcombining, len, &mut pos) && pos == 0);
        pos = 5;
        assert!(str_cursor_step_prev_utf8(allcombining, len, &mut pos) && pos == 0);
        pos = 4;
        assert!(str_cursor_step_prev_utf8(allcombining, len, &mut pos) && pos == 0);
        pos = 3;
        assert!(str_cursor_step_prev_utf8(allcombining, len, &mut pos) && pos == 0);
        pos = 2;
        assert!(str_cursor_step_prev_utf8(allcombining, len, &mut pos) && pos == 0);
        pos = 1;
        assert!(str_cursor_step_prev_utf8(allcombining, len, &mut pos) && pos == 0);
        pos = 0;
        assert!(!str_cursor_step_prev_utf8(allcombining, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_prev_utf8_complex() {
        let complex: &[u8] = b"\xcc\x80\x41\xc2\xa9\xcc\x80\xcc\xa0\x42";
        let len = 10;
        let mut pos = 10;
        assert!(str_cursor_step_prev_utf8(complex, len, &mut pos) && pos == 9);
        pos = 9;
        assert!(str_cursor_step_prev_utf8(complex, len, &mut pos) && pos == 3);
        pos = 8;
        assert!(str_cursor_step_prev_utf8(complex, len, &mut pos) && pos == 3);
        pos = 7;
        assert!(str_cursor_step_prev_utf8(complex, len, &mut pos) && pos == 3);
        pos = 6;
        assert!(str_cursor_step_prev_utf8(complex, len, &mut pos) && pos == 3);
        pos = 5;
        assert!(str_cursor_step_prev_utf8(complex, len, &mut pos) && pos == 3);
        pos = 4;
        assert!(str_cursor_step_prev_utf8(complex, len, &mut pos) && pos == 3);
        pos = 3;
        assert!(str_cursor_step_prev_utf8(complex, len, &mut pos) && pos == 2);
        pos = 2;
        assert!(str_cursor_step_prev_utf8(complex, len, &mut pos) && pos == 0);
        pos = 1;
        assert!(str_cursor_step_prev_utf8(complex, len, &mut pos) && pos == 0);
        pos = 0;
        assert!(!str_cursor_step_prev_utf8(complex, len, &mut pos));
    }

    #[test]
    fn string_str_cursor_step_prev_utf8_invalid() {
        let invalid: &[u8] = b"\xc0\xcc\x80\x09\x0d\x0a\xcc\x80";
        let len = 8;
        let mut pos = 8;
        assert!(str_cursor_step_prev_utf8(invalid, len, &mut pos) && pos == 5);
        pos = 7;
        assert!(str_cursor_step_prev_utf8(invalid, len, &mut pos) && pos == 5);
        pos = 6;
        assert!(str_cursor_step_prev_utf8(invalid, len, &mut pos) && pos == 5);
        pos = 5;
        assert!(str_cursor_step_prev_utf8(invalid, len, &mut pos) && pos == 4);
        pos = 4;
        assert!(str_cursor_step_prev_utf8(invalid, len, &mut pos) && pos == 3);
        pos = 3;
        assert!(str_cursor_step_prev_utf8(invalid, len, &mut pos) && pos == 0);
        pos = 2;
        assert!(str_cursor_step_prev_utf8(invalid, len, &mut pos) && pos == 0);
        pos = 1;
        assert!(str_cursor_step_prev_utf8(invalid, len, &mut pos) && pos == 0);
        pos = 0;
        assert!(!str_cursor_step_prev_utf8(invalid, len, &mut pos));
    }
}
