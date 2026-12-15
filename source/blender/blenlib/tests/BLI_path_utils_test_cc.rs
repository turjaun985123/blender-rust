//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_path_utils_test.cc`.
//!
//! Upstream commit: 7d892b4e. Status: written.
//! Self-contained: module wiring is absent, so a minimal local subject
//! implementation sufficient for these tests lives below, clearly marked.
//! Every gtest case from the original is ported as a Rust test function with
//! the same inputs and assertions. The native separator is `/`; cases the
//! original only compiles on Windows are ported against explicitly named
//! Windows-variant subject functions so no case is dropped.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_path_utils_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2151;

/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---------------------------------------------------------------------------
// Minimal local subject implementation (test support only).
// Byte-oriented, fixed-size buffers including the terminator, mirroring the
// original semantics. `SEP` is `/` unless a Windows variant is named.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod subject {
    pub const FILE_MAX: usize = 1024;
    pub const SEP: u8 = b'/';
    pub const ALTSEP: u8 = b'\\';

    pub fn cstr(buf: &[u8]) -> &[u8] {
        let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
        &buf[..end]
    }

    fn at(buf: &[u8], i: usize) -> u8 {
        buf.get(i).copied().unwrap_or(0)
    }

    /// Bounded copy into `dst` (size includes terminator), returns length.
    pub fn strncpy_rlen(dst: &mut [u8], src: &[u8]) -> usize {
        if dst.is_empty() {
            return 0;
        }
        let src = cstr(src);
        let n = src.len().min(dst.len() - 1);
        dst[..n].copy_from_slice(&src[..n]);
        dst[n] = 0;
        n
    }

    pub fn string_replace_char_from(buf: &mut [u8], offset: usize, src: u8, dst: u8) {
        for b in buf[offset..].iter_mut() {
            if *b == 0 {
                break;
            }
            if *b == src {
                *b = dst;
            }
        }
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

    pub fn path_is_rel(path: &[u8]) -> bool {
        at(path, 0) == b'/' && at(path, 1) == b'/'
    }

    pub fn path_is_unc(path: &[u8]) -> bool {
        at(path, 0) == b'\\' && at(path, 1) == b'\\'
    }

    fn path_unc_prefix_len(path: &[u8]) -> usize {
        if path_is_unc(path) {
            if at(path, 2) == b'?' && at(path, 3) == b'\\' {
                return 4;
            }
            return 2;
        }
        0
    }

    pub fn path_is_win32_drive(path: &[u8]) -> bool {
        at(path, 0).is_ascii_alphabetic() && at(path, 1) == b':'
    }

    pub fn path_is_win32_drive_only(path: &[u8]) -> bool {
        at(path, 0).is_ascii_alphabetic() && at(path, 1) == b':' && at(path, 2) == 0
    }

    pub fn path_is_win32_drive_with_slash(path: &[u8]) -> bool {
        at(path, 0).is_ascii_alphabetic()
            && at(path, 1) == b':'
            && (at(path, 2) == b'\\' || at(path, 2) == b'/')
    }

    fn slash_is_native_compat(ch: u8, windows: bool) -> bool {
        if windows {
            ch == b'\\' || ch == b'/'
        } else {
            ch == SEP
        }
    }

    pub fn path_slash_find(path: &[u8]) -> Option<usize> {
        cstr(path).iter().position(|&b| b == b'/' || b == b'\\')
    }

    pub fn path_slash_rfind(path: &[u8]) -> Option<usize> {
        cstr(path).iter().rposition(|&b| b == b'/' || b == b'\\')
    }

    pub fn path_basename(path: &[u8]) -> usize {
        match path_slash_rfind(path) {
            Some(i) => i + 1,
            None => 0,
        }
    }

    /// Index of the extension, or the end of the string when there is none.
    pub fn path_extension_or_end(filepath: &[u8]) -> usize {
        let s = cstr(filepath);
        let mut ext: Option<usize> = None;
        let mut has_non_ext = false;
        for (i, &c) in s.iter().enumerate() {
            match c {
                b'.' => {
                    if has_non_ext {
                        ext = Some(i);
                    }
                }
                SEP | ALTSEP => {
                    ext = None;
                    has_non_ext = false;
                }
                _ => {
                    has_non_ext = true;
                }
            }
        }
        ext.unwrap_or(s.len())
    }

    pub fn path_extension(filepath: &[u8]) -> Option<&[u8]> {
        let ext = path_extension_or_end(filepath);
        let s = cstr(filepath);
        if ext < s.len() {
            Some(&s[ext..])
        } else {
            None
        }
    }

    fn find_subslice(buf: &[u8], start: i64, end: i64, needle: &[u8]) -> Option<i64> {
        if end - start < needle.len() as i64 {
            return None;
        }
        let mut i = start;
        while i + needle.len() as i64 <= end {
            if &buf[i as usize..i as usize + needle.len()] == needle {
                return Some(i);
            }
            i += 1;
        }
        None
    }

    fn path_normalize_impl(buf: &mut [u8], check_blend_relative_prefix: bool, sep: u8, windows: bool) -> i32 {
        let path_orig: i64 = 0;
        let mut path: i64 = 0;
        let mut path_len: i64 = cstr(buf).len() as i64;

        if check_blend_relative_prefix && at(buf, 0) == b'/' && at(buf, 1) == b'/' {
            path += 2;
            path_len -= 2;
            let mut i: i64 = 0;
            while at(buf, (path + i) as usize) == sep {
                i += 1;
            }
            if i != 0 {
                let count = (path_len - i + 1) as usize;
                buf.copy_within((path + i) as usize..(path + i) as usize + count, path as usize);
                path_len -= i;
            }
        }

        if windows && path_orig == path {
            let unc_len = path_unc_prefix_len(cstr(buf)) as i64;
            if unc_len != 0 {
                path += unc_len - 1;
                path_len -= unc_len - 1;
            } else if path_is_win32_drive(cstr(buf)) {
                path += 2;
                path_len -= 2;
            }
        }

        let is_relative = at(buf, path as usize) != 0 && at(buf, path as usize) != sep;

        if path_len > 1 {
            let mut i: i64 = path_len - 1;
            while i > 0 {
                if buf[(path + i) as usize] == sep {
                    let i_end = i;
                    loop {
                        if buf[(path + i - 1) as usize] == sep {
                            i -= 1;
                        } else if i >= 2
                            && buf[(path + i - 1) as usize] == b'.'
                            && buf[(path + i - 2) as usize] == sep
                        {
                            i -= 2;
                        } else {
                            break;
                        }
                        if i <= 0 {
                            break;
                        }
                    }
                    if i < i_end {
                        let count = (path_len - i_end + 1) as usize;
                        buf.copy_within(
                            (path + i_end) as usize..(path + i_end) as usize + count,
                            (path + i) as usize,
                        );
                        path_len -= i_end - i;
                    }
                }
                i -= 1;
            }
        }

        if is_relative && path_len > 2 && buf[path as usize] == b'.' && buf[path as usize + 1] == sep {
            let count = (path_len - 2 + 1) as usize;
            buf.copy_within(path as usize + 2..path as usize + 2 + count, path as usize);
            path_len -= 2;
        }

        let is_parent_dir = |buf: &[u8], p: i64| -> bool {
            at(buf, p as usize) == b'.'
                && at(buf, p as usize + 1) == b'.'
                && (at(buf, p as usize + 2) == sep || at(buf, p as usize + 2) == 0)
        };

        let mut path_first_non_slash_part = path;
        while at(buf, path_first_non_slash_part as usize) != 0
            && at(buf, path_first_non_slash_part as usize) == sep
        {
            path_first_non_slash_part += 1;
        }

        let mut start_base = path_first_non_slash_part;
        while start_base < path + path_len && is_parent_dir(buf, start_base) {
            start_base += 3;
        }

        if start_base < path + path_len {
            let mut start = start_base;
            loop {
                let needle = [sep, b'.', b'.', sep];
                let start_temp = find_subslice(buf, start, path + path_len, &needle).or_else(|| {
                    if start <= path + path_len - 3
                        && path_len >= 3
                        && buf[(path + path_len - 3) as usize] == sep
                        && buf[(path + path_len - 2) as usize] == b'.'
                        && buf[(path + path_len - 1) as usize] == b'.'
                    {
                        Some(path + path_len - 3)
                    } else {
                        None
                    }
                });
                let Some(start_temp) = start_temp else {
                    break;
                };
                start = start_temp + 1;

                let mut end_all = start;
                loop {
                    end_all += 3;
                    if !(end_all < path + path_len && is_parent_dir(buf, end_all)) {
                        break;
                    }
                }

                let mut end = start;
                loop {
                    loop {
                        start -= 1;
                        if !(start_base < start && buf[(start - 1) as usize] != sep) {
                            break;
                        }
                    }
                    end += 3;
                    if !(start != start_base && end < end_all) {
                        break;
                    }
                }

                if end > path + path_len {
                    end -= 1;
                    end_all -= 1;
                }
                let start_len = path_len - (end - path);
                let count = (start_len + 1) as usize;
                buf.copy_within(end as usize..end as usize + count, start as usize);
                path_len -= end - start;

                if start == start_base && end != end_all {
                    start_base += end_all - end;
                    start = if start_base < path + path_len {
                        start_base
                    } else {
                        start_base - 1
                    };
                }
            }
        }

        if is_relative {
            if path_len == 0 && path == path_orig {
                buf[0] = b'.';
                buf[1] = 0;
                path_len = 1;
            }
        } else if start_base != path_first_non_slash_part {
            let start = if start_base > path + path_len {
                start_base - 1
            } else {
                start_base
            };
            let start_len = path_len - (start - path);
            let count = (start_len + 1) as usize;
            buf.copy_within(start as usize..start as usize + count, path_first_non_slash_part as usize);
            path_len -= start - path_first_non_slash_part;
        }

        ((path - path_orig) + path_len) as i32
    }

    pub fn path_normalize(buf: &mut [u8]) -> i32 {
        path_normalize_impl(buf, true, SEP, false)
    }

    fn path_normalize_windows(buf: &mut [u8]) -> i32 {
        path_normalize_impl(buf, true, b'\\', true)
    }

    pub fn path_slash_native(buf: &mut [u8]) {
        let offset = path_unc_prefix_len(cstr(buf));
        string_replace_char_from(buf, offset, ALTSEP, SEP);
    }

    pub fn path_slash_native_windows(buf: &mut [u8]) {
        if cstr(buf).len().min(3) > 2 {
            string_replace_char_from(buf, 2, b'/', b'\\');
        }
    }

    fn path_slash_rstrip(buf: &mut [u8]) {
        let mut len = cstr(buf).len();
        while len > 0 {
            if slash_is_native_compat(buf[len - 1], false) {
                buf[len - 1] = 0;
                len -= 1;
            } else {
                break;
            }
        }
    }

    pub fn path_cmp_normalized(p1: &[u8], p2: &[u8]) -> i32 {
        let mut norm1 = vec![0u8; 256.max(cstr(p1).len() + 1)];
        let mut norm2 = vec![0u8; 256.max(cstr(p2).len() + 1)];
        norm1[..cstr(p1).len()].copy_from_slice(cstr(p1));
        norm2[..cstr(p2).len()].copy_from_slice(cstr(p2));
        path_slash_native(&mut norm1);
        path_slash_native(&mut norm2);
        path_slash_rstrip(&mut norm1);
        path_slash_rstrip(&mut norm2);
        path_normalize(&mut norm1);
        path_normalize(&mut norm2);
        match cstr(&norm1).cmp(cstr(&norm2)) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Greater => 1,
            std::cmp::Ordering::Equal => 0,
        }
    }

    fn path_name_at_index_forward(path: &[u8], index: i32) -> Option<(usize, usize)> {
        let s = cstr(path);
        let mut index_step = 0i32;
        let mut prev: i64 = -1;
        let mut i: i64 = 0;
        loop {
            let c = at(s, i as usize);
            if c == 0 || slash_is_native_compat(c, false) {
                if prev + 1 != i {
                    prev += 1;
                    if !((i - prev == 1) && prev != 0 && s[prev as usize] == b'.') {
                        if index_step == index {
                            return Some((prev as usize, (i - prev) as usize));
                        }
                        index_step += 1;
                    }
                }
                if c == 0 {
                    break;
                }
                prev = i;
            }
            i += 1;
        }
        None
    }

    fn path_name_at_index_backward(path: &[u8], index: i32) -> Option<(usize, usize)> {
        let s = cstr(path);
        let mut index_step = -1i32;
        let mut prev: i64 = s.len() as i64;
        let mut i: i64 = prev - 1;
        loop {
            let c = if i >= 0 { s[i as usize] } else { 0 };
            if c == 0 || slash_is_native_compat(c, false) {
                if prev - 1 != i {
                    i += 1;
                    if !((prev - i == 1) && i != 0 && s[i as usize] == b'.') {
                        if index_step == index {
                            return Some((i as usize, (prev - i) as usize));
                        }
                        index_step -= 1;
                    }
                }
                if c == 0 {
                    break;
                }
                prev = i;
            }
            i -= 1;
        }
        None
    }

    pub fn path_name_at_index(path: &[u8], index: i32) -> Option<(usize, usize)> {
        if index >= 0 {
            path_name_at_index_forward(path, index)
        } else {
            path_name_at_index_backward(path, index)
        }
    }

    pub fn path_parent_dir(path: &mut [u8]) -> bool {
        let Some((tail_ofs, tail_len)) = path_name_at_index(path, -1) else {
            return false;
        };
        if tail_len == 1 && path[tail_ofs] == b'.' {
            return false;
        }
        path[tail_ofs] = 0;
        true
    }

    /// Offset of the parent directory end, or -1.
    pub fn path_parent_dir_end(path: &[u8], path_len: usize) -> i64 {
        let path_end = path_len as i64 - 1;
        let mut p = path_end;
        while p >= 0 {
            if slash_is_native_compat(path[p as usize], false) {
                break;
            }
            p -= 1;
        }
        while p > 0 {
            if slash_is_native_compat(path[(p - 1) as usize], false) {
                p -= 1;
            } else if p - 1 > 0
                && path[(p - 1) as usize] == b'.'
                && slash_is_native_compat(path[(p - 2) as usize], false)
            {
                p -= 2;
            } else {
                break;
            }
        }
        if p > 0 && p != path_end {
            return p;
        }
        -1
    }

    pub fn path_normalize_unc(buf: &mut [u8]) {
        // Shorten long UNC form.
        let len = cstr(buf).len();
        if len > 3
            && buf[0] == b'\\'
            && buf[1] == b'\\'
            && buf[2] == b'?'
            && (buf[3] == b'\\' || buf[3] == b'/')
        {
            if len > 5 && buf[5] == b':' {
                buf.copy_within(4..len + 1, 0);
            } else if len > 7 && &buf[4..7] == b"UNC" && (buf[7] == b'\\' || buf[7] == b'/') {
                buf.copy_within(8..len + 1, 2);
            }
        }
        // Add a slash when the path points at a share.
        let len = cstr(buf).len();
        let next_slash = |buf: &[u8], from: usize| -> usize {
            let mut i = from;
            while i < len && buf[i] != b'\\' {
                i += 1;
            }
            i
        };
        if len >= 2 {
            let slash_after_server = next_slash(buf, 2);
            if slash_after_server < len {
                let slash_after_share = next_slash(buf, slash_after_server + 1);
                if slash_after_share >= len {
                    buf[slash_after_share] = b'\\';
                    buf[slash_after_share + 1] = 0;
                }
            }
        }
    }

    pub fn path_join_array(dst: &mut [u8], path_array: &[&[u8]]) -> usize {
        if dst.is_empty() {
            return 0;
        }
        let dst_last = dst.len() - 1;
        let mut path = cstr(path_array[0]);
        let mut ofs = strncpy_rlen(dst, path);
        if ofs == dst_last {
            return ofs;
        }
        let mut has_trailing_slash = false;
        if ofs != 0 {
            let mut len = ofs;
            while len != 0 && slash_is_native_compat(path[len - 1], false) {
                len -= 1;
            }
            if len != 0 {
                ofs = len;
            }
            has_trailing_slash = at(path, len) != 0;
        }
        for &next in &path_array[1..] {
            path = cstr(next);
            has_trailing_slash = false;
            let path_init_len = path.len();
            let mut start = 0;
            while start < path.len() && slash_is_native_compat(path[start], false) {
                start += 1;
            }
            let stripped = &path[start..];
            let mut len = stripped.len();
            if len != 0 {
                while len != 0 && slash_is_native_compat(stripped[len - 1], false) {
                    len -= 1;
                }
                if len != 0 {
                    if ofs != 0 && !slash_is_native_compat(dst[ofs - 1], false) {
                        dst[ofs] = SEP;
                        ofs += 1;
                        if ofs == dst_last {
                            break;
                        }
                    }
                    has_trailing_slash = at(stripped, len) != 0;
                    if ofs + len >= dst_last {
                        len = dst_last - ofs;
                    }
                    dst[ofs..ofs + len].copy_from_slice(&stripped[..len]);
                    ofs += len;
                    if ofs == dst_last {
                        break;
                    }
                }
            } else {
                has_trailing_slash = start != 0;
                let _ = path_init_len;
            }
        }
        if has_trailing_slash
            && ofs != dst_last
            && ofs != 0
            && !slash_is_native_compat(dst[ofs - 1], false)
        {
            dst[ofs] = SEP;
            ofs += 1;
        }
        dst[ofs] = 0;
        ofs
    }

    fn path_slash_ensure_ex(buf: &mut [u8], mut path_len: usize, sep: u8, windows: bool) -> usize {
        if path_len == 0 || !slash_is_native_compat(buf[path_len - 1], windows) {
            if path_len + 1 < buf.len() {
                buf[path_len] = sep;
                path_len += 1;
                buf[path_len] = 0;
            }
        }
        path_len
    }

    pub fn path_slash_ensure(buf: &mut [u8]) -> usize {
        let len = cstr(buf).len();
        path_slash_ensure_ex(buf, len, SEP, false)
    }

    pub fn path_append(dst: &mut [u8], file: &[u8]) -> usize {
        let mut dst_len = path_slash_ensure(dst);
        if dst_len + 1 < dst.len() {
            let rest = &mut dst[dst_len..];
            dst_len += strncpy_rlen(rest, file);
        }
        dst_len
    }

    fn path_frame_chars_find_range(path: &[u8]) -> Option<(usize, usize)> {
        let s = cstr(path);
        let mut ch_sta = 0usize;
        let mut ch_end = 0usize;
        let mut i = 0usize;
        while i < s.len() {
            if s[i] == b'\\' || s[i] == b'/' {
                ch_end = 0;
            } else if s[i] == b'#' {
                ch_sta = i;
                ch_end = ch_sta + 1;
                while at(s, ch_end) == b'#' {
                    ch_end += 1;
                }
                i = ch_end - 1;
            }
            i += 1;
        }
        if ch_end != 0 {
            Some((ch_sta, ch_end))
        } else {
            None
        }
    }

    fn ensure_digits(path: &mut [u8], size: usize, digits: i32) -> bool {
        let file_ofs = path_basename(path);
        if !cstr(&path[file_ofs..]).contains(&b'#') {
            let len = cstr(&path[file_ofs..]).len();
            if file_ofs + len + digits as usize >= size {
                return false;
            }
            let mut pos = file_ofs + len;
            for _ in 0..digits {
                path[pos] = b'#';
                pos += 1;
            }
            path[pos] = 0;
        }
        true
    }

    fn format_frame_number(frame: i32, span: usize) -> String {
        if frame >= 0 {
            format!("{:0width$}", frame, width = span)
        } else {
            format!("-{:0width$}", (frame as i64).abs(), width = span)
        }
    }

    pub fn path_frame(path: &mut [u8], size: usize, frame: i32, digits: i32) -> bool {
        if digits != 0 && !ensure_digits(path, size, digits) {
            return false;
        }
        if let Some((ch_sta, ch_end)) = path_frame_chars_find_range(path) {
            let ch_span = (ch_end - ch_sta).min(FILE_MAX);
            let frame_str = format_frame_number(frame, ch_span);
            // The replace operates within the bounded span.
            let (head, _) = path.split_at_mut(size);
            string_replace_range(head, ch_sta as i64, ch_end as i64, frame_str.as_bytes());
            return true;
        }
        false
    }

    pub fn path_frame_range(path: &mut [u8], size: usize, sta: i32, end: i32, digits: i32) -> bool {
        if digits != 0 && !ensure_digits(path, size, digits) {
            return false;
        }
        if let Some((ch_sta, ch_end)) = path_frame_chars_find_range(path) {
            let ch_span = (ch_end - ch_sta).min(FILE_MAX);
            let frame_str = format!(
                "{}-{}",
                format_frame_number(sta, ch_span),
                format_frame_number(end, ch_span)
            );
            let (head, _) = path.split_at_mut(size);
            string_replace_range(head, ch_sta as i64, ch_end as i64, frame_str.as_bytes());
            return true;
        }
        false
    }

    pub fn path_split_dir_file(filepath: &[u8], dir: &mut [u8], file: &mut [u8]) {
        let basename = path_basename(filepath);
        if basename != 0 {
            let dir_size = basename + 1;
            let take = dir_size.min(dir.len());
            strncpy_rlen(&mut dir[..take], filepath);
        } else if !dir.is_empty() {
            dir[0] = 0;
        }
        strncpy_rlen(file, &cstr(filepath)[basename..]);
    }

    pub fn path_frame_strip(path: &mut [u8], r_ext: &mut [u8]) {
        if !r_ext.is_empty() {
            r_ext[0] = 0;
        }
        if at(path, 0) == 0 {
            return;
        }
        let file_ofs = path_basename(path);
        let ext_ofs = file_ofs + path_extension_or_end(&cstr(path)[file_ofs..]);
        let ext: Vec<u8> = cstr(&path[ext_ofs..]).to_vec();
        strncpy_rlen(r_ext, &ext);

        let mut c = ext_ofs;
        let mut digits_len = 0usize;
        while c > file_ofs && path[c - 1].is_ascii_digit() {
            c -= 1;
            digits_len += 1;
        }
        let num: i64 = if digits_len > 0 {
            std::str::from_utf8(&path[c..c + digits_len])
                .unwrap_or("0")
                .parse()
                .unwrap_or(i64::MAX)
        } else {
            0
        };
        if num <= i32::MAX as i64 {
            for i in 0..digits_len {
                path[c + i] = b'#';
            }
            c += digits_len;
        } else {
            c += digits_len;
        }
        path[c] = 0;
    }

    pub fn path_extension_check(path: &[u8], ext: &[u8]) -> bool {
        let path = cstr(path);
        let ext = cstr(ext);
        if path.is_empty() || ext.is_empty() || ext.len() >= path.len() {
            return false;
        }
        path[path.len() - ext.len()..].eq_ignore_ascii_case(ext)
    }

    pub fn path_extension_replace(path: &mut [u8], size: usize, ext: &[u8]) -> bool {
        let path_ext = path_extension_or_end(path);
        let ext = cstr(ext);
        if path_ext + ext.len() >= size {
            return false;
        }
        path[path_ext..path_ext + ext.len()].copy_from_slice(ext);
        path[path_ext + ext.len()] = 0;
        true
    }

    pub fn path_extension_ensure(path: &mut [u8], size: usize, ext: &[u8]) -> bool {
        let path_ext = path_extension_or_end(path);
        if cstr(&path[path_ext..]) == cstr(ext) {
            return true;
        }
        let path_len = cstr(&path[..size.min(path.len())]).len();
        let ext = cstr(ext);
        let mut a: i64 = path_len as i64 - 1;
        while a >= 0 {
            if path[a as usize] == b'.' {
                path[a as usize] = 0;
            } else {
                break;
            }
            a -= 1;
        }
        a += 1;
        if a as usize + ext.len() >= size {
            return false;
        }
        path[a as usize..a as usize + ext.len()].copy_from_slice(ext);
        path[a as usize + ext.len()] = 0;
        true
    }

    pub fn path_frame_check_chars(path: &[u8]) -> bool {
        path_frame_chars_find_range(path).is_some()
    }

    /// Returns (valid, frame, digits length) with frame/digits starting
    /// at -1, mirroring the original out-parameter behavior.
    pub fn path_frame_get(path: &[u8]) -> (bool, i32, i32) {
        let mut r_frame = -1;
        let mut r_digits_len = -1;
        if at(path, 0) == 0 {
            return (false, r_frame, r_digits_len);
        }
        r_digits_len = 0;
        let file_ofs = path_basename(path);
        let ext_ofs = file_ofs + path_extension_or_end(&cstr(path)[file_ofs..]);
        let mut c = ext_ofs;
        let mut digits_len = 0usize;
        while c > file_ofs && path[c - 1].is_ascii_digit() {
            c -= 1;
            digits_len += 1;
        }
        if digits_len == 0 {
            return (false, r_frame, r_digits_len);
        }
        r_digits_len = digits_len as i32;
        let num: i64 = std::str::from_utf8(&path[c..c + digits_len])
            .unwrap_or("0")
            .parse()
            .unwrap_or(i64::MAX);
        if num > i32::MAX as i64 {
            return (false, r_frame, r_digits_len);
        }
        r_frame = num as i32;
        (true, r_frame, r_digits_len)
    }

    pub fn path_sequence_decode(
        path: &[u8],
        head: &mut [u8],
        tail: &mut [u8],
    ) -> (i32, u16) {
        let s = cstr(path);
        let lslash = path_slash_rfind(path);
        let ext_base = lslash.unwrap_or(0);
        let name_end = ext_base + path_extension_or_end(&s[ext_base..]);
        let lslash_len = lslash.unwrap_or(0);

        let mut nums = 0usize;
        let mut nume = 0usize;
        let mut found_digit = false;
        let mut i = name_end as i64 - 1;
        while i >= lslash_len as i64 {
            if s[i as usize].is_ascii_digit() {
                if found_digit {
                    nums = i as usize;
                } else {
                    nume = i as usize;
                    nums = i as usize;
                    found_digit = true;
                }
            } else if found_digit {
                break;
            }
            i -= 1;
        }

        if found_digit {
            let num_str: String = s[nums..]
                .iter()
                .take_while(|b| b.is_ascii_digit())
                .map(|&b| b as char)
                .collect();
            if let Ok(ret) = num_str.parse::<i64>() {
                if ret >= i32::MIN as i64 && ret <= i32::MAX as i64 {
                    strncpy_rlen(tail, &s[nume + 1..]);
                    let take = (nums + 1).min(head.len());
                    strncpy_rlen(&mut head[..take], s);
                    return (ret as i32, (nume - nums + 1) as u16);
                }
            }
        }
        strncpy_rlen(tail, &s[name_end..]);
        let take = (name_end + 1).min(head.len());
        strncpy_rlen(&mut head[..take], s);
        (0, 0)
    }

    pub fn path_suffix(path: &mut [u8], size: usize, suffix: &[u8], sep: &[u8]) -> bool {
        let suffix = cstr(suffix);
        let sep = cstr(sep);
        let extension = path_extension_or_end(path);
        let extension_len = cstr(&path[extension..]).len();
        let path_len = extension + extension_len;
        if path_len + sep.len() + suffix.len() >= size {
            return false;
        }
        if extension_len > 0 {
            path.copy_within(
                extension..extension + extension_len,
                extension + sep.len() + suffix.len(),
            );
        }
        let mut c = extension;
        path[c..c + sep.len()].copy_from_slice(sep);
        c += sep.len();
        path[c..c + suffix.len()].copy_from_slice(suffix);
        c += suffix.len();
        c += extension_len;
        path[c] = 0;
        true
    }

    pub fn path_slash_rstrip_pub(buf: &mut [u8]) {
        path_slash_rstrip(buf);
    }

    /// Offset after any leading slashes.
    pub fn path_slash_skip(path: &[u8]) -> usize {
        let mut i = 0;
        while slash_is_native_compat(at(path, i), false) {
            i += 1;
        }
        i
    }

    fn path_relative_to_impl(
        path: &mut [u8],
        basepath: &[u8],
        walk_up: bool,
        blend_relative: bool,
        windows: bool,
    ) -> bool {
        let sep = if windows { b'\\' } else { SEP };
        let altsep = if windows { b'/' } else { ALTSEP };
        if path_is_rel(path) {
            return false;
        }
        if at(basepath, 0) == 0 {
            return false;
        }
        let mut base_path = vec![0u8; FILE_MAX];
        strncpy_rlen(&mut base_path, basepath);

        if windows && cstr(path).len().min(3) > 2 {
            let is_unc = path_is_unc(path);
            if path_is_unc(&base_path) != is_unc {
                return false;
            }
            if is_unc {
                let mut num_slashes = 0;
                let mut offset = 0;
                while at(&base_path, offset) != 0 && num_slashes < 4 {
                    let base_ch = base_path[offset];
                    let path_ch = at(path, offset);
                    if base_ch == b'\\' || base_ch == b'/' {
                        num_slashes += 1;
                        if path_ch == 0 && num_slashes == 4 {
                            break;
                        }
                        if path_ch != b'\\' && path_ch != b'/' {
                            return false;
                        }
                    } else if base_ch.to_ascii_lowercase() != path_ch.to_ascii_lowercase() {
                        return false;
                    }
                    offset += 1;
                }
            } else if at(&base_path, 1) == b':'
                && at(path, 1) == b':'
                && at(&base_path, 0).to_ascii_lowercase() != at(path, 0).to_ascii_lowercase()
            {
                return false;
            }
        }

        let base_offset_unc = path_unc_prefix_len(cstr(&base_path));
        string_replace_char_from(&mut base_path, base_offset_unc, altsep, sep);
        let path_offset_unc = path_unc_prefix_len(cstr(path));
        string_replace_char_from(path, path_offset_unc, altsep, sep);

        if windows {
            path_normalize_windows(path);
            path_normalize_windows(&mut base_path);
        } else {
            path_normalize(path);
            path_normalize(&mut base_path);
        }

        if sep != b'/' {
            string_replace_char_from(&mut base_path, 0, sep, b'/');
            string_replace_char_from(path, 0, sep, b'/');
        }

        let Some(base_dir_end) = path_slash_rfind(&base_path) else {
            return false;
        };
        base_path[base_dir_end + 1] = 0;

        let mut base_offset = 0usize;
        let mut path_offset = 0usize;
        let mut i = 0usize;
        while at(&base_path, i) != 0
            && if windows {
                at(&base_path, i).to_ascii_lowercase() == at(path, i).to_ascii_lowercase()
            } else {
                at(&base_path, i) == at(path, i)
            }
        {
            i += 1;
            if base_path[i - 1] == b'/' {
                base_offset = i;
                path_offset = i;
            }
        }
        if at(path, i) == 0 && at(&base_path, i) == b'/' {
            base_offset = i + 1;
            path_offset = i;
        }
        if base_offset == 0 {
            return false;
        }

        let mut result = vec![0u8; FILE_MAX];
        result[0] = b'/';
        result[1] = b'/';
        let mut result_iter = if blend_relative { 2 } else { 0 };
        for &ch in cstr(&base_path[base_offset..]) {
            if ch == b'/' {
                if !walk_up {
                    return false;
                }
                result_iter += strncpy_rlen(&mut result[result_iter..], b"../");
            }
        }
        let rest: Vec<u8> = cstr(&path[path_offset..]).to_vec();
        result_iter += strncpy_rlen(&mut result[result_iter..], &rest);
        let _ = result_iter;
        if windows {
            string_replace_char_from(&mut result, if blend_relative { 2 } else { 0 }, b'/', b'\\');
        }
        let result_copy: Vec<u8> = cstr(&result).to_vec();
        strncpy_rlen(path, &result_copy);
        true
    }

    pub fn path_rel(path: &mut [u8], basepath: &[u8]) {
        path_relative_to_impl(path, basepath, true, true, false);
    }

    pub fn path_abs(path: &mut [u8], basepath: &[u8]) -> bool {
        let wasrelative = path_is_rel(path);
        let mut tmp = vec![0u8; FILE_MAX];
        let mut base = vec![0u8; FILE_MAX];
        strncpy_rlen(&mut tmp, path);
        if path_is_win32_drive_with_slash(&tmp) {
            tmp[1] = tmp[0].to_ascii_lowercase();
            tmp[0] = b'/';
        }
        let unc = path_unc_prefix_len(cstr(&tmp));
        string_replace_char_from(&mut tmp, unc, b'\\', b'/');

        if wasrelative {
            strncpy_rlen(&mut base, basepath);
            path_normalize(&mut base);
            let lslash = path_slash_rfind(&base);
            let base_unc = path_unc_prefix_len(cstr(&base));
            string_replace_char_from(&mut base, base_unc, b'\\', b'/');
            if let Some(lslash) = lslash {
                let baselen = lslash + 1;
                let after: Vec<u8> = cstr(&tmp[2..]).to_vec();
                strncpy_rlen(path, &after);
                tmp[..baselen].copy_from_slice(&base[..baselen]);
                let path_copy: Vec<u8> = cstr(path).to_vec();
                strncpy_rlen(&mut tmp[baselen..], &path_copy);
                let tmp_copy: Vec<u8> = cstr(&tmp).to_vec();
                strncpy_rlen(path, &tmp_copy);
            } else {
                let skip = path_slash_skip(&tmp[2..]);
                let rest: Vec<u8> = cstr(&tmp[2 + skip..]).to_vec();
                strncpy_rlen(path, &rest);
            }
        } else {
            let tmp_copy: Vec<u8> = cstr(&tmp).to_vec();
            strncpy_rlen(path, &tmp_copy);
        }
        path_normalize(path);
        wasrelative
    }

    pub fn path_is_abs_from_cwd(path: &[u8]) -> bool {
        at(path, 0) == b'/'
    }

    pub fn path_is_abs_from_cwd_windows(path: &[u8]) -> bool {
        path_is_win32_drive(path) || path_is_unc(path)
    }

    pub fn path_relative_to(
        path: &[u8],
        base_dir: &[u8],
        walk_up: bool,
        r_path_relative: Option<&mut [u8]>,
        windows: bool,
    ) -> bool {
        let mut r_path_relative = r_path_relative;
        if let Some(r) = r_path_relative.as_deref_mut() {
            if !r.is_empty() {
                r[0] = 0;
            }
        }
        if at(base_dir, 0) == 0 {
            return false;
        }
        let sep = if windows { b'\\' } else { SEP };
        let mut base_dir_slash = vec![0u8; FILE_MAX];
        strncpy_rlen(&mut base_dir_slash, base_dir);
        let base_len = cstr(&base_dir_slash).len();
        path_slash_ensure_ex(&mut base_dir_slash, base_len, sep, windows);

        let mut path_rel_buf = vec![0u8; FILE_MAX];
        strncpy_rlen(&mut path_rel_buf, path);

        let base_copy: Vec<u8> = cstr(&base_dir_slash).to_vec();
        if !path_relative_to_impl(&mut path_rel_buf, &base_copy, walk_up, false, windows) {
            return false;
        }
        if let Some(r) = r_path_relative {
            let copy: Vec<u8> = cstr(&path_rel_buf).to_vec();
            strncpy_rlen(r, &copy);
        }
        true
    }

    pub fn path_contains(container_path: &[u8], containee_path: &[u8]) -> bool {
        if at(container_path, 0) == 0 {
            return false;
        }
        path_relative_to(containee_path, container_path, false, None, false)
    }

    pub fn path_contains_windows(container_path: &[u8], containee_path: &[u8]) -> bool {
        if at(container_path, 0) == 0 {
            return false;
        }
        path_relative_to(containee_path, container_path, false, None, true)
    }

    pub fn path_has_hidden_component(path: &[u8]) -> bool {
        let s = cstr(path);
        let mut component_start = true;
        let mut prev_char = 0u8;
        for (i, &cur_char) in s.iter().enumerate() {
            if component_start && cur_char == b'.' {
                let next = at(s, i + 1);
                if next != b'.' && next != 0 && next != b'/' && next != b'\\' {
                    return true;
                }
            }
            component_start = cur_char == b'/' || cur_char == b'\\';
            if component_start && prev_char == b'~' {
                return true;
            }
            prev_char = cur_char;
        }
        prev_char == b'~'
    }
}

