//! Rust conversion of upstream Blender file
//! `source/blender/blenlib/intern/path_utils.cc`.
//!
//! Upstream commit: 7d892b4e. Original names in doc comments. Paths are
//! `String`/`&str` (Blender paths are UTF-8); fixed `FILE_MAX` buffers
//! become owned strings, with `*_into` buffer forms where upstream
//! truncation is observable. Blender semantics preserved throughout:
//! `//` = blend-file-relative, only `/` separates on Unix (both on
//! Windows), `BLI_path_slash_find`/`_rfind` always accept both slashes.
//!
//! Omissions (why `written-partial`): Windows-only behaviour that needs
//! Win32 APIs (`BLI_windows_get_default_root_dir` fallbacks in
//! `BLI_path_abs`/`BLI_path_rel`, UTF-16 conversion in
//! `BLI_path_normalize_unc`) is implemented in portable string form;
//! `BLI_path_program_extensions_add_win32` uses `PATHEXT` on all platforms.

use std::cmp::Ordering;
use std::path::Path;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/path_utils.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2128;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

#[cfg(windows)]
pub const SEP: u8 = b'\\';
#[cfg(not(windows))]
pub const SEP: u8 = b'/';
#[cfg(windows)]
pub const ALTSEP: u8 = b'/';
#[cfg(not(windows))]
pub const ALTSEP: u8 = b'\\';

/// Upstream `BLI_path_slash_is_native_compat`.
pub fn path_slash_is_native_compat(ch: u8) -> bool {
    ch == SEP || (cfg!(windows) && ch == ALTSEP)
}
fn is_slash(ch: u8) -> bool {
    ch == b'/' || ch == b'\\'
}

/// Upstream `BLI_path_is_rel`: blend-file-relative `//` prefix.
pub fn path_is_rel(path: &str) -> bool {
    path.starts_with("//")
}
/// Upstream `BLI_path_is_unc`.
pub fn path_is_unc(path: &str) -> bool {
    path.starts_with("\\\\")
}
/// Upstream `BLI_path_unc_prefix_len`: 4 for `\\?\`, 2 for `\\`, else 0.
pub fn path_unc_prefix_len(path: &str) -> usize {
    if path_is_unc(path) {
        if path.as_bytes().get(2) == Some(&b'?') && path.as_bytes().get(3) == Some(&b'\\') {
            4
        } else {
            2
        }
    } else {
        0
    }
}
/// Upstream `BLI_path_is_win32_drive` (`C:`).
pub fn path_is_win32_drive(path: &str) -> bool {
    let b = path.as_bytes();
    b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':'
}
/// Upstream `BLI_path_is_win32_drive_only`.
pub fn path_is_win32_drive_only(path: &str) -> bool {
    path.len() == 2 && path_is_win32_drive(path)
}
/// Upstream `BLI_path_is_win32_drive_with_slash`.
pub fn path_is_win32_drive_with_slash(path: &str) -> bool {
    path_is_win32_drive(path) && path.as_bytes().get(2).is_some_and(|&c| is_slash(c))
}
/// Upstream `BLI_path_win32_prefix_len`.
pub fn path_win32_prefix_len(path: &str) -> usize {
    if path_is_win32_drive(path) {
        2
    } else {
        path_unc_prefix_len(path)
    }
}
/// Upstream `BLI_path_is_abs_win32`.
pub fn path_is_abs_win32(path: &str) -> bool {
    path_is_win32_drive(path) || path_is_unc(path)
}

/// Upstream `BLI_path_slash_find`: first `/` or `\` (either, all platforms).
pub fn path_slash_find(path: &str) -> Option<usize> {
    path.bytes().position(is_slash)
}
/// Upstream `BLI_path_slash_rfind`: last `/` or `\`.
pub fn path_slash_rfind(path: &str) -> Option<usize> {
    path.bytes().rposition(is_slash)
}
/// Upstream `BLI_path_slash_skip`: skip leading native separators.
pub fn path_slash_skip(path: &str) -> &str {
    path.trim_start_matches(|c| path_slash_is_native_compat(c as u8))
}
/// Upstream `BLI_path_basename`.
pub fn path_basename(path: &str) -> &str {
    match path_slash_rfind(path) {
        Some(i) => &path[i + 1..],
        None => path,
    }
}
/// Upstream `BLI_path_slash_rstrip`: strip trailing native separators.
pub fn path_slash_rstrip(path: &mut String) {
    while path.as_bytes().last().is_some_and(|&c| path_slash_is_native_compat(c)) {
        path.pop();
    }
}
/// Upstream `BLI_path_slash_ensure_ex`/`BLI_path_slash_ensure`: ensure a
/// trailing native separator; returns the new length. (Buffer form:
/// `path_slash_ensure_into`.)
pub fn path_slash_ensure(path: &mut String) -> usize {
    if path.is_empty() || !path_slash_is_native_compat(*path.as_bytes().last().unwrap()) {
        path.push(SEP as char);
    }
    path.len()
}
pub fn path_slash_ensure_into(path: &mut [u8], path_len: usize) -> usize {
    let mut len = path_len;
    if len == 0 || !path_slash_is_native_compat(path[len - 1]) {
        if len + 1 < path.len() {
            path[len] = SEP;
            len += 1;
            path[len] = 0;
        }
    }
    len
}
/// Upstream `BLI_path_slash_native`: ALTSEP -> SEP (UNC prefix untouched
/// on Unix; first two chars untouched on Windows).
pub fn path_slash_native(path: &mut String) {
    let skip = if cfg!(windows) {
        if path.len() > 2 {
            2
        } else {
            path.len()
        }
    } else {
        path_unc_prefix_len(path)
    };
    let tail: String = path[skip..].replace(ALTSEP as char, &(SEP as char).to_string());
    path.truncate(skip);
    path.push_str(&tail);
}
/// Upstream `BLI_path_slash_forward_from_native`: SEP -> `/` when needed.
pub fn path_slash_forward_from_native(path: &mut String) {
    if SEP != b'/' {
        *path = path.replace(SEP as char, "/");
    }
}