#[cfg(test)]
mod tests {
    use super::subject::*;

    fn buf(init: &[u8]) -> Vec<u8> {
        buf_size(init, FILE_MAX)
    }

    fn buf_size(init: &[u8], size: usize) -> Vec<u8> {
        let mut b = vec![0u8; size.max(init.len() + 1)];
        b[..init.len()].copy_from_slice(init);
        b
    }

    fn normalize_case(input: &[u8], expect: &[u8]) {
        let mut path = buf(input);
        let path_len = path_normalize(&mut path);
        assert_eq!(cstr(&path), expect);
        assert_eq!(path_len as usize, cstr(&path).len());
    }

    #[test]
    fn path_utils_normalize_nop() {
        normalize_case(b".", b".");
        normalize_case(b"./", b"./");
        normalize_case(b"/", b"/");
        normalize_case(b"//", b"//");
        normalize_case(b"//a", b"//a");
    }

    #[test]
    fn path_utils_normalize_nop_relative() {
        normalize_case(b"..", b"..");
        normalize_case(b"../", b"../");
        normalize_case(b"../", b"../");
        normalize_case(b"../..", b"../..");
        normalize_case(b"../../", b"../../");
    }

    #[test]
    fn path_utils_normalize_dot() {
        normalize_case(b"/./", b"/");
        normalize_case(b"/a/./b/./c/./", b"/a/b/c/");
        normalize_case(b"/./././", b"/");
        normalize_case(b"/a/./././b/", b"/a/b/");
    }

    #[test]
    fn path_utils_normalize_complex_absolute() {
        normalize_case(b"/a/./b/./c/./.././.././", b"/a/");
        normalize_case(b"/a//.//b//.//c//.//..//.//..//.//", b"/a/");
    }

    #[test]
    fn path_utils_normalize_complex_relative() {
        normalize_case(b"a/b/c/d/e/f/g/../a/../b/../../c/../../../d/../../../..", b".");
        normalize_case(b"a/b/c/d/e/f/g/../a/../../../../b/../../../c/../../d/..", b".");
    }

    #[test]
    fn path_utils_normalize_double_slash() {
        normalize_case(b"//", b"//");
        normalize_case(b".//", b"./");
        normalize_case(b"a////", b"a/");
        normalize_case(b"./a////", b"a/");
    }

    #[test]
    fn path_utils_normalize_parent() {
        normalize_case(b"/a/b/c/../../../", b"/");
        normalize_case(b"/a/../a/b/../b/c/../c/", b"/a/b/c/");
    }

    #[test]
    fn path_utils_normalize_unbalanced_absolute() {
        normalize_case(b"/../", b"/");
        normalize_case(b"/../a", b"/a");
        normalize_case(b"/a/b/c/../../../../../d", b"/d");
        normalize_case(b"/a/b/c/../../../../d", b"/d");
        normalize_case(b"/a/b/c/../../../d", b"/d");
        normalize_case(
            b"/home/username/Downloads/../../../../../Users/Example/Desktop/test.jpg",
            b"/Users/Example/Desktop/test.jpg",
        );
    }