/// Upstream `path_normalize_impl`: collapse `//`, `/./`, `a/../`, leading
/// `./`; keep leading `../` for relative paths, drop it for absolute;
/// empty relative result becomes `.`. Returns the new length.
fn path_normalize_impl(path: &mut String, check_blend_relative_prefix: bool) -> usize {
    let mut prefix = String::new();
    let mut rest = path.clone();
    if check_blend_relative_prefix && path_is_rel(&rest) {
        prefix = "//".to_string();
        rest = rest[2..].trim_start_matches(SEP as char).to_string();
    } else if cfg!(windows) {
        let unc = path_unc_prefix_len(&rest);
        if unc > 0 {
            prefix = rest[..unc - 1].to_string();
            rest = rest[unc - 1..].to_string();
        } else if path_is_win32_drive(&rest) {
            prefix = rest[..2].to_string();
            rest = rest[2..].to_string();
        }
    }
    let is_relative = !rest.is_empty() && rest.as_bytes()[0] != SEP;
    let trailing_slash = rest.len() > 1 && rest.as_bytes().last() == Some(&SEP);
    let absolute = rest.starts_with(SEP as char);
    let mut stack: Vec<&str> = Vec::new();
    for comp in rest.split(SEP as char) {
        match comp {
            "" | "." => {}
            ".." => {
                if stack.last().is_some_and(|&c| c != "..") {
                    stack.pop();
                } else if is_relative {
                    stack.push("..");
                }
                // Absolute: `/../` collapses away.
            }
            _ => stack.push(comp),
        }
    }
    let mut out = prefix;
    if absolute {
        out.push(SEP as char);
    }
    out.push_str(&stack.join(&(SEP as char).to_string()));
    if trailing_slash && !stack.is_empty() && !out.ends_with(SEP as char) {
        out.push(SEP as char);
    }
    if out.is_empty() && is_relative {
        out.push('.');
    }
    if rest == "." {
        out = format!("{}.", if absolute { (SEP as char).to_string() } else { String::new() });
        if check_blend_relative_prefix && path_is_rel(path) {
            out = "//.".to_string();
        }
    }
    *path = out;
    path.len()
}
/// Upstream `BLI_path_normalize` (blend-relative `//` preserved).
pub fn path_normalize(path: &mut String) -> usize {
    path_normalize_impl(path, true)
}
/// Upstream `BLI_path_normalize_native` (no blend-relative handling).
pub fn path_normalize_native(path: &mut String) -> usize {
    path_normalize_impl(path, false)
}
/// Upstream `BLI_path_normalize_dir`: normalize + trailing separator;
/// empty stays empty.
pub fn path_normalize_dir(dir: &mut String) -> usize {
    if dir.is_empty() {
        return 0;
    }
    path_normalize(dir);
    path_slash_ensure(dir)
}
/// Upstream `BLI_path_canonicalize_native`: make absolute from CWD,
/// native slashes, normalize, strip trailing separator (keeping root).
pub fn path_canonicalize_native(path: &mut String) -> usize {
    path_abs_from_cwd(path);
    if path_slash_is_native_compat(ALTSEP) {
        path_slash_native(path);
    }
    let mut len = path_normalize_native(path);
    if len > 1 && path.as_bytes()[len - 1] == SEP && path_win32_prefix_len(path) + 1 < len {
        path.truncate(len - 1);
        len -= 1;
    }
    len
}

/// Upstream `BLI_path_make_safe_filename_ex`: replace control chars and
/// `/\?*:|"` (plus `<>` unless tokens allowed) with `_`; all-dots names
/// get a leading `_`. Returns whether anything changed.
pub fn path_make_safe_filename_ex(filename: &mut String, allow_tokens: bool) -> bool {
    if filename.is_empty() {
        return false;
    }
    let mut changed = false;
    let cleaned: String = filename
        .chars()
        .map(|c| {
            let invalid = (c as u32) < 0x20
                || matches!(c, '/' | '\\' | '?' | '*' | ':' | '|' | '"')
                || (!allow_tokens && matches!(c, '<' | '>'));
            if invalid {
                changed = true;
                '_'
            } else {
                c
            }
        })
        .collect();
    *filename = cleaned;
    if filename.chars().all(|c| c == '.') {
        filename.replace_range(..1, "_");
        changed = true;
    }
    #[cfg(windows)]
    {
        if filename.ends_with('.') {
            filename.replace_range(filename.len() - 1.., "_");
            changed = true;
        }
        let lower = filename.to_ascii_lowercase();
        const INVALID_NAMES: &[&str] = &[
            "con", "prn", "aux", "null", "com1", "com2", "com3", "com4", "com5", "com6", "com7",
            "com8", "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8",
            "lpt9",
        ];
        for name in INVALID_NAMES {
            if lower.starts_with(name)
                && (lower.len() == name.len() || lower.as_bytes()[name.len()] == b'.')
            {
                filename.replace_range(..1, "_");
                changed = true;
                break;
            }
        }
    }
    changed
}
/// Upstream `BLI_path_make_safe_filename`.
pub fn path_make_safe_filename(filename: &mut String) -> bool {
    path_make_safe_filename_ex(filename, false)
}
/// Upstream `BLI_path_make_safe`: make every component safe (drive
/// component skipped on Windows).
pub fn path_make_safe(path: &mut String) -> bool {
    let mut changed = false;
    let mut parts: Vec<String> = Vec::new();
    let mut rest = path.as_str();
    let mut skip_first = cfg!(windows) && path_is_abs_win32(path);
    loop {
        match path_slash_find(rest) {
            Some(i) => {
                let mut comp = rest[..i].to_string();
                if !skip_first && !comp.is_empty() && path_make_safe_filename(&mut comp) {
                    changed = true;
                }
                skip_first = false;
                parts.push(comp);
                parts.push(rest[i..i + 1].to_string());
                rest = &rest[i + 1..];
            }
            None => {
                let mut comp = rest.to_string();
                if path_make_safe_filename(&mut comp) {
                    changed = true;
                }
                parts.push(comp);
                break;
            }
        }
    }
    *path = parts.concat();
    changed
}