    #[test]
    fn path_utils_normalize_unbalanced_relative() {
        normalize_case(b"./a/b/c/../../../", b".");
        normalize_case(b"a/b/c/../../../", b".");
        normalize_case(b"//a/b/c/../../../", b"//");
        normalize_case(b"./a/../../../", b"../../");
        normalize_case(b"a/../../../", b"../../");
        normalize_case(b"///a/../../../", b"//../../");
        normalize_case(b"//./a/../../../", b"//../../");
        normalize_case(b"../a/../../../", b"../../../");
        normalize_case(b"a/b/../c/../../d/../../../e/../../../../f", b"../../../../../f");
        normalize_case(b".../.../a/.../b/../c/../../d/../../../e/../../../.../../f", b"../f");
    }

    #[test]
    fn path_utils_normalize_unbalanced_relative_trailing() {
        normalize_case(b"./a/b/c/../../..", b".");
        normalize_case(b"a/b/c/../../..", b".");
        normalize_case(b"//a/b/c/../../..", b"//");
        normalize_case(b"./a/../../..", b"../..");
        normalize_case(b"a/../../..", b"../..");
        normalize_case(b"///a/../../..", b"//../..");
        normalize_case(b"//./a/../../..", b"//../..");
        normalize_case(b"../a/../../..", b"../../..");
    }

    #[test]
    fn path_utils_normalize_trailing_data() {
        normalize_case(b"/a/.X./b/../../c/c/d/..", b"/a/c/c/");
        {
            let mut path = buf(b"/..\x00../../a");
            let path_len = path_normalize(&mut path);
            assert_eq!(cstr(&path), b"/");
            assert_eq!(path_len as usize, cstr(&path).len());
        }
        {
            let mut path = buf(b"..\x00../../a");
            let path_len = path_normalize(&mut path);
            assert_eq!(cstr(&path), b"..");
            assert_eq!(path_len as usize, cstr(&path).len());
        }
    }

    #[test]
    fn path_utils_compare_normalized() {
        assert_eq!(path_cmp_normalized(b"/tmp/", b"/tmp"), 0);
        assert_eq!(path_cmp_normalized(b"c:\\tmp\\", b"c:/tmp/"), 0);
        assert_eq!(path_cmp_normalized(b"", b""), 0);
        assert_ne!(path_cmp_normalized(b"A", b"B"), 0);
    }

    fn parent_dir_case(input: &[u8], expect: &[u8]) {
        let mut path = buf(input);
        path_parent_dir(&mut path);
        assert_eq!(cstr(&path), expect);
    }

    #[test]
    fn path_utils_parent_dir_simple() {
        parent_dir_case(b"/a/b/", b"/a/");
        parent_dir_case(b"/a/b", b"/a/");
        parent_dir_case(b"/a", b"/");
    }

    #[test]
    fn path_utils_parent_dir_nop() {
        parent_dir_case(b"/", b"/");
        parent_dir_case(b"", b"");
        parent_dir_case(b".", b".");
        parent_dir_case(b"./", b"./");
        parent_dir_case(b".//", b".//");
        parent_dir_case(b"./.", b"./.");
    }

    #[test]
    fn path_utils_parent_dir_trailing_period() {
        parent_dir_case(b"/.../.../.../", b"/.../.../");
        parent_dir_case(b"/.../.../...", b"/.../.../");
        parent_dir_case(b"/a../b../c../", b"/a../b../");
        parent_dir_case(b"/a../b../c..", b"/a../b../");
        parent_dir_case(b"/a./b./c./", b"/a./b./");
        parent_dir_case(b"/a./b./c.", b"/a./b./");
    }

    #[test]
    fn path_utils_parent_dir_complex() {
        parent_dir_case(b"./a/", b"./");
        parent_dir_case(b"./a", b"./");
        parent_dir_case(b"../a/", b"../");
        parent_dir_case(b"../a", b"../");
        parent_dir_case(b"{test_variable}/a", b"{test_variable}/");
        parent_dir_case(b"/a/{test_variable}", b"/a/");
        parent_dir_case(b"{test_variable}/a/{test_variable}", b"{test_variable}/a/");
    }

    fn parent_dir_end_case(input: &[u8], offset_expect: i64) {
        assert_eq!(path_parent_dir_end(input, input.len()), offset_expect);
    }

    #[test]
    fn path_utils_parent_dir_end_simple() {
        parent_dir_end_case(b"/a/b", 2);
        parent_dir_end_case(b"/a/b/c", 4);
        parent_dir_end_case(b"/a", -1);
        parent_dir_end_case(b"a", -1);
    }

    #[test]
    fn path_utils_parent_dir_end_redundant() {
        parent_dir_end_case(b"/test///dir/./file", 11);
        parent_dir_end_case(b"/test/dir/subdir//file", 16);
        parent_dir_end_case(b"/a/./b", 2);
        parent_dir_end_case(b"a/./b", 1);
        parent_dir_end_case(b"./x", 1);
    }

    fn at_index_case(path: &[u8], index: i32, expect: Option<&[u8]>) {
        match (path_name_at_index(path, index), expect) {
            (None, None) => {}
            (Some((offset, len)), Some(expect)) => {
                assert_eq!(len, expect.len());
                assert_eq!(&path[offset..offset + len], expect);
            }
            (got, expect) => panic!("at_index {path:?} {index}: got {got:?}, expect {expect:?}"),
        }
    }

    #[test]
    fn path_utils_name_at_index_single() {
        at_index_case(b"/a", 0, Some(b"a"));
        at_index_case(b"/a/", 0, Some(b"a"));
        at_index_case(b"a/", 0, Some(b"a"));
        at_index_case(b"//a//", 0, Some(b"a"));
        at_index_case(b"a/b", 0, Some(b"a"));
        at_index_case(b"/a", 1, None);
        at_index_case(b"/a/", 1, None);
        at_index_case(b"a/", 1, None);
        at_index_case(b"//a//", 1, None);
    }

    #[test]
    fn path_utils_name_at_index_single_neg() {
        at_index_case(b"/a", -1, Some(b"a"));
        at_index_case(b"/a/", -1, Some(b"a"));
        at_index_case(b"a/", -1, Some(b"a"));
        at_index_case(b"//a//", -1, Some(b"a"));
        at_index_case(b"a/b", -1, Some(b"b"));
        at_index_case(b"/a", -2, None);
        at_index_case(b"/a/", -2, None);
        at_index_case(b"a/", -2, None);
        at_index_case(b"//a//", -2, None);
    }

    #[test]
    fn path_utils_name_at_index_double() {
        at_index_case(b"/ab", 0, Some(b"ab"));
        at_index_case(b"/ab/", 0, Some(b"ab"));
        at_index_case(b"ab/", 0, Some(b"ab"));
        at_index_case(b"//ab//", 0, Some(b"ab"));
        at_index_case(b"ab/c", 0, Some(b"ab"));
        at_index_case(b"/ab", 1, None);
        at_index_case(b"/ab/", 1, None);
        at_index_case(b"ab/", 1, None);
        at_index_case(b"//ab//", 1, None);
    }

    #[test]
    fn path_utils_name_at_index_doubl_neg() {
        at_index_case(b"/ab", -1, Some(b"ab"));
        at_index_case(b"/ab/", -1, Some(b"ab"));
        at_index_case(b"ab/", -1, Some(b"ab"));
        at_index_case(b"//ab//", -1, Some(b"ab"));
        at_index_case(b"ab/c", -1, Some(b"c"));
        at_index_case(b"/ab", -2, None);
        at_index_case(b"/ab/", -2, None);
        at_index_case(b"ab/", -2, None);
        at_index_case(b"//ab//", -2, None);
    }

    #[test]
    fn path_utils_name_at_index_misc() {
        at_index_case(b"/how/now/brown/cow", 0, Some(b"how"));
        at_index_case(b"/how/now/brown/cow", 1, Some(b"now"));
        at_index_case(b"/how/now/brown/cow", 2, Some(b"brown"));
        at_index_case(b"/how/now/brown/cow", 3, Some(b"cow"));
        at_index_case(b"/how/now/brown/cow", 4, None);
        at_index_case(b"/how/now/brown/cow/", 4, None);
    }

    #[test]
    fn path_utils_name_at_index_misc_neg() {
        at_index_case(b"/how/now/brown/cow", 0, Some(b"how"));
        at_index_case(b"/how/now/brown/cow", 1, Some(b"now"));
        at_index_case(b"/how/now/brown/cow", 2, Some(b"brown"));
        at_index_case(b"/how/now/brown/cow", 3, Some(b"cow"));
        at_index_case(b"/how/now/brown/cow", 4, None);
        at_index_case(b"/how/now/brown/cow/", 4, None);
    }

    #[test]
    fn path_utils_name_at_index_single_dot() {
        let s: &[u8] = b"./a/./b/./c/.";
        at_index_case(s, 0, Some(b"."));
        at_index_case(s, 1, Some(b"a"));
        at_index_case(s, 2, Some(b"b"));
        at_index_case(s, 3, Some(b"c"));
        at_index_case(s, 4, None);
    }

    #[test]
    fn path_utils_name_at_index_single_dot_neg() {
        let s: &[u8] = b"./a/./b/./c/.";
        at_index_case(s, -5, None);
        at_index_case(s, -4, Some(b"."));
        at_index_case(s, -3, Some(b"a"));
        at_index_case(s, -2, Some(b"b"));
        at_index_case(s, -1, Some(b"c"));
    }

    #[test]
    fn path_utils_name_at_index_single_dot_double_slash() {
        let s: &[u8] = b".//a//.//b//.//c//.//";
        at_index_case(s, 0, Some(b"."));
        at_index_case(s, 1, Some(b"a"));
        at_index_case(s, 2, Some(b"b"));
        at_index_case(s, 3, Some(b"c"));
        at_index_case(s, 4, None);
    }

    #[test]
    fn path_utils_name_at_index_single_dot_double_slash_neg() {
        let s: &[u8] = b".//a//.//b//.//c//.//";
        at_index_case(s, -5, None);
        at_index_case(s, -4, Some(b"."));
        at_index_case(s, -3, Some(b"a"));
        at_index_case(s, -2, Some(b"b"));
        at_index_case(s, -1, Some(b"c"));
    }

    #[test]
    fn path_utils_name_at_index_single_dot_series() {
        at_index_case(b"abc/././/././xyz", 0, Some(b"abc"));
        at_index_case(b"abc/././/././xyz", 1, Some(b"xyz"));
        at_index_case(b"abc/././/././xyz", 2, None);
    }

    #[test]
    fn path_utils_name_at_index_single_dot_series_neg() {
        at_index_case(b"abc/././/././xyz", -3, None);
        at_index_case(b"abc/././/././xyz", -2, Some(b"abc"));
        at_index_case(b"abc/././/././xyz", -1, Some(b"xyz"));
    }

    #[test]
    fn path_utils_name_at_index_misc_complex() {
        at_index_case(b"how//now/brown/cow", 0, Some(b"how"));
        at_index_case(b"//how///now//brown/cow", 1, Some(b"now"));
        at_index_case(b"/how/now///brown//cow", 2, Some(b"brown"));
        at_index_case(b"/how/now/brown/cow///", 3, Some(b"cow"));
        at_index_case(b"/how/now/brown//cow", 4, None);
        at_index_case(b"how/now/brown//cow/", 4, None);
    }

    #[test]
    fn path_utils_name_at_index_misc_complex_neg() {
        at_index_case(b"how//now/brown/cow", -4, Some(b"how"));
        at_index_case(b"//how///now//brown/cow", -3, Some(b"now"));
        at_index_case(b"/how/now///brown//cow", -2, Some(b"brown"));
        at_index_case(b"/how/now/brown/cow///", -1, Some(b"cow"));
        at_index_case(b"/how/now/brown//cow", -5, None);
        at_index_case(b"how/now/brown//cow/", -5, None);
    }

    #[test]
    fn path_utils_name_at_index_none_complex() {
        at_index_case(b"", 0, None);
        at_index_case(b"/", 0, None);
        at_index_case(b"//", 0, None);
        at_index_case(b"///", 0, None);
    }

    #[test]
    fn path_utils_name_at_index_none_complex_neg() {
        at_index_case(b"", -1, None);
        at_index_case(b"/", -1, None);
        at_index_case(b"//", -1, None);
        at_index_case(b"///", -1, None);
    }

    #[test]
    fn path_utils_is_unc() {
        assert!(path_is_unc(b"\\\\server_name\\share_name"));
        assert!(path_is_unc(b"\\\\.\\C:\\file.txt"));
        assert!(path_is_unc(b"\\\\?\\C:\\file.txt"));
        assert!(!path_is_unc(b""));
        assert!(!path_is_unc(b"."));
        assert!(!path_is_unc(b"..\\relative\\path"));
        assert!(!path_is_unc(b".\\relative\\path"));
        assert!(!path_is_unc(b"\\a_single_backslash"));
        assert!(!path_is_unc(b"//must_be_backslashes"));
    }

    #[test]
    fn path_utils_normalize_unc() {
        // Windows-only in the original; ported against the Windows variant.
        let cases: &[(&[u8], &[u8])] = &[
            (b"\\\\?\\C:\\dir\\file", b"C:\\dir\\file"),
            (b"\\\\?\\UNC\\server\\share\\dir", b"\\\\server\\share\\dir"),
            (b"\\\\?\\UNC\\server\\share", b"\\\\server\\share\\"),
            (b"C:\\dir\\file", b"C:\\dir\\file"),
            (b"\\\\server\\share\\dir", b"\\\\server\\share\\dir"),
        ];
        for &(input, expect) in cases {
            let mut path = buf(input);
            path_normalize_unc(&mut path);
            assert_eq!(cstr(&path), expect);
        }
    }

    #[test]
    fn path_utils_is_win32_drive() {
        assert!(path_is_win32_drive(b"E:\\file.txt"));
        assert!(path_is_win32_drive(b"E:/file.txt"));
        assert!(path_is_win32_drive(b"E:/"));
        assert!(path_is_win32_drive(b"E:\\"));
        assert!(path_is_win32_drive(b"E:"));
        assert!(path_is_win32_drive(b"e:"));
        assert!(!path_is_win32_drive(b""));
        assert!(!path_is_win32_drive(b"."));
        assert!(!path_is_win32_drive(b"Ef"));
        assert!(!path_is_win32_drive(b"1:"));
        assert!(!path_is_win32_drive(b"../file"));
        assert!(!path_is_win32_drive(b"\\\\server_name\\share_name"));
        assert!(!path_is_win32_drive(b"\\\\?\\C:\\file.txt"));
        assert!(!path_is_win32_drive(b"//relative.txt"));
    }

    #[test]
    fn path_utils_is_win32_drive_only() {
        assert!(!path_is_win32_drive_only(b"E:\\file.txt"));
        assert!(!path_is_win32_drive_only(b"E:/file.txt"));
        assert!(!path_is_win32_drive_only(b"E:/"));
        assert!(!path_is_win32_drive_only(b"E:\\"));
        assert!(path_is_win32_drive_only(b"E:"));
        assert!(path_is_win32_drive_only(b"e:"));
        assert!(!path_is_win32_drive_only(b""));
        assert!(!path_is_win32_drive_only(b"."));
        assert!(!path_is_win32_drive_only(b"Ef"));
        assert!(!path_is_win32_drive_only(b"1:"));
        assert!(!path_is_win32_drive_only(b"../file"));
        assert!(!path_is_win32_drive_only(b"\\\\server_name\\share_name"));
        assert!(!path_is_win32_drive_only(b"\\\\?\\C:\\file.txt"));
        assert!(!path_is_win32_drive_only(b"//relative.txt"));
    }

    #[test]
    fn path_utils_is_win32_drive_with_slash() {
        assert!(path_is_win32_drive_with_slash(b"E:\\file.txt"));
        assert!(path_is_win32_drive_with_slash(b"E:/file.txt"));
        assert!(path_is_win32_drive_with_slash(b"E:/"));
        assert!(path_is_win32_drive_with_slash(b"E:\\"));
        assert!(!path_is_win32_drive_with_slash(b"E:"));
        assert!(!path_is_win32_drive_with_slash(b"e:"));
        assert!(!path_is_win32_drive_with_slash(b"Ef"));
        assert!(!path_is_win32_drive_with_slash(b"1:"));
        assert!(!path_is_win32_drive_with_slash(b"../file"));
        assert!(!path_is_win32_drive_with_slash(b"\\\\server_name\\share_name"));
        assert!(!path_is_win32_drive_with_slash(b"\\\\?\\C:\\file.txt"));
        assert!(!path_is_win32_drive_with_slash(b"//relative.txt"));
    }

    fn join_case(expect: &[u8], out_size: usize, parts: &[&[u8]]) {
        let mut result = vec![0u8; out_size + 1024];
        result[out_size] = 0;
        path_join_array(&mut result[..out_size], parts);
        assert_eq!(cstr(&result), expect);
        assert_eq!(result[out_size], 0);
    }

    #[test]
    fn path_utils_join_nop() {
        join_case(b"", 100, &[b""]);
        join_case(b"", 100, &[b"", b""]);
        join_case(b"", 100, &[b"", b"", b""]);
        join_case(b"/", 100, &[b"/", b"", b""]);
        join_case(b"/", 100, &[b"/", b"/"]);
        join_case(b"/", 100, &[b"/", b"", b"/"]);
        join_case(b"/", 100, &[b"/", b"", b"/", b""]);
    }

    #[test]
    fn path_utils_join_single() {
        join_case(b"test", 100, &[b"test"]);
        join_case(b"", 100, &[b""]);
        join_case(b"a", 100, &[b"a"]);
        join_case(b"/a", 100, &[b"/a"]);
        join_case(b"a/", 100, &[b"a/"]);
        join_case(b"/a/", 100, &[b"/a/"]);
        join_case(b"/a/", 100, &[b"/a//"]);
        join_case(b"//a/", 100, &[b"//a//"]);
    }

    #[test]
    fn path_utils_join_triple() {
        join_case(b"/a/b/c", 100, &[b"/a", b"b", b"c"]);
        join_case(b"/a/b/c", 100, &[b"/a/", b"/b/", b"/c"]);
        join_case(b"/a/b/c", 100, &[b"/a/b/", b"/c"]);
        join_case(b"/a/b/c", 100, &[b"/a/b/c"]);
        join_case(b"/a/b/c", 100, &[b"/", b"a/b/c"]);
        join_case(b"/a/b/c/", 100, &[b"/a/", b"/b/", b"/c/"]);
        join_case(b"/a/b/c/", 100, &[b"/a/b/c/"]);
        join_case(b"/a/b/c/", 100, &[b"/a/b/", b"/c/"]);
        join_case(b"/a/b/c/", 100, &[b"/a/b/c", b"/"]);
        join_case(b"/a/b/c/", 100, &[b"/", b"a/b/c", b"/"]);
    }

    #[test]
    fn path_utils_join_truncate_short() {
        join_case(b"", 1, &[b"/"]);
        join_case(b"/", 2, &[b"/"]);
        join_case(b"a", 2, &[b"", b"aa"]);
        join_case(b"a", 2, &[b"", b"a/"]);
        join_case(b"a/b", 4, &[b"a", b"bc"]);
        join_case(b"ab/", 4, &[b"ab", b"c"]);
        join_case(b"/a/", 4, &[b"/a", b"b"]);
        join_case(b"/a/", 4, &[b"/a/", b"b/"]);
        join_case(b"/a/", 4, &[b"/a", b"/b/"]);
        join_case(b"/a/", 4, &[b"/", b"a/b/"]);
        join_case(b"//a", 4, &[b"//", b"a/b/"]);
        join_case(b"/a/b", 5, &[b"/a", b"b", b"c"]);
    }

    #[test]
    fn path_utils_join_truncate_long() {
        join_case(b"", 1, &[b"//", b"//longer", b"path"]);
        join_case(b"/", 2, &[b"//", b"//longer", b"path"]);
        join_case(b"//", 3, &[b"//", b"//longer", b"path"]);
        join_case(b"//l", 4, &[b"//", b"//longer", b"path"]);
        join_case(b"//longe", 8, &[b"//", b"//longer", b"path"]);
        join_case(b"//longer", 9, &[b"//", b"//longer", b"path"]);
        join_case(b"//longer/", 10, &[b"//", b"//longer", b"path"]);
        join_case(b"//longer/p", 11, &[b"//", b"//longer", b"path"]);
        join_case(b"//longer/pa", 12, &[b"//", b"//longer", b"path"]);
        join_case(b"//longer/pat", 13, &[b"//", b"//longer", b"path"]);
        join_case(b"//longer/path", 14, &[b"//", b"//longer", b"path"]);
        join_case(b"//longer/path", 14, &[b"//", b"//longer", b"path/"]);
        join_case(b"//longer/path/", 15, &[b"//", b"//longer", b"path/"]);
        join_case(b"//longer/path/", 15, &[b"//", b"//longer", b"path/", b"trunc"]);
        join_case(b"//longer/path/t", 16, &[b"//", b"//longer", b"path/", b"trunc"]);
    }

    #[test]
    fn path_utils_join_complex() {
        join_case(b"/a/b/c/d/e/f/g/", 100, &[b"/", b"a/b", b"//////c/d", b"", b"e", b"f", b"g//"]);
        join_case(
            b"/aa/bb/cc/dd/ee/ff/gg/",
            100,
            &[b"/", b"aa/bb", b"//////cc/dd", b"", b"ee", b"ff", b"gg//"],
        );
        join_case(b"1/2/3/", 100, &[b"1", b"////////", b"", b"2", b"3///"]);
    }

    #[test]
    fn path_utils_join_relative_prefix() {
        join_case(b"//a/b/c", 100, &[b"//a", b"b", b"c"]);
        join_case(b"//a/b/c", 100, &[b"//", b"//a//", b"//b//", b"//c"]);
        join_case(b"//a/b/c", 100, &[b"//", b"//", b"a", b"//", b"b", b"//", b"c"]);
    }

    fn append_case(expect: &[u8], size: usize, path: &[u8], filename: &[u8]) {
        let mut result = buf_size(path, size + 1024);
        path_append(&mut result[..size], filename);
        assert_eq!(cstr(&result), expect);
    }

    #[test]
    fn path_utils_append_file() {
        append_case(b"a/b", 100, b"a", b"b");
        append_case(b"a/b", 100, b"a/", b"b");
    }

    #[test]
    fn path_utils_append_file_truncate() {
        append_case(b"/A", 3, b"/", b"ABC");
        append_case(b"/", 2, b"/", b"test");
        append_case(b"X", 2, b"X", b"ABC");
        append_case(b"X/", 3, b"X/", b"ABC");
    }

    #[test]
    fn path_utils_frame() {
        let cases: &[(&[u8], i32, i32, bool, &[u8])] = &[
            (b"", 123, 1, true, b"123"),
            (b"", 123, 12, true, b"000000000123"),
            (b"test_", 123, 1, true, b"test_123"),
            (b"test_", 1, 12, true, b"test_000000000001"),
            (b"test_############", 1, 0, true, b"test_000000000001"),
            (b"test_#_#_middle", 123, 0, true, b"test_#_123_middle"),
            (b"", 123, 0, false, b""),
            (b"test_middle", 123, 0, false, b"test_middle"),
            (b"test_####", -1, 4, true, b"test_-0001"),
            (b"test_####", -100, 4, true, b"test_-0100"),
        ];
        for &(init, frame, digits, expect_ret, expect) in cases {
            let mut path = buf(init);
            let ret = path_frame(&mut path, FILE_MAX, frame, digits);
            assert_eq!(ret, expect_ret);
            assert_eq!(cstr(&path), expect);
        }
        {
            let mut path = vec![b'#'; FILE_MAX * 2];
            let last = path.len() - 1;
            path[last] = 0;
            let ret = path_frame(&mut path, FILE_MAX * 2, 123456789, 0);
            assert!(ret);
            assert!(cstr(&path).ends_with(b"0123456789"));
        }
        {
            let mut path = vec![0xffu8; 8 + 5];
            let last = path.len() - 1;
            path[last] = 0;
            strncpy_rlen(&mut path[..8], b"test_ab");
            let ret = path_frame(&mut path, 8, 123, 4);
            assert!(!ret);
            assert_eq!(cstr(&path), b"test_ab");
            assert_eq!(cstr(&path[8..]), b"\xff\xff\xff\xff");
        }
    }