/// Upstream `BLI_path_unc_to_short` + `BLI_path_add_slash_to_share`
/// (string form of `BLI_path_normalize_unc`): `\\?\UNC\s\share` ->
/// `\\s\share\`, `\\?\C:\x` -> `C:\x`.
pub fn path_normalize_unc(path: &mut String) {
    if path.len() > 3 && path.starts_with("\\\\?") && is_slash(path.as_bytes()[3]) {
        if path.len() > 5 && path.as_bytes()[5] == b':' {
            *path = path[4..].to_string();
        } else if path.len() > 7 && &path[4..7] == "UNC" && is_slash(path.as_bytes()[7]) {
            *path = format!("\\\\{}", &path[8..]);
        }
    }
    // Add slash after share: \\server\share -> \\server\share\
    if path_is_unc(path) {
        let after_server = &path[2..];
        if let Some(i) = after_server.find('\\') {
            let after_share = &after_server[i + 1..];
            if !after_share.is_empty() && !after_share.contains('\\') {
                path.push('\\');
            }
        }
    }
}
/// Upstream `BLI_path_normalize_unc_16` on UTF-16 units.
pub fn path_normalize_unc_16(path_16: &mut Vec<u16>) {
    let mut s = String::from_utf16_lossy(path_16);
    path_normalize_unc(&mut s);
    *path_16 = s.encode_utf16().collect();
}

/// Upstream `path_relative_to_impl`: make `path` relative to the directory
/// part of `basepath`. Both must be absolute. See `path_rel` /
/// `path_relative_to`.
fn path_relative_to_impl(
    path: &mut String,
    basepath: &str,
    walk_up: bool,
    blend_relative: bool,
) -> bool {
    if path_is_rel(path) || basepath.is_empty() {
        return false;
    }
    #[cfg(windows)]
    {
        if path.len() > 2 {
            if path_is_unc(basepath) != path_is_unc(path) {
                return false;
            }
            if !path_is_unc(path)
                && basepath.as_bytes().get(1) == Some(&b':')
                && path.as_bytes().get(1) == Some(&b':')
                && !basepath[..1].eq_ignore_ascii_case(&path[..1])
            {
                return false;
            }
        }
    }
    let mut base = basepath.to_string();
    // Native slashes for normalize (UNC prefix untouched), then forward.
    for s in [&mut base, path] {
        let skip = path_unc_prefix_len(s);
        let tail = s[skip..].replace(ALTSEP as char, &(SEP as char).to_string());
        s.truncate(skip);
        s.push_str(&tail);
        path_normalize(s);
        path_slash_forward_from_native(s);
    }
    let Some(base_dir_end) = base.rfind('/') else {
        return false;
    };
    base.truncate(base_dir_end + 1);
    // Longest common prefix ending at a slash.
    let mut common = 0;
    let (bb, pb) = (base.as_bytes(), path.as_bytes());
    let mut i = 0;
    while i < bb.len() && i < pb.len() && bytes_eq_path(bb[i], pb[i]) {
        i += 1;
        if bb[i - 1] == b'/' {
            common = i;
        }
    }
    let (mut base_offset, mut path_offset) = (common, common);
    if i >= pb.len() && bb.get(i) == Some(&b'/') {
        // Path is the base directory itself or a parent.
        base_offset = i + 1;
        path_offset = i;
    }
    if base_offset == 0 {
        return false;
    }
    let mut result = if blend_relative { "//".to_string() } else { String::new() };
    for c in base[base_offset..].chars() {
        if c == '/' {
            if !walk_up {
                return false;
            }
            result.push_str("../");
        }
    }
    result.push_str(&path[path_offset..]);
    #[cfg(windows)]
    {
        let skip = if blend_relative { 2 } else { 0 };
        let tail = result[skip..].replace('/', "\\");
        result.truncate(skip);
        result.push_str(&tail);
    }
    *path = result;
    true
}
fn bytes_eq_path(a: u8, b: u8) -> bool {
    if cfg!(windows) {
        a.eq_ignore_ascii_case(&b)
    } else {
        a == b
    }
}
/// Upstream `BLI_path_rel(path, basepath)`: blend-relative (`//`) form,
/// walking up with `../` as needed. No-op when it cannot be made relative.
pub fn path_rel(path: &mut String, basepath: &str) {
    path_relative_to_impl(path, basepath, true, true);
}
/// Upstream `BLI_path_relative_to(path, base_dir, walk_up, r_path_relative)`.
pub fn path_relative_to(path: &str, base_dir: &str, walk_up: bool) -> Option<String> {
    if base_dir.is_empty() {
        return None;
    }
    let mut base = base_dir.to_string();
    path_slash_ensure(&mut base);
    let mut rel = path.to_string();
    if path_relative_to_impl(&mut rel, &base, walk_up, false) {
        Some(rel)
    } else {
        None
    }
}
/// Upstream `BLI_path_contains(container, containee)`.
pub fn path_contains(container_path: &str, containee_path: &str) -> bool {
    if container_path.is_empty() {
        return false;
    }
    path_relative_to(containee_path, container_path, false).is_some()
}