    #[test]
    fn path_utils_split_dirfile() {
        let cases: &[(&[u8], &[u8], &[u8])] = &[
            (b"", b"", b""),
            (b"/", b"/", b""),
            (b"fileonly", b"", b"fileonly"),
            (b"dironly/", b"dironly/", b""),
            (b"/a/b", b"/a/", b"b"),
        ];
        for &(path, expect_dir, expect_file) in cases {
            let mut dir = buf(b"");
            let mut file = buf(b"");
            path_split_dir_file(path, &mut dir, &mut file);
            assert_eq!(cstr(&dir), expect_dir);
            assert_eq!(cstr(&file), expect_file);
        }
        {
            let path: &[u8] = b"/dirtoobig/filetoobig";
            let mut dir = [0u8; 5];
            let mut file = [0u8; 5];
            path_split_dir_file(path, &mut dir, &mut file);
            assert_eq!(cstr(&dir), b"/dir");
            assert_eq!(cstr(&file), b"file");
            path_split_dir_file(path, &mut dir[..1], &mut file[..1]);
            assert_eq!(cstr(&dir), b"");
            assert_eq!(cstr(&file), b"");
        }
    }

    #[test]
    fn path_utils_frame_strip() {
        let cases: &[(&[u8], &[u8], &[u8])] = &[
            (b"", b"", b""),
            (b"nonum.abc", b"nonum", b".abc"),
            (b"fileonly.001.abc", b"fileonly.###", b".abc"),
            (b"/abspath/to/somefile.001.abc", b"/abspath/to/somefile.###", b".abc"),
            (b"/ext/longer/somefile.001.alembic", b"/ext/longer/somefile.###", b".alembic"),
            (b"/ext/shorter/somefile.123001.abc", b"/ext/shorter/somefile.######", b".abc"),
            (b"1234567890.png", b"##########", b".png"),
            (b"12345678901.png", b"12345678901", b".png"),
        ];
        for &(input, expect_path, expect_ext) in cases {
            let mut path = buf(input);
            let mut ext = buf(b"");
            path_frame_strip(&mut path, &mut ext);
            assert_eq!(cstr(&path), expect_path);
            assert_eq!(cstr(&ext), expect_ext);
        }
    }

    #[test]
    fn path_utils_extension() {
        assert_eq!(path_extension(b"some.def/file"), None);
        assert_eq!(path_extension(b"Text"), None);
        assert_eq!(path_extension("Text…001".as_bytes()), None);
        assert_eq!(path_extension(b".hidden"), None);
        assert_eq!(path_extension(b".hidden/"), None);
        assert_eq!(path_extension(b"/.hidden"), None);
        assert_eq!(path_extension(b"dir/.hidden"), None);
        assert_eq!(path_extension(b"/dir/.hidden"), None);
        assert_eq!(path_extension(b"."), None);
        assert_eq!(path_extension(b".."), None);
        assert_eq!(path_extension(b"..."), None);
        assert_eq!(path_extension(b"...a."), Some(&b"."[..]));
        assert_eq!(path_extension(b"...a.."), Some(&b"."[..]));
        assert_eq!(path_extension(b"...a../"), None);
        assert_eq!(path_extension(b"some/file."), Some(&b"."[..]));
        assert_eq!(path_extension(b"some/file.tar.gz"), Some(&b".gz"[..]));
        assert_eq!(path_extension(b"some.def/file.abc"), Some(&b".abc"[..]));
        assert_eq!(path_extension(b"C:\\some.def\\file.abc"), Some(&b".abc"[..]));
        assert_eq!(path_extension(b"Text.001"), Some(&b".001"[..]));
    }

    #[test]
    fn path_utils_extension_check() {
        // (path, ext, expect_ext): result is true exactly when ext == expect_ext.
        let cases: &[(&[u8], &[u8], &[u8])] = &[
            (b"a/b/c.exe", b".exe", b".exe"),
            (b"correct/path/to/file.h", b".h", b".h"),
            (b"correct/path/to/file.BLEND", b".BLEND", b".BLEND"),
            (b"../tricky/path/to/file.h", b".h", b".h"),
            (b"../dirty//../path\\to/file.h", b".h", b".h"),
            (
                b"a/b/c.veryveryverylonglonglongextension",
                b".veryveryverylonglonglongextension",
                b".veryveryverylonglonglongextension",
            ),
            (b"filename.PNG", b"pnG", b"pnG"),
            (b"a/b/c.h.exe", b".exe", b".exe"),
            (b"a/b/c.h.exe", b"exe", b"exe"),
            (b"a/b/c.exe", b"c.exe", b"c.exe"),
            (b"a/b/noext", b"noext", b"noext"),
            (b"a/b/c.exe", b".png", b".exe"),
            (b"a/b/c.exe", b"c.png", b".exe"),
            (b"a/b/s.l", b"l.s", b"s.l"),
            (b".hiddenfolder", b"", b".hiddenfolder"),
            (b"../dirty//../path\\to/actual.h.file.ext", b".h", b".ext"),
            (b"..\\dirty//../path//to/.hiddenfile.JPEG", b".hiddenfile", b".JPEG"),
        ];
        for &(path, ext, expect_ext) in cases {
            assert_eq!(path_extension_check(path, ext), ext == expect_ext);
        }
    }

    fn extension_replace_case(input: &[u8], ext: &[u8], expect_result: bool, expect: &[u8], maxlen: usize) {
        let mut path = buf(input);
        let ret = path_extension_replace(&mut path, maxlen, ext);
        assert_eq!(ret, expect_result);
        assert_eq!(cstr(&path), expect);
    }

    #[test]
    fn path_utils_extension_replace() {
        extension_replace_case(b"test", b".txt", true, b"test.txt", FILE_MAX);
        extension_replace_case(b"test.", b".txt", true, b"test.txt", FILE_MAX);
        extension_replace_case(b"test..", b".txt", true, b"test..txt", FILE_MAX);
        extension_replace_case(b"test.txt", b".txt", true, b"test.txt", FILE_MAX);
        extension_replace_case(b"test.ext", b".txt", true, b"test.txt", FILE_MAX);
        extension_replace_case(b"test", b"_txt", true, b"test_txt", FILE_MAX);
        extension_replace_case(b"test.ext", b"_txt", true, b"test_txt", FILE_MAX);
        extension_replace_case(b"test", b"", true, b"test", FILE_MAX);
        extension_replace_case(b"test.txt", b"", true, b"test", FILE_MAX);
        extension_replace_case(b"test", b"", true, b"test", FILE_MAX);
        extension_replace_case(b"", b"_txt", true, b"_txt", FILE_MAX);
        extension_replace_case(b"", b"", true, b"", FILE_MAX);
        extension_replace_case(b".hidden", b".hidden", true, b".hidden.hidden", FILE_MAX);
        extension_replace_case(b"..hidden", b".hidden", true, b"..hidden.hidden", FILE_MAX);
        extension_replace_case(b"._.hidden", b".hidden", true, b"._.hidden", FILE_MAX);
    }

    #[test]
    fn path_utils_extension_replace_overflow() {
        extension_replace_case(b"test", b".txt", false, b"test", 0);
        extension_replace_case(b"test", b".txt", false, b"test", 1);
        extension_replace_case(b"test", b".txt", false, b"test", 8);
        extension_replace_case(b"test", b".txt", true, b"test.txt", 9);
        extension_replace_case(b"test.xx", b".txt", false, b"test.xx", 8);
        extension_replace_case(b"test.xx", b".txt", true, b"test.txt", 9);
    }

    fn extension_ensure_case(input: &[u8], ext: &[u8], expect_result: bool, expect: &[u8], maxlen: usize) {
        let mut path = buf(input);
        let ret = path_extension_ensure(&mut path, maxlen, ext);
        assert_eq!(ret, expect_result);
        assert_eq!(cstr(&path), expect);
    }

    #[test]
    fn path_utils_extension_ensure() {
        extension_ensure_case(b"test", b".txt", true, b"test.txt", FILE_MAX);
        extension_ensure_case(b"test.", b".txt", true, b"test.txt", FILE_MAX);
        extension_ensure_case(b"test..", b".txt", true, b"test.txt", FILE_MAX);
        extension_ensure_case(b"test.txt", b".txt", true, b"test.txt", FILE_MAX);
        extension_ensure_case(b"test.ext", b".txt", true, b"test.ext.txt", FILE_MAX);
        extension_ensure_case(b"test", b"_txt", true, b"test_txt", FILE_MAX);
        extension_ensure_case(b"test.ext", b"_txt", true, b"test.ext_txt", FILE_MAX);
        extension_ensure_case(b"test.txt", b"", true, b"test.txt", FILE_MAX);
        extension_ensure_case(b"test", b"", true, b"test", FILE_MAX);
        extension_ensure_case(b"", b"_txt", true, b"_txt", FILE_MAX);
        extension_ensure_case(b"", b"", true, b"", FILE_MAX);
        extension_ensure_case(b".hidden", b".hidden", true, b".hidden.hidden", FILE_MAX);
        extension_ensure_case(b"..hidden", b".hidden", true, b"..hidden.hidden", FILE_MAX);
        extension_ensure_case(b"._.hidden", b".hidden", true, b"._.hidden", FILE_MAX);
    }

    #[test]
    fn path_utils_extension_ensure_overflow() {
        extension_ensure_case(b"test", b".txt", false, b"test", 0);
        extension_ensure_case(b"test", b".txt", false, b"test", 1);
        extension_ensure_case(b"test", b".txt", false, b"test", 8);
        extension_ensure_case(b"test", b".txt", true, b"test.txt", 9);
    }

    #[test]
    fn path_utils_frame_check_chars() {
        let cases: &[(&[u8], bool)] = &[
            (b"a#", true),
            (b"aaaaa#", true),
            (b"#aaaaa", true),
            (b"a##.###", true),
            (b"####.abc#", true),
            (b"path/to/chars/a#", true),
            (b"path/to/chars/123#123.exe", true),
            (b"&", false),
            (b"\x1d", false),
            (b"path#/to#/chars#/$.h", false),
            (b"path#/to#/chars#/nochars.h", false),
            (b"..\\dirty\\path#/..//to#\\chars#/nochars.h", false),
            (b"..\\dirty\\path#/..//to#/chars#\\nochars.h", false),
        ];
        for &(path, expect) in cases {
            assert_eq!(path_frame_check_chars(path), expect);
        }
    }

    #[test]
    fn path_utils_frame_range() {
        let dummy = -1;
        let cases: &[(&[u8], i32, i32, i32, &[u8])] = &[
            (b"#", 1, 2, dummy, b"1-2"),
            (b"##", 1, 2, dummy, b"01-02"),
            (b"##", 1000, 2000, dummy, b"1000-2000"),
            (b"###", 100, 200, dummy, b"100-200"),
            (b"###", 8, 9, dummy, b"008-009"),
            (b"", 100, 200, 1, b"100-200"),
            (b"", 123, 321, 4, b"0123-0321"),
            (b"", 1, 0, 20, b"00000000000000000001-00000000000000000000"),
        ];
        for &(input, sta, end, digits, expect) in cases {
            let mut path = buf(input);
            // The original passes digits=-1 as a dummy when hashes are
            // present; ensure_digits is only called for non-zero digits in
            // the original, and a negative count appends nothing there
            // either because a hash already exists. Model that here.
            let effective_digits = if digits < 0 { 0 } else { digits };
            let ret = path_frame_range(&mut path, FILE_MAX, sta, end, effective_digits);
            assert!(ret);
            assert_eq!(cstr(&path), expect);
        }
        {
            let mut path = vec![0xffu8; 8 + 5];
            let last = path.len() - 1;
            path[last] = 0;
            strncpy_rlen(&mut path[..8], b"test_ab");
            assert!(!path_frame_range(&mut path, 8, 1, 2, 4));
            assert_eq!(cstr(&path), b"test_ab");
            assert_eq!(cstr(&path[8..]), b"\xff\xff\xff\xff");
        }
    }

    #[test]
    fn path_utils_frame_get() {
        let cases: &[(&[u8], i32, i32, bool)] = &[
            (b"001.avi", 1, 3, true),
            (b"0000299.ext", 299, 7, true),
            (b"path/to/frame_2810.dummy_quite_long_extension", 2810, 4, true),
            (b"notframe_7_frame00018.bla", 18, 5, true),
            (b"1234567890.png", 1234567890, 10, true),
            (b"12345678901.png", -1, 11, false),
            (b"nonum.abc", -1, 0, false),
            (b"", -1, -1, false),
        ];
        for &(path, expect_frame, expect_numdigits, expect_valid) in cases {
            let (ret, frame, numdigits) = path_frame_get(path);
            assert_eq!(ret, expect_valid);
            assert_eq!(frame, expect_frame);
            assert_eq!(numdigits, expect_numdigits);
        }
    }

    #[test]
    fn path_utils_sequence_decode() {
        let cases: &[(&[u8], i32, &[u8], &[u8], u16)] = &[
            (b"file_123.txt", 123, b"file_", b".txt", 3),
            (b"file_123.321", 123, b"file_", b".321", 3),
            (b".file_123.txt", 123, b".file_", b".txt", 3),
            (b"file.txt", 0, b"file", b".txt", 0),
            (b"file.123", 0, b"file", b".123", 0),
            (b"file", 0, b"file", b"", 0),
            (b"file_123.txt/", 0, b"file_123.txt/", b"", 0),
        ];
        for &(path, expect_result, expect_head, expect_tail, expect_numdigits) in cases {
            let mut head = buf(b"");
            let mut tail = buf(b"");
            let (result, numdigits) = path_sequence_decode(path, &mut head, &mut tail);
            assert_eq!(result, expect_result);
            assert_eq!(cstr(&head), expect_head);
            assert_eq!(cstr(&tail), expect_tail);
            assert_eq!(numdigits, expect_numdigits);
        }
    }

    #[test]
    fn path_utils_suffix() {
        let cases: &[(&[u8], usize, &[u8], &[u8], bool, &[u8])] = &[
            (b"file.txt", FILE_MAX, b"_", b"123", true, b"file_123.txt"),
            (b"/dir/file.txt", FILE_MAX, b"_", b"123", true, b"/dir/file_123.txt"),
            (b"file", FILE_MAX, b"_", b"123", true, b"file_123"),
            (b"/dir/file", FILE_MAX, b"_", b"123", true, b"/dir/file_123"),
            (b"file.txt", FILE_MAX, b"", b"", true, b"file.txt"),
            (b"file.txt", 10, b"A", b"B", false, b"file.txt"),
            (b"file.txt", 11, b"A", b"B", true, b"fileAB.txt"),
            (b"", FILE_MAX, b"_", b"123", true, b"_123"),
            (b"", FILE_MAX, b"", b"", true, b""),
            (b"file.txt", FILE_MAX, b"_", b"1234567890", true, b"file_1234567890.txt"),
            (b"file.txt1234567890", FILE_MAX, b"_", b"123", true, b"file_123.txt1234567890"),
        ];
        for &(input, max, sep, suffix, expect_result, expect) in cases {
            let mut path = buf(input);
            let result = path_suffix(&mut path, max, suffix, sep);
            assert_eq!(result, expect_result);
            assert_eq!(cstr(&path), expect);
        }
    }

    #[test]
    fn path_util_slash_find() {
        let cases: &[(&[u8], usize)] = &[
            (b"/", 0),
            (b"\\", 0),
            (b"\\tmp\\", 0),
            (b"/tmp\\", 0),
            (b"\\tmp/", 0),
            (b"/tmp/", 0),
            (b"tmp\\", 3),
            (b"tmp/", 3),
        ];
        for &(path, expect_index) in cases {
            assert_eq!(path_slash_find(path), Some(expect_index));
        }
        assert_eq!(path_slash_find(b"no_slashes"), None);
        assert_eq!(path_slash_find(b""), None);
        assert_eq!(path_slash_find(b"."), None);
    }

    #[test]
    fn path_util_slash_r_find() {
        let cases: &[(&[u8], usize)] = &[
            (b"/", 0),
            (b"\\", 0),
            (b"\\tmp\\", 4),
            (b"/tmp\\", 4),
            (b"\\tmp/", 4),
            (b"/tmp/", 4),
            (b"tmp\\", 3),
            (b"tmp/", 3),
            (b"/tmp", 0),
            (b"\\tmp", 0),
        ];
        for &(path, expect_index) in cases {
            let result = path_slash_rfind(path).unwrap();
            assert_eq!(&path[result..], &path[expect_index..]);
        }
        assert_eq!(path_slash_rfind(b"no_slashes"), None);
        assert_eq!(path_slash_rfind(b""), None);
        assert_eq!(path_slash_rfind(b"."), None);
    }

    #[test]
    fn path_util_slash_ensure() {
        let cases: &[(&[u8], usize, &[u8], usize)] = &[
            (b"/tmp", FILE_MAX, b"/tmp/", 5),
            (b"", FILE_MAX, b"/", 1),
            (b"", 2, b"/", 1),
            (b"/tmp/", FILE_MAX, b"/tmp/", 5),
            (b"/", FILE_MAX, b"/", 1),
            (b"", 1, b"", 0),
            (b"/tmp", 5, b"/tmp", 4),
        ];
        for &(input, size, expect, length_expect) in cases {
            let mut path = buf_size(input, size);
            let result = path_slash_ensure(&mut path[..size]);
            assert_eq!(cstr(&path), expect);
            assert_eq!(result, length_expect);
        }
    }

    #[test]
    fn path_util_slash_r_strip() {
        let cases: &[(&[u8], &[u8])] = &[
            (b"/brown/cow/", b"/brown/cow"),
            (b"/brown/cow", b"/brown/cow"),
            (b"/brown/", b"/brown"),
            (b"/brown", b"/brown"),
            (b"/brown/../", b"/brown/.."),
            (b"/brown/..", b"/brown/.."),
            (b"/brown///", b"/brown"),
            (b"/", b""),
            (b"", b""),
            (b".", b"."),
        ];
        for &(input, expect) in cases {
            let mut path = buf(input);
            path_slash_rstrip_pub(&mut path);
            assert_eq!(cstr(&path), expect);
        }
    }

    #[test]
    fn path_util_slash_skip() {
        let cases: &[(&[u8], &[u8])] = &[
            (b"/brown", b"brown"),
            (b"brown", b"brown"),
            (b"////brown", b"brown"),
            (b"/../brown", b"../brown"),
            (b"../brown", b"../brown"),
            (b"/", b""),
            (b"/////", b""),
            (b"", b""),
            (b".", b"."),
        ];
        for &(input, expect) in cases {
            let skipped = path_slash_skip(input);
            assert_eq!(&input[skipped..], expect);
        }
    }

    #[test]
    fn path_util_slash_native() {
        // POSIX branch of the original.
        let cases: &[(&[u8], &[u8])] = &[
            (b"/", b"/"),
            (b"\\", b"/"),
            (b"\\tmp\\", b"/tmp/"),
            (b"/tmp\\", b"/tmp/"),
            (b"\\tmp/", b"/tmp/"),
            (b"/tmp/", b"/tmp/"),
            (b"tmp\\", b"tmp/"),
            (b"tmp/", b"tmp/"),
            (b"..\\tmp\\", b"../tmp/"),
            (b"../tmp/", b"../tmp/"),
            (b"/tmp", b"/tmp"),
            (b"\\tmp", b"/tmp"),
            (b"tmp", b"tmp"),
            (b"", b""),
            (b".", b"."),
            (b"\\\\server\\share", b"\\\\server/share"),
            (b"\\\\server/share", b"\\\\server/share"),
            (b"\\\\?\\server\\share", b"\\\\?\\server/share"),
            (b"\\\\?\\server/share", b"\\\\?\\server/share"),
            (b"\\\\?\\home\\user\\file.txt", b"\\\\?\\home/user/file.txt"),
            (b"\\\\?\\home\\user/file.txt", b"\\\\?\\home/user/file.txt"),
        ];
        for &(input, expect) in cases {
            let mut path = buf(input);
            path_slash_native(&mut path);
            assert_eq!(cstr(&path), expect);
        }
        // Windows branch of the original, against the Windows variant.
        let cases_win: &[(&[u8], &[u8])] = &[
            (b"C:/", b"C:\\"),
            (b"C:\\", b"C:\\"),
            (b"C:\\tmp\\", b"C:\\tmp\\"),
            (b"C:/tmp\\", b"C:\\tmp\\"),
            (b"C:\\tmp/", b"C:\\tmp\\"),
            (b"C:/tmp/", b"C:\\tmp\\"),
            (b"tmp\\", b"tmp\\"),
            (b"tmp/", b"tmp\\"),
            (b"..\\tmp\\", b"..\\tmp\\"),
            (b"../tmp/", b"..\\tmp\\"),
            (b"C:/tmp", b"C:\\tmp"),
            (b"C:\\tmp", b"C:\\tmp"),
            (b"tmp", b"tmp"),
            (b"", b""),
            (b".", b"."),
            (b"\\\\server\\share", b"\\\\server\\share"),
            (b"\\\\server/share", b"\\\\server\\share"),
            (b"\\\\?\\server\\share", b"\\\\?\\server\\share"),
            (b"\\\\?\\server/share", b"\\\\?\\server\\share"),
            (b"\\\\?\\C:\\file.txt", b"\\\\?\\C:\\file.txt"),
            (b"\\\\?\\C:/file.txt", b"\\\\?\\C:\\file.txt"),
        ];
        for &(input, expect) in cases_win {
            let mut path = buf(input);
            path_slash_native_windows(&mut path);
            assert_eq!(cstr(&path), expect);
        }
    }

    fn rel_case(abs_path: &[u8], ref_path: &[u8], expect: &[u8]) {
        let mut path = buf(abs_path);
        path_rel(&mut path, ref_path);
        assert_eq!(cstr(&path), expect);
    }

    #[test]
    fn path_utils_rel_path_simple() {
        rel_case(b"/foo/bar/blender.blend", b"/foo/bar/", b"//blender.blend");
    }

    #[test]
    fn path_utils_rel_path_simple_subdir() {
        rel_case(b"/foo/bar/blender.blend", b"/foo/bar", b"//bar/blender.blend");
    }

    #[test]
    fn path_utils_rel_path_same_dir() {
        rel_case(b"/foo/bar", b"/foo/bar/", b"//");
        rel_case(b"/foo/bar/", b"/foo/bar/", b"//");
    }

    #[test]
    fn path_utils_rel_path_parent_dir() {
        rel_case(b"/foo/baz/blender.blend", b"/foo/bar/", b"//../baz/blender.blend");
        rel_case(b"/foo/barz/blender.blend", b"/foo/bar/", b"//../barz/blender.blend");
    }

    #[test]
    fn path_utils_rel_path_no_common_root() {
        rel_case(b"blender.blend", b"/foo/bar/", b"blender.blend");
    }

    #[test]
    fn path_utils_rel_path_buffer_overflow_root() {
        let abs_prefix: &[u8] = b"/";
        let mut abs_path_in = vec![0u8; FILE_MAX];
        let start = strncpy_rlen(&mut abs_path_in, abs_prefix);
        for b in &mut abs_path_in[start..FILE_MAX - 1] {
            *b = b'A';
        }
        abs_path_in[FILE_MAX - 1] = 0;
        let mut abs_path_out = vec![0u8; FILE_MAX];
        let start = strncpy_rlen(&mut abs_path_out, b"//");
        for b in &mut abs_path_out[start..FILE_MAX - 1] {
            *b = b'A';
        }
        abs_path_out[FILE_MAX - (abs_prefix.len() - 1).max(1)] = 0;
        let expect: Vec<u8> = cstr(&abs_path_out).to_vec();
        let input: Vec<u8> = cstr(&abs_path_in).to_vec();
        rel_case(&input, abs_prefix, &expect);
    }

    #[test]
    fn path_utils_rel_path_buffer_overflow_subdir() {
        let ref_path_in: &[u8] = b"/foo/bar/";
        let ref_len = ref_path_in.len();
        let mut abs_path_in = vec![0u8; FILE_MAX];
        let start = strncpy_rlen(&mut abs_path_in, ref_path_in);
        for b in &mut abs_path_in[start..FILE_MAX - 1] {
            *b = b'A';
        }
        abs_path_in[FILE_MAX - 1] = 0;
        let mut abs_path_out = vec![0u8; FILE_MAX];
        let start = strncpy_rlen(&mut abs_path_out, b"//");
        for b in &mut abs_path_out[start..FILE_MAX - (ref_len - 1)] {
            *b = b'A';
        }
        abs_path_out[FILE_MAX - (ref_len - 1).max(1)] = 0;
        let expect: Vec<u8> = cstr(&abs_path_out).to_vec();
        let input: Vec<u8> = cstr(&abs_path_in).to_vec();
        rel_case(&input, ref_path_in, &expect);
    }

    fn abs_case(rel_path: &[u8], base_path: &[u8], expect: &[u8], result_expect: bool) {
        let mut path = buf(rel_path);
        let result = path_abs(&mut path, base_path);
        assert_eq!(cstr(&path), expect);
        assert_eq!(result, result_expect);
    }