/// Upstream `BLI_path_suffix(path, suffix, sep)`: insert `sep+suffix`
/// before the extension. (Buffer-size failure upstream cannot occur with
/// owned strings; kept returning bool for parity.)
pub fn path_suffix(path: &mut String, suffix: &str, sep: &str) -> bool {
    let ext_start = path_extension_or_end(path);
    path.insert_str(ext_start, &format!("{sep}{suffix}"));
    true
}
/// Upstream `BLI_path_parent_dir_end(path, path_len)`: index where the
/// parent directory ends, or `None`.
pub fn path_parent_dir_end(path: &str) -> Option<usize> {
    let bytes = path.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let path_end = bytes.len() - 1;
    let mut p = path_end as i64;
    while p >= 0 && !path_slash_is_native_compat(bytes[p as usize]) {
        p -= 1;
    }
    while p > 0 {
        if path_slash_is_native_compat(bytes[(p - 1) as usize]) {
            p -= 1;
        } else if p - 1 > 0
            && bytes[(p - 1) as usize] == b'.'
            && path_slash_is_native_compat(bytes[(p - 2) as usize])
        {
            p -= 2;
        } else {
            break;
        }
    }
    if p > 0 && p as usize != path_end {
        Some(p as usize)
    } else {
        None
    }
}
/// Upstream `BLI_path_name_at_index(path, index)`: `(offset, len)` of the
/// path component at `index` (negative counts from the end). Multiple
/// slashes and inner `.` components are ignored.
pub fn path_name_at_index(path: &str, index: i32) -> Option<(usize, usize)> {
    let mut components: Vec<(usize, usize)> = Vec::new();
    let bytes = path.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if path_slash_is_native_compat(bytes[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len() && !path_slash_is_native_compat(bytes[i]) {
            i += 1;
        }
        // Skip `/./` except a leading `./`.
        if !(i - start == 1 && start != 0 && bytes[start] == b'.') {
            components.push((start, i - start));
        }
    }
    let idx = if index >= 0 {
        index as usize
    } else {
        components.len().checked_sub((-index) as usize)?
    };
    components.get(idx).copied()
}
/// Upstream `BLI_path_parent_dir`: truncate to the parent directory
/// (keeping its trailing separator); false when there is none.
pub fn path_parent_dir(path: &mut String) -> bool {
    let Some((tail_ofs, tail_len)) = path_name_at_index(path, -1) else {
        return false;
    };
    if tail_len == 1 && path.as_bytes()[tail_ofs] == b'.' {
        return false;
    }
    path.truncate(tail_ofs);
    true
}
/// Upstream `BLI_path_parent_dir_until_exists`: walk up until the path
/// exists (readable check upstream via `BLI_access(R_OK)`).
pub fn path_parent_dir_until_exists(path: &mut String) -> bool {
    let mut valid = true;
    while !Path::new(path.as_str()).exists() {
        valid = path_parent_dir(path);
        if !valid {
            break;
        }
    }
    valid && !path.is_empty()
}

/// Upstream `path_frame_chars_find_range`: last `#` run in the final
/// component.
fn path_frame_chars_find_range(path: &str) -> Option<(usize, usize)> {
    let bytes = path.as_bytes();
    let mut found: Option<(usize, usize)> = None;
    let mut i = 0;
    while i < bytes.len() {
        if is_slash(bytes[i]) {
            found = None;
        } else if bytes[i] == b'#' {
            let start = i;
            while i < bytes.len() && bytes[i] == b'#' {
                i += 1;
            }
            found = Some((start, i));
            continue;
        }
        i += 1;
    }
    found
}
fn ensure_digits(path: &mut String, digits: i32) -> bool {
    if !path_basename(path).contains('#') {
        for _ in 0..digits {
            path.push('#');
        }
    }
    true
}
fn format_frame(frame: i32, span: usize) -> String {
    // C `%.*d`: zero-pad to span (sign first for negatives).
    if frame < 0 {
        format!("-{:0width$}", frame.unsigned_abs(), width = span)
    } else {
        format!("{frame:0span$}")
    }
}
/// Upstream `BLI_path_frame(path, frame, digits)`: replace the `#` run
/// with the zero-padded frame (appending `#`s first when `digits > 0`).
pub fn path_frame(path: &mut String, frame: i32, digits: i32) -> bool {
    if digits != 0 && !ensure_digits(path, digits) {
        return false;
    }
    match path_frame_chars_find_range(path) {
        Some((start, end)) => {
            let text = format_frame(frame, end - start);
            path.replace_range(start..end, &text);
            true
        }
        None => false,
    }
}
/// Upstream `BLI_path_frame_range(path, sta, end, digits)`: `sta-end`.
pub fn path_frame_range(path: &mut String, sta: i32, end: i32, digits: i32) -> bool {
    if digits != 0 && !ensure_digits(path, digits) {
        return false;
    }
    match path_frame_chars_find_range(path) {
        Some((start, stop)) => {
            let span = stop - start;
            let text = format!("{}-{}", format_frame(sta, span), format_frame(end, span));
            path.replace_range(start..stop, &text);
            true
        }
        None => false,
    }
}
fn frame_digits_range(path: &str) -> Option<(usize, usize)> {
    // (digits_start, ext_start) within the basename.
    let base_start = path.len() - path_basename(path).len();
    let ext_start = base_start + path_extension_or_end(path_basename(path));
    let mut start = ext_start;
    while start > base_start && path.as_bytes()[start - 1].is_ascii_digit() {
        start -= 1;
    }
    if start == ext_start {
        None
    } else {
        Some((start, ext_start))
    }
}
/// Upstream `BLI_path_frame_get`: `(frame, digits_len)` from trailing
/// digits before the extension; numbers above `i32::MAX` are rejected.
pub fn path_frame_get(path: &str) -> Option<(i32, usize)> {
    if path.is_empty() {
        return None;
    }
    let (start, ext_start) = frame_digits_range(path)?;
    let num: i64 = path[start..ext_start].parse().ok()?;
    if num > i32::MAX as i64 {
        return None;
    }
    Some((num as i32, ext_start - start))
}
/// Upstream `BLI_path_frame_strip`: replace frame digits with `#`s and
/// drop the extension, returning the extension. Oversized numbers are
/// kept (extension still dropped).
pub fn path_frame_strip(path: &mut String) -> String {
    if path.is_empty() {
        return String::new();
    }
    let base_start = path.len() - path_basename(path).len();
    let ext_start = base_start + path_extension_or_end(path_basename(path));
    let ext = path[ext_start..].to_string();
    match frame_digits_range(path) {
        Some((start, _)) => {
            let num: i64 = path[start..ext_start].parse().unwrap_or(i64::MAX);
            if num <= i32::MAX as i64 {
                let hashes = "#".repeat(ext_start - start);
                path.replace_range(start..ext_start, &hashes);
                path.truncate(ext_start);
            } else {
                path.truncate(ext_start);
            }
        }
        None => path.truncate(ext_start),
    }
    ext
}
/// Upstream `BLI_path_frame_check_chars`: has a `#` run in the basename.
pub fn path_frame_check_chars(path: &str) -> bool {
    path_frame_chars_find_range(path).is_some()
}
/// Upstream `BLI_path_sequence_decode`: split trailing number before the
/// extension. Returns `(value, head, tail, digits_len)`; no number (or
/// out of `i32` range) gives value 0, head up to the extension.
pub fn path_sequence_decode(path: &str) -> (i32, String, String, usize) {
    let lslash = path_slash_rfind(path);
    let name_start = lslash.map_or(0, |i| i + 1);
    let ext_start = name_start + path_extension_or_end(&path[name_start..]);
    let mut end = ext_start;
    while end > name_start && !path.as_bytes()[end - 1].is_ascii_digit() {
        end -= 1;
    }
    let mut start = end;
    while start > name_start && path.as_bytes()[start - 1].is_ascii_digit() {
        start -= 1;
    }
    // Upstream scans the whole name for the last digit run, even when
    // non-digits follow it before the extension.
    if start < end {
        if let Ok(value) = path[start..end].parse::<i64>() {
            if (i32::MIN as i64..=i32::MAX as i64).contains(&value) {
                return (
                    value as i32,
                    path[..start].to_string(),
                    path[end..].to_string(),
                    end - start,
                );
            }
        }
    }
    (0, path[..ext_start].to_string(), path[ext_start..].to_string(), 0)
}
/// Upstream `BLI_path_sequence_encode(path, head, tail, numlen, pic)`.
pub fn path_sequence_encode(head: &str, tail: &str, numlen: u16, pic: i32) -> String {
    format!("{head}{:0width$}{tail}", pic.max(0), width = numlen as usize)
}

/// Upstream `BLI_path_to_display_name`: strip leading `_`/space, `_` ->
/// space, invalid UTF-8 bytes -> `_`, strip extension, title-case when
/// all-lowercase.
pub fn path_to_display_name(name: &str) -> String {
    let stripped = name.trim_start_matches(['_', ' ']);
    let mut display = stripped.replace('_', " ");
    // Invalid UTF-8 cannot occur in &str; upstream substitution is a no-op.
    if let Some(ext) = path_extension(&display) {
        display.truncate(ext);
    }
    if !display.chars().any(|c| c.is_ascii_uppercase()) {
        let mut prev_space = true;
        display = display
            .chars()
            .map(|c| {
                let out = if prev_space { c.to_ascii_uppercase() } else { c };
                prev_space = c.is_ascii_whitespace();
                out
            })
            .collect();
    }
    display
}

/// Upstream `BLI_path_abs(path, basepath)`: resolve blend-relative `//`
/// against the base file's directory; returns whether it was relative.
/// On Unix a Windows drive path becomes `/c/...`.
pub fn path_abs(path: &mut String, basepath: &str) -> bool {
    let was_relative = path_is_rel(path);
    let mut tmp = path.clone();
    #[cfg(not(windows))]
    if path_is_win32_drive_with_slash(&tmp) {
        let drive = tmp.as_bytes()[0].to_ascii_lowercase() as char;
        tmp.replace_range(..2, &format!("/{drive}"));
    }
    let skip = path_unc_prefix_len(&tmp);
    let tail = tmp[skip..].replace('\\', "/");
    tmp.truncate(skip);
    tmp.push_str(&tail);
    if was_relative {
        let mut base = basepath.to_string();
        path_normalize(&mut base);
        let skip = path_unc_prefix_len(&base);
        let tail = base[skip..].replace('\\', "/");
        base.truncate(skip);
        base.push_str(&tail);
        match path_slash_rfind(&base) {
            Some(lslash) => {
                *path = format!("{}{}", &base[..lslash + 1], &tmp[2..]);
            }
            None => {
                *path = path_slash_skip(&tmp[2..]).to_string();
            }
        }
    } else {
        *path = tmp;
    }
    #[cfg(windows)]
    if path.len() > 2 {
        let tail = path[2..].replace('/', "\\");
        path.truncate(2);
        path.push_str(&tail);
    }
    path_normalize(path);
    was_relative
}
/// Upstream `BLI_path_is_abs_from_cwd`.
pub fn path_is_abs_from_cwd(path: &str) -> bool {
    if cfg!(windows) {
        path_is_abs_win32(path)
    } else {
        path.starts_with('/')
    }
}
/// Upstream `BLI_path_abs_from_cwd`: prepend CWD to relative paths;
/// returns whether expansion was performed.
pub fn path_abs_from_cwd(path: &mut String) -> bool {
    if !path_is_abs_from_cwd(path) {
        if let Ok(cwd) = std::env::current_dir() {
            let joined = path_join(&[&cwd.to_string_lossy(), path]);
            *path = joined;
        }
        return true;
    }
    false
}

/// Upstream `BLI_path_program_extensions_add_win32`: try `PATHEXT`
/// extensions until an existing non-directory file is found.
pub fn path_program_extensions_add_win32(program_name: &mut String) -> bool {
    let is_file = |p: &str| Path::new(p).is_file();
    if is_file(program_name) {
        return true;
    }
    if let Ok(exts) = std::env::var("PATHEXT") {
        for ext in exts.split(';') {
            if ext.len() < 12 {
                let candidate = format!("{program_name}{ext}");
                if is_file(&candidate) {
                    *program_name = candidate;
                    return true;
                }
            }
        }
    }
    false
}
/// Upstream `BLI_path_program_search`: search `PATH` for `program_name`;
/// returns the found path (existence check upstream, PATHEXT on Windows).
pub fn path_program_search(program_name: &str) -> Option<String> {
    let separator = if cfg!(windows) { ';' } else { ':' };
    let path_var = std::env::var("PATH").ok()?;
    for dir in path_var.split(separator) {
        let mut candidate = dir.to_string();
        path_append(&mut candidate, program_name);
        #[cfg(windows)]
        if path_program_extensions_add_win32(&mut candidate) {
            return Some(candidate);
        }
        #[cfg(not(windows))]
        if Path::new(&candidate).exists() {
            return Some(candidate);
        }
    }
    None
}

/// Upstream `BLI_setenv(env, val)`: `None` clears the variable.
pub fn setenv(env: &str, val: Option<&str>) {
    match val {
        Some(v) => std::env::set_var(env, v),
        None => std::env::remove_var(env),
    }
}
/// Upstream `BLI_setenv_if_new`.
pub fn setenv_if_new(env: &str, val: &str) {
    if std::env::var_os(env).is_none() {
        std::env::set_var(env, val);
    }
}
/// Upstream `BLI_getenv`.
pub fn getenv(env: &str) -> Option<String> {
    std::env::var(env).ok()
}

/// Upstream `BLI_path_extension_or_end`: index of the last extension dot
/// (after a non-dot basename char), or the string end.
pub fn path_extension_or_end(filepath: &str) -> usize {
    let mut ext: Option<usize> = None;
    let mut has_non_ext = false;
    for (i, c) in filepath.bytes().enumerate() {
        match c {
            b'.' => {
                if has_non_ext {
                    ext = Some(i);
                }
            }
            _ if c == SEP || c == ALTSEP => {
                ext = None;
                has_non_ext = false;
            }
            _ => has_non_ext = true,
        }
    }
    ext.unwrap_or(filepath.len())
}
/// Upstream `BLI_path_extension`: extension index or `None`.
pub fn path_extension(filepath: &str) -> Option<usize> {
    let ext = path_extension_or_end(filepath);
    if ext < filepath.len() {
        Some(ext)
    } else {
        None
    }
}
fn extension_check_ex(path: &str, ext: &str) -> bool {
    !path.is_empty()
        && !ext.is_empty()
        && ext.len() < path.len()
        && path[path.len() - ext.len()..].eq_ignore_ascii_case(ext)
}
/// Upstream `BLI_path_extension_check` (case-insensitive suffix; the
/// extension must be shorter than the whole path).
pub fn path_extension_check(path: &str, ext: &str) -> bool {
    extension_check_ex(path, ext)
}
/// Upstream `BLI_path_extension_check_n` / `BLI_path_extension_check_array`.
pub fn path_extension_check_array(path: &str, ext_array: &[&str]) -> bool {
    ext_array.iter().any(|ext| extension_check_ex(path, ext))
}
/// Case-insensitive fnmatch with `*`, `?` and `[...]` (upstream
/// `fnmatch(pattern, path, FNM_CASEFOLD)` from `BLI_fnmatch.hh`).
fn fnmatch_casefold(pattern: &[u8], text: &[u8]) -> bool {
    if pattern.is_empty() {
        return text.is_empty();
    }
    match pattern[0] {
        b'*' => {
            let rest = &pattern[1..];
            (0..=text.len()).any(|i| fnmatch_casefold(rest, &text[i..]))
        }
        b'?' => !text.is_empty() && fnmatch_casefold(&pattern[1..], &text[1..]),
        b'[' => {
            if text.is_empty() {
                return false;
            }
            let mut i = 1;
            let negate = i < pattern.len() && matches!(pattern[i], b'!' | b'^');
            if negate {
                i += 1;
            }
            let mut matched = false;
            let c = text[0].to_ascii_lowercase();
            while i < pattern.len() && pattern[i] != b']' {
                if i + 2 < pattern.len() && pattern[i + 1] == b'-' && pattern[i + 2] != b']' {
                    if (pattern[i].to_ascii_lowercase()..=pattern[i + 2].to_ascii_lowercase())
                        .contains(&c)
                    {
                        matched = true;
                    }
                    i += 3;
                } else {
                    if pattern[i].to_ascii_lowercase() == c {
                        matched = true;
                    }
                    i += 1;
                }
            }
            if i >= pattern.len() {
                // No closing bracket: literal '['.
                return text[0] == b'[' && fnmatch_casefold(&pattern[1..], &text[1..]);
            }
            (matched != negate) && fnmatch_casefold(&pattern[i + 1..], &text[1..])
        }
        c => {
            !text.is_empty()
                && c.eq_ignore_ascii_case(&text[0])
                && fnmatch_casefold(&pattern[1..], &text[1..])
        }
    }
}
/// Upstream `BLI_path_extension_check_glob`: semicolon-separated glob
/// patterns (each truncated to 15 chars upstream); true on any match.
pub fn path_extension_check_glob(path: &str, ext_fnmatch: &str) -> bool {
    ext_fnmatch.split(';').any(|pattern| {
        let pattern = &pattern[..pattern.len().min(15)];
        !pattern.is_empty() && fnmatch_casefold(pattern.as_bytes(), path.as_bytes())
    })
}
/// Upstream `BLI_path_extension_glob_validate`: truncate a trailing
/// wildcard-only group when there are multiple groups; true if modified.
pub fn path_extension_glob_validate(ext_fnmatch: &mut String) -> bool {
    let mut only_wildcards = false;
    for i in (0..ext_fnmatch.len()).rev() {
        let c = ext_fnmatch.as_bytes()[i];
        if c == b';' {
            if only_wildcards {
                ext_fnmatch.truncate(i);
                return true;
            }
            return false;
        }
        if c != b'?' && c != b'*' {
            return false;
        }
        only_wildcards = true;
    }
    false
}
/// Upstream `BLI_path_extension_replace`: swap the extension for `ext`.
pub fn path_extension_replace(path: &mut String, ext: &str) -> bool {
    let start = path_extension_or_end(path);
    path.truncate(start);
    path.push_str(ext);
    true
}
/// Upstream `BLI_path_extension_strip`: true when an extension was removed.
pub fn path_extension_strip(path: &mut String) -> bool {
    match path_extension(path) {
        Some(ext) => {
            path.truncate(ext);
            true
        }
        None => false,
    }
}
/// Upstream `BLI_path_extension_ensure`: strip trailing dots, then append
/// `ext` unless already exactly present.
pub fn path_extension_ensure(path: &mut String, ext: &str) -> bool {
    let start = path_extension_or_end(path);
    if &path[start..] == ext {
        return true;
    }
    while path.ends_with('.') {
        path.pop();
    }
    path.push_str(ext);
    true
}
/// Upstream `BLI_path_filename_ensure`: replace the basename with
/// `filename` (keeping the directory part).
pub fn path_filename_ensure(filepath: &mut String, filename: &str) -> bool {
    let base_start = filepath.len() - path_basename(filepath).len();
    filepath.truncate(base_start);
    filepath.push_str(filename);
    true
}
/// Upstream `BLI_path_split_dir_file`: `(dir_with_trailing_slash, file)`.
pub fn path_split_dir_file(filepath: &str) -> (String, String) {
    let base = path_basename(filepath);
    if base.len() == filepath.len() {
        (String::new(), base.to_string())
    } else {
        (
            filepath[..filepath.len() - base.len()].to_string(),
            base.to_string(),
        )
    }
}
/// Upstream `BLI_path_split_dir_part` / `BLI_path_split_file_part`.
pub fn path_split_dir_part(filepath: &str) -> String {
    path_split_dir_file(filepath).0
}
pub fn path_split_file_part(filepath: &str) -> String {
    path_basename(filepath).to_string()
}
/// Upstream `BLI_path_append(dst, file)`: slash-ensure then append;
/// returns the new length.
pub fn path_append(dst: &mut String, file: &str) -> usize {
    path_slash_ensure(dst);
    dst.push_str(file);
    dst.len()
}
/// Upstream `BLI_path_append_dir`.
pub fn path_append_dir(dst: &mut String, dir: &str) -> usize {
    path_append(dst, dir);
    path_slash_ensure(dst)
}
/// Upstream `BLI_path_join_array` (owned form; see header conversion for
/// the same semantics) and variadic `BLI_path_join`.
pub fn path_join_array(parts: &[&str]) -> String {
    assert!(!parts.is_empty());
    let first = parts[0];
    if !first.is_empty() && first.bytes().all(|c| c == b'/') {
        if parts.len() == 1 {
            return first.to_string();
        }
        return format!("{first}{}", path_join_array(&parts[1..]));
    }
    let mut out = String::new();
    let mut has_trailing_slash = false;
    let first_trimmed = first.trim_end_matches(|c| path_slash_is_native_compat(c as u8));
    if first_trimmed.is_empty() {
        out.push_str(first);
        has_trailing_slash = !first.is_empty();
    } else {
        out.push_str(first_trimmed);
        has_trailing_slash = first_trimmed.len() != first.len();
    }
    for part in &parts[1..] {
        has_trailing_slash = false;
        let stripped = part.trim_start_matches(|c| path_slash_is_native_compat(c as u8));
        if stripped.is_empty() {
            has_trailing_slash = stripped.len() != part.len();
            continue;
        }
        let trimmed = stripped.trim_end_matches(|c| path_slash_is_native_compat(c as u8));
        if trimmed.is_empty() {
            has_trailing_slash = true;
            continue;
        }
        if !out.is_empty() && !path_slash_is_native_compat(*out.as_bytes().last().unwrap()) {
            out.push(SEP as char);
        }
        has_trailing_slash = trimmed.len() != stripped.len();
        out.push_str(trimmed);
    }
    if has_trailing_slash
        && !out.is_empty()
        && !path_slash_is_native_compat(*out.as_bytes().last().unwrap())
    {
        out.push(SEP as char);
    }
    out
}
pub fn path_join(parts: &[&str]) -> String {
    path_join_array(parts)
}
/// Buffer form of upstream `BLI_path_join_array(dst, ...)`: truncated,
/// NUL-terminated; returns bytes written.
pub fn path_join_array_into(dst: &mut [u8], parts: &[&str]) -> usize {
    if dst.is_empty() {
        return 0;
    }
    let joined = path_join_array(parts);
    let n = joined.len().min(dst.len() - 1);
    dst[..n].copy_from_slice(&joined.as_bytes()[..n]);
    dst[n] = 0;
    n
}
/// Upstream `BLI_path_cmp` + `BLI_path_cmp_normalized`: compare after
/// native slashes, trailing-slash strip and normalization.
pub fn path_cmp_normalized(p1: &str, p2: &str) -> Ordering {
    let norm = |p: &str| {
        let mut s = p.to_string();
        path_slash_native(&mut s);
        path_slash_rstrip(&mut s);
        path_normalize(&mut s);
        s
    };
    let (a, b) = (norm(p1), norm(p2));
    if cfg!(windows) {
        a.to_ascii_lowercase().cmp(&b.to_ascii_lowercase())
    } else {
        a.cmp(&b)
    }
}
/// Upstream `BLI_path_has_hidden_component`: a `.name` component, or a
/// component ending in `~`, makes the path hidden.
pub fn path_has_hidden_component(path: &str) -> bool {
    let bytes = path.as_bytes();
    let mut component_start = true;
    for i in 0..bytes.len() {
        let cur = bytes[i];
        if component_start && cur == b'.' {
            let next = bytes.get(i + 1).copied();
            if !matches!(next, Some(b'.') | None | Some(b'/') | Some(b'\\')) {
                return true;
            }
        }
        component_start = is_slash(cur);
        if component_start && i > 0 && bytes[i - 1] == b'~' {
            return true;
        }
    }
    bytes.last() == Some(&b'~')
}

#[cfg(test)]
mod tests {
    use super::*;
    fn norm(p: &str) -> String {
        let mut s = p.to_string();
        path_normalize(&mut s);
        s
    }
    #[test]
    fn normalize_cases() {
        #[cfg(not(windows))]
        {
            assert_eq!(norm("/a/b/../c"), "/a/c");
            assert_eq!(norm("/a/../../b"), "/b");
            assert_eq!(norm("../a"), "../a");
            assert_eq!(norm("a/./b"), "a/b");
            assert_eq!(norm("//a//b"), "//a/b");
            assert_eq!(norm("./a"), "a");
            assert_eq!(norm("a/.."), ".");
            assert_eq!(norm("/a/.."), "/");
            assert_eq!(norm("a/b/"), "a/b/");
            assert_eq!(norm(""), "");
            assert_eq!(norm("//../a"), "//../a");
        }
    }
    #[test]
    fn rel_abs() {
        #[cfg(not(windows))]
        {
            let mut p = "/home/user/file.blend".to_string();
            path_rel(&mut p, "/home/user/project/scene.blend");
            assert_eq!(p, "//../file.blend");
            let mut p = "//textures/a.png".to_string();
            assert!(path_abs(&mut p, "/home/user/scene.blend"));
            assert_eq!(p, "/home/user/textures/a.png");
            assert_eq!(
                path_relative_to("/a/b/c.txt", "/a/b", false).unwrap(),
                "c.txt"
            );
            assert!(path_relative_to("/a/x.txt", "/a/b", false).is_none());
            assert!(path_contains("/a/b", "/a/b/c.txt"));
            assert!(!path_contains("/a/b", "/a/x.txt"));
        }
    }
    #[test]
    fn extension_and_frame() {
        assert_eq!(path_extension_or_end("file.blend"), 4);
        assert_eq!(path_extension_or_end(".blend"), 6);
        assert_eq!(path_extension_or_end("dir.x/file"), 10);
        assert!(path_extension_check("file.BLEND", ".blend"));
        assert!(!path_extension_check(".blend", ".blend"));
        assert!(path_extension_check_glob("a.zip", "*.zip;*.py"));
        let mut glob = "*.txt;*".to_string();
        assert!(path_extension_glob_validate(&mut glob));
        assert_eq!(glob, "*.txt");
        let mut p = "render_####.png".to_string();
        assert!(path_frame(&mut p, 42, 0));
        assert_eq!(p, "render_0042.png");
        assert_eq!(path_frame_get("render_0042.png"), Some((42, 4)));
        let mut p = "render_0042.png".to_string();
        assert_eq!(path_frame_strip(&mut p), ".png");
        assert_eq!(p, "render_####");
        assert_eq!(
            path_sequence_decode("img0012.exr"),
            (12, "img".to_string(), ".exr".to_string(), 4)
        );
        assert_eq!(path_sequence_encode("img", ".exr", 4, 12), "img0012.exr");
    }
    #[test]
    fn components_and_misc() {
        assert_eq!(path_name_at_index("/some/path/file.txt", 0), Some((1, 4)));
        assert_eq!(path_name_at_index("/some/path/file.txt", -1), Some((11, 8)));
        let mut p = "/a/b/c".to_string();
        assert!(path_parent_dir(&mut p));
        assert_eq!(p, "/a/b/");
        assert_eq!(path_split_dir_file("/a/b.txt"), ("/a/".into(), "b.txt".into()));
        assert_eq!(path_to_display_name("_my_file.blend"), "My File");
        assert!(path_has_hidden_component("/a/.hidden/file"));
        assert!(path_has_hidden_component("/a/file~"));
        assert!(!path_has_hidden_component("/a/./file"));
        let mut name = "a/b:c*.png".to_string();
        assert!(path_make_safe(&mut name));
        assert_eq!(name, "a/b_c_.png");
        let mut p = "file.txt".to_string();
        assert!(path_suffix(&mut p, "001", "_"));
        assert_eq!(p, "file_001.txt");
        assert_eq!(path_cmp_normalized("/a/b/", "/a/./b"), Ordering::Equal);
        #[cfg(not(windows))]
        assert_eq!(path_join(&["//", "tex", "a.png"]), "//tex/a.png");
    }
}