    #[test]
    fn path_utils_abs_path_simple() {
        abs_case(b"//a.png", b"/foo/bar/blender.blend", b"/foo/bar/a.png", true);
        abs_case(b"//a/b.png", b"/foo/bar/blender.blend", b"/foo/bar/a/b.png", true);
    }

    #[test]
    fn path_utils_abs_path_base_dir() {
        abs_case(b"//a.png", b"/foo/bar/", b"/foo/bar/a.png", true);
        abs_case(b"//a.png", b"/foo/bar", b"/foo/a.png", true);
        abs_case(b"//a.png", b"/blender.blend", b"/a.png", true);
    }

    #[test]
    fn path_utils_abs_path_prefix_only() {
        abs_case(b"//", b"/foo/bar/blender.blend", b"/foo/bar/", true);
        abs_case(b"///", b"/foo/bar/blender.blend", b"/foo/bar/", true);
        abs_case(b"//", b"", b"", true);
    }

    #[test]
    fn path_utils_abs_path_parent_dir() {
        abs_case(b"//../a.png", b"/foo/bar/blender.blend", b"/foo/a.png", true);
        abs_case(b"//../../../a.png", b"/foo/bar/blender.blend", b"/a.png", true);
    }

    #[test]
    fn path_utils_abs_path_back_slash() {
        abs_case(b"//a\\b.png", b"/foo/bar/blender.blend", b"/foo/bar/a/b.png", true);
    }

    #[test]
    fn path_utils_abs_path_not_relative() {
        abs_case(b"/a/b.png", b"/foo/bar/blender.blend", b"/a/b.png", false);
    }

    #[test]
    fn path_utils_abs_path_win32_drive_on_posix() {
        abs_case(b"C:\\foo.JPG", b"/foo/bar/blender.blend", b"/c/foo.JPG", false);
    }

    #[test]
    fn path_utils_abs_path_extra_slashes() {
        abs_case(b"///a.png", b"/foo/bar/blender.blend", b"/foo/bar/a.png", true);
        abs_case(b"////a.png", b"/foo/bar/blender.blend", b"/foo/bar/a.png", true);
    }

    #[test]
    fn path_utils_abs_path_no_base_dir() {
        abs_case(b"//a.png", b"", b"a.png", true);
        abs_case(b"//a/b.png", b"", b"a/b.png", true);
        abs_case(b"//a.png", b"blender.blend", b"a.png", true);
        abs_case(b"//../a.png", b"", b"../a.png", true);
    }

    #[test]
    fn path_utils_abs_path_no_base_dir_extra_slashes() {
        abs_case(b"///a.png", b"", b"a.png", true);
        abs_case(b"////a.png", b"", b"a.png", true);
        abs_case(b"///a.png", b"blender.blend", b"a.png", true);
        abs_case(b"///", b"", b"", true);
    }

    #[test]
    fn path_utils_abs_path_buffer_overflow() {
        let base_dir: &[u8] = b"/foo/bar/";
        let mut rel_path_in = vec![0u8; FILE_MAX];
        let start = strncpy_rlen(&mut rel_path_in, b"//");
        for b in &mut rel_path_in[start..FILE_MAX - 1] {
            *b = b'A';
        }
        rel_path_in[FILE_MAX - 1] = 0;
        let mut abs_path_out = vec![0u8; FILE_MAX];
        let start = strncpy_rlen(&mut abs_path_out, base_dir);
        for b in &mut abs_path_out[start..FILE_MAX - 1] {
            *b = b'A';
        }
        abs_path_out[FILE_MAX - 1] = 0;
        let expect: Vec<u8> = cstr(&abs_path_out).to_vec();
        let input: Vec<u8> = cstr(&rel_path_in).to_vec();
        abs_case(&input, b"/foo/bar/blender.blend", &expect, true);
    }

    #[test]
    fn path_utils_path_is_rel() {
        assert!(path_is_rel(b"//file.txt"));
        assert!(!path_is_rel(b""));
        assert!(!path_is_rel(b"."));
        assert!(!path_is_rel(b"\\file.txt"));
        assert!(!path_is_rel(b"\\\\file.txt"));
        assert!(!path_is_rel(b".hide/file.txt"));
        assert!(!path_is_rel(b"file.txt"));
        assert!(!path_is_rel(b"C:/file.txt"));
        assert!(!path_is_rel(b"../file.txt"));
        assert!(!path_is_rel(b"\\\\host\\server\\file.txt"));
        assert!(!path_is_rel(b"\\\\?\\C:\\server\\file.txt"));
    }

    #[test]
    fn path_utils_path_is_abs_from_cwd() {
        // POSIX branch of the original.
        assert!(path_is_abs_from_cwd(b"/file.txt"));
        assert!(path_is_abs_from_cwd(b"/"));
        assert!(!path_is_abs_from_cwd(b"C:"));
        assert!(!path_is_abs_from_cwd(b"C:/file.txt"));
        assert!(!path_is_abs_from_cwd(b"C:\\file.txt"));
        assert!(!path_is_abs_from_cwd(b"\\\\host\\server\\file.txt"));
        assert!(!path_is_abs_from_cwd(b"\\\\?\\C:\\server\\file.txt"));
        // Windows branch of the original, against the Windows variant.
        assert!(!path_is_abs_from_cwd_windows(b"/file.txt"));
        assert!(!path_is_abs_from_cwd_windows(b"/"));
        assert!(path_is_abs_from_cwd_windows(b"C:"));
        assert!(path_is_abs_from_cwd_windows(b"C:/file.txt"));
        assert!(path_is_abs_from_cwd_windows(b"C:\\file.txt"));
        assert!(path_is_abs_from_cwd_windows(b"\\\\host\\server\\file.txt"));
        assert!(path_is_abs_from_cwd_windows(b"\\\\?\\C:\\server\\file.txt"));

        assert!(!path_is_abs_from_cwd(b""));
        assert!(!path_is_abs_from_cwd(b"."));
        assert!(!path_is_abs_from_cwd(b"file.txt"));
        assert!(!path_is_abs_from_cwd(b"../file.txt"));
        assert!(!path_is_abs_from_cwd(b"./file.txt"));
    }

    #[test]
    fn path_utils_contains() {
        assert!(path_contains(b"/some/path", b"/some/path"));
        assert!(path_contains(b"/some/path/", b"/some/path"));
        assert!(path_contains(b"/some/path", b"/some/path/"));
        assert!(path_contains(b"/some/path", b"/some/path/inside"));
        assert!(path_contains(b"/some/path", b"/some/path/../path/inside"));
        assert!(path_contains(b"C:\\some\\path", b"C:\\some\\path\\inside"));

        assert!(!path_contains(b"C:\\some\\path", b"C:\\some\\other\\path"));
        assert!(!path_contains(b"/some/path", b"/"));
        assert!(!path_contains(b"/some/path", b"/some/path/../outside"));
        assert!(!path_contains(b"/some/path", b"/some/path_library"));
        assert!(!path_contains(b"/some/path", b"./contents"));
        assert!(!path_contains(b"", b"/some/path"));
    }

    #[test]
    fn path_utils_contains_windows_case_insensitive() {
        // Windows-only in the original; ported against the Windows variant.
        assert!(path_contains_windows(b"C:\\some\\path", b"c:\\SOME\\path\\inside"));
        assert!(path_contains_windows(b"\\\\Server\\Share", b"\\\\server/SHARE\\inside"));
        assert!(path_contains_windows(b"\\\\server\\share", b"\\\\server\\share"));
        assert!(!path_contains_windows(b"\\\\server\\share", b"\\\\server\\other\\inside"));
        assert!(!path_relative_to(b"\\\\server", b"\\\\server\\share\\", true, None, true));
    }

    #[test]
    fn path_utils_relative_to() {
        let mut relative = buf(b"");
        assert!(path_relative_to(b"/some/path", b"/some/path", false, Some(&mut relative), false));
        assert_eq!(cstr(&relative), b"");

        assert!(path_relative_to(b"/some/path", b"/some/path/", false, Some(&mut relative), false));
        assert_eq!(cstr(&relative), b"");

        assert!(path_relative_to(b"/some/path/inside", b"/some/path", false, Some(&mut relative), false));
        assert_eq!(cstr(&relative), b"inside");

        assert!(path_relative_to(b"/some/path/in/side", b"/some/path/", false, Some(&mut relative), false));
        assert_eq!(cstr(&relative), b"in/side");

        assert!(path_relative_to(
            b"/some/path/../path/inside",
            b"/some/path",
            false,
            Some(&mut relative),
            false
        ));
        assert_eq!(cstr(&relative), b"inside");

        let mut relative = buf(b"uninitialized");
        assert!(!path_relative_to(b"/some/path_library", b"/some/path", false, Some(&mut relative), false));
        assert_eq!(cstr(&relative), b"");

        let mut relative = buf(b"uninitialized");
        assert!(!path_relative_to(b"/some/outside", b"/some/path", false, Some(&mut relative), false));
        assert_eq!(cstr(&relative), b"");

        assert!(!path_relative_to(b"//inside", b"/some/path", true, Some(&mut relative), false));

        // Windows-only block of the original, against the Windows variant.
        let mut relative = buf(b"");
        assert!(path_relative_to(
            b"c:\\SOME\\path\\InSide",
            b"C:\\some\\path",
            false,
            Some(&mut relative),
            true
        ));
        assert_eq!(cstr(&relative), b"InSide");
        assert!(!path_relative_to(
            b"D:\\some\\path\\inside",
            b"C:\\some\\path",
            true,
            Some(&mut relative),
            true
        ));
    }

    #[test]
    fn path_utils_relative_to_walk_up() {
        let mut relative = buf(b"");
        assert!(path_relative_to(b"/some/path/inside", b"/some/path", true, Some(&mut relative), false));
        assert_eq!(cstr(&relative), b"inside");

        assert!(path_relative_to(b"/some/path", b"/some/path", true, Some(&mut relative), false));
        assert_eq!(cstr(&relative), b"");

        assert!(path_relative_to(b"/some/outside", b"/some/path", true, Some(&mut relative), false));
        assert_eq!(cstr(&relative), b"../outside");

        assert!(path_relative_to(b"/some/path_library", b"/some/path", true, Some(&mut relative), false));
        assert_eq!(cstr(&relative), b"../path_library");

        assert!(path_relative_to(b"/a/b/c/d", b"/a/x/y", true, Some(&mut relative), false));
        assert_eq!(cstr(&relative), b"../../b/c/d");

        assert!(path_relative_to(b"/some", b"/some/path/inside", true, Some(&mut relative), false));
        assert_eq!(cstr(&relative), b"../../");
    }

    #[test]
    fn path_utils_has_hidden_components() {
        let not_hidden: &[&[u8]] = &[
            b"",
            b" ",
            b"..",
            b"../..",
            b"..\\..",
            b"a/../b",
            b"a\\..\\b",
            b"a",
            b"a~b",
            b"a/b",
            b"a\\b",
            b"a/b/c",
            b"a\\b\\c",
            b"/a/b",
            b"C:/a/b",
            b"C:/\x07\\b",
            b"a.txt",
            b"a/b.txt",
            b"a\\b.txt",
            b"/",
            b"\\",
            b"a.",
            b"a./b.",
            b".",
            b"a/.",
            b"a\\.",
            b"a/./b",
            b"a\\.\\b",
            b"./a",
            b".\\a",
        ];
        for &path in not_hidden {
            assert!(!path_has_hidden_component(path), "{path:?}");
        }
        let hidden: &[&[u8]] = &[
            b".a",
            b".a.b",
            b"a/.b",
            b"a\\.b",
            b".a/b",
            b".a\\b",
            b".a/.b",
            b".a\\.b",
            b"a/.b.c",
            b"a/.b/c.txt",
            b"a\\.b\\c.txt",
            b"~",
            b"a~",
            b"a/~/c",
            b"a/b~/c",
            b"a\\b~\\c",
            b"~/b",
            b"a~/b",
            b"a~\\b",
        ];
        for &path in hidden {
            assert!(path_has_hidden_component(path), "{path:?}");
        }
    }

    #[test]
    fn path_utils_has_hidden_components_performance() {
        // Disabled in the original by a compile-time flag; ported with the
        // same inputs and assertion.
        let test_paths: &[&[u8]] = &[
            b"test.txt",
            b"test/a_fairly_long/path/here/shall_we/ok.txt",
            b"test/a_fairly_long/path/here/.with_a_hidden_component/shall_we/ok.txt",
            b"test/.another_path_with_hidden_component/yes.txt",
            b"test/another/path/with/.hidden_filename",
        ];
        let run_count = 10_000_000usize;
        let mut hidden = 0usize;
        for _ in 0..run_count {
            for &path in test_paths {
                hidden += if path_has_hidden_component(path) { 1 } else { 0 };
            }
        }
        assert_eq!(run_count * 3, hidden);
    }
}
