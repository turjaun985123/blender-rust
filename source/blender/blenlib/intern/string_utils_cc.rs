//! Rust conversion of upstream Blender file
//! `source/blender/blenlib/intern/string_utils.cc`.
//!
//! Upstream commit: 7d892b4e. Original names in doc comments. Owned
//! `String`/`&str` replace `char*`/`MutableCStr` where the upstream function
//! allocated; fixed-buffer forms keep `&mut [u8]` with NUL termination and
//! truncation, matching upstream. `BLI_uniquename`'s `ListBase`+offset
//! becomes a slice of existing names plus the index being renamed.

use std::ops::Range;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/string_utils.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 663;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Upstream `BLI_STR_UTF8_FIGURE_SPACE` (U+2007), from
/// `BLI_string_utf8_symbols.hh`.
pub const FIGURE_SPACE: &str = "\u{2007}";

fn cstr_len(buf: &[u8]) -> usize {
    buf.iter().position(|&c| c == 0).unwrap_or(buf.len())
}
fn write_cstr(dst: &mut [u8], src: &[u8]) -> usize {
    if dst.is_empty() {
        return 0;
    }
    let n = src.len().min(dst.len() - 1);
    dst[..n].copy_from_slice(&src[..n]);
    dst[n] = 0;
    n
}

/// Upstream `BLI_string_replaceN`: new string with every (non-overlapping)
/// occurrence of `substr_old` replaced. `substr_old` must be non-empty.
pub fn string_replace_n(s: &str, substr_old: &str, substr_new: &str) -> String {
    assert!(!substr_old.is_empty());
    s.replace(substr_old, substr_new)
}

/// Upstream `BLI_string_replace(std::string&, needle, other)`: in-place,
/// resuming the search after each inserted replacement.
pub fn string_replace(haystack: &mut String, needle: &str, other: &str) {
    if needle.is_empty() {
        return;
    }
    let mut i = 0;
    while let Some(rel) = haystack[i..].find(needle) {
        let index = i + rel;
        haystack.replace_range(index..index + needle.len(), other);
        i = index + other.len();
    }
}

/// Upstream `BLI_string_pad_number_sign`: prefix a figure space unless the
/// string already starts with `-`, so numbers align by sign.
pub fn string_pad_number_sign(s: &str) -> String {
    if s.starts_with('-') {
        s.to_string()
    } else {
        format!("{FIGURE_SPACE}{s}")
    }
}

/// Upstream `BLI_string_replace_char`: replace every `src` byte with `dst`
/// (up to the first NUL).
pub fn string_replace_char(s: &mut [u8], src: u8, dst: u8) {
    let len = cstr_len(s);
    for c in &mut s[..len] {
        if *c == src {
            *c = dst;
        }
    }
}

/// Upstream `BLI_string_replace_table_exact`: if the buffer exactly matches
/// a table key, replace it with the value; returns whether it matched.
pub fn string_replace_table_exact(buf: &mut [u8], table: &[(&str, &str)]) -> bool {
    let cur = buf[..cstr_len(buf)].to_vec();
    for (from, to) in table {
        if cur == from.as_bytes() {
            write_cstr(buf, to.as_bytes());
            return true;
        }
    }
    false
}

/// Upstream `BLI_string_replace_range`: replace `buf[src_beg..src_end]` with
/// `dst`, growing/shrinking within the fixed buffer and clipping the tail
/// when it does not fit. Returns the new string length.
pub fn string_replace_range(buf: &mut [u8], src_beg: usize, src_end: usize, dst: &[u8]) -> usize {
    assert!(src_beg <= src_end);
    let cur_len = cstr_len(buf);
    assert!(src_end <= cur_len);
    if buf.is_empty() {
        return 0;
    }
    let cap = buf.len() - 1; // room excluding terminator
    let mut text: Vec<u8> = buf[..cur_len].to_vec();
    let mut dst_len = dst.len();
    if src_beg + dst_len > cap {
        dst_len = cap.saturating_sub(src_beg);
        text.truncate(src_end);
    }
    text.splice(src_beg..src_end, dst[..dst_len].iter().copied());
    text.truncate(cap);
    write_cstr(buf, &text)
}

/// Upstream `BLI_string_split_name_number(name, delim, r_number)`: split a
/// trailing `<delim><digits>` suffix, e.g. `("Cube.001", '.') -> ("Cube", 1)`.
/// No valid numeric suffix (or overflow) returns the full name and `0`.
pub fn string_split_name_number<'a>(name_full: &'a str, delim: char) -> (&'a str, i32) {
    let Some(delim_index) = name_full.rfind(delim) else {
        return (name_full, 0);
    };
    let num_str = &name_full[delim_index + delim.len_utf8()..];
    if num_str.is_empty() || !num_str.bytes().all(|b| b.is_ascii_digit()) {
        return (name_full, 0);
    }
    match num_str.parse::<i32>() {
        Ok(number) => (&name_full[..delim_index], number),
        Err(_) => (name_full, 0), // upstream: std::stoi out_of_range
    }
}

/// Upstream `BLI_string_is_decimal`: non-empty and all ASCII digits.
pub fn string_is_decimal(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// Upstream `is_char_sep`.
fn is_char_sep(c: u8) -> bool {
    matches!(c, b'.' | b' ' | b'-' | b'_')
}

/// Upstream `BLI_string_split_suffix`: split at the last separator
/// (`.`, space, `-`, `_`) not at index 0; the separator starts the suffix.
/// No separator: `(whole, "")`.
pub fn string_split_suffix(s: &str) -> (&str, &str) {
    let bytes = s.as_bytes();
    for i in (1..bytes.len()).rev() {
        if is_char_sep(bytes[i]) {
            return (&s[..i], &s[i..]);
        }
    }
    (s, "")
}

/// Upstream `BLI_string_split_prefix`: split after the first separator not
/// at index 0; the separator ends the prefix. No separator: `("", whole)`.
pub fn string_split_prefix(s: &str) -> (&str, &str) {
    let bytes = s.as_bytes();
    for i in 1..bytes.len() {
        if is_char_sep(bytes[i]) {
            return (&s[..i + 1], &s[i + 1..]);
        }
    }
    ("", s)
}

/// Upstream `BLI_string_flip_side_name`: flip L/R side markers in a name
/// (`arm.L` <-> `arm.R`, `L_arm` <-> `R_arm`, `LeftArm` <-> `RightArm`,
/// preserving case style), keeping or stripping a trailing `.###` number.
/// Names shorter than 3 bytes are returned unchanged.
pub fn string_flip_side_name(name_src: &str, strip_number: bool) -> String {
    if name_src.len() < 3 {
        return name_src.to_string();
    }
    let mut name = name_src.to_string();
    let mut number = String::new();
    // Trailing .### extension.
    if name.as_bytes().last().is_some_and(|b| b.is_ascii_digit()) {
        if let Some(idx) = name.rfind('.') {
            if name.as_bytes().get(idx + 1).is_some_and(|b| b.is_ascii_digit()) {
                if !strip_number {
                    number = name[idx..].to_string();
                }
                name.truncate(idx);
            }
        }
    }
    let len = name.len();
    let bytes = name.as_bytes();
    // Separator + l/r/L/R at the end.
    if len > 1 && is_char_sep(bytes[len - 2]) {
        let flipped = match bytes[len - 1] {
            b'l' => Some('r'),
            b'r' => Some('l'),
            b'L' => Some('R'),
            b'R' => Some('L'),
            _ => None,
        };
        if let Some(f) = flipped {
            return format!("{}{f}{number}", &name[..len - 1]);
        }
    }
    // l/r/L/R at the start followed by a separator.
    if len > 1 && is_char_sep(bytes[1]) {
        let flipped = match bytes[0] {
            b'l' => Some('r'),
            b'r' => Some('l'),
            b'L' => Some('R'),
            b'R' => Some('L'),
            _ => None,
        };
        if let Some(f) = flipped {
            return format!("{f}{}{number}", &name[1..]);
        }
    }
    // Whole-word left/right at either end (upstream requires len > 5).
    if len > 5 {
        let lower = name.to_ascii_lowercase();
        for (word, other) in [("right", "left"), ("left", "right")] {
            let at_start = lower.starts_with(word);
            let at_end = lower.ends_with(word);
            if at_start || at_end {
                let start = if at_start { 0 } else { len - word.len() };
                let orig = &name[start..start + word.len()];
                let replace = if orig.as_bytes()[0].is_ascii_lowercase() {
                    other.to_string()
                } else if orig.as_bytes()[1].is_ascii_uppercase() {
                    other.to_ascii_uppercase()
                } else {
                    let mut o = other.to_string();
                    o[..1].make_ascii_uppercase();
                    o
                };
                return format!(
                    "{}{}{}{number}",
                    &name[..start],
                    replace,
                    &name[start + word.len()..]
                );
            }
        }
    }
    format!("{name}{number}")
}

/// Upstream `BLI_uniquename_cb(unique_check, delim, name)` (string form):
/// while `unique_check` reports a clash, bump the trailing
/// `<delim>%03d` number. `unique_check` returns true when the name is taken.
pub fn uniquename_cb<F: FnMut(&str) -> bool>(mut unique_check: F, delim: char, name: &str) -> String {
    if !unique_check(name) {
        return name.to_string();
    }
    let (left, mut number) = string_split_name_number(name, delim);
    loop {
        number += 1;
        let candidate = if left.is_empty() {
            format!("{delim}{number:03}")
        } else {
            format!("{left}{delim}{number:03}")
        };
        if !unique_check(&candidate) {
            return candidate;
        }
    }
}

/// Upstream `BLI_uniquename_cb(unique_check, defname, delim, name)` (buffer
/// form): empty name first becomes `defname`; result truncated to the buffer
/// (UTF-8 boundary) as upstream.
pub fn uniquename_cb_buffer<F: FnMut(&str) -> bool>(
    mut unique_check: F,
    defname: &str,
    delim: char,
    name: &mut [u8],
) {
    if name.is_empty() {
        return;
    }
    let mut current = String::from_utf8_lossy(&name[..cstr_len(name)]).into_owned();
    if current.is_empty() {
        current = defname.to_string();
    }
    let result = uniquename_cb(&mut unique_check, delim, &current);
    // Truncate on a char boundary, reserving room for the terminator.
    let mut end = result.len().min(name.len() - 1);
    while end > 0 && !result.is_char_boundary(end) {
        end -= 1;
    }
    write_cstr(name, &result.as_bytes()[..end]);
}

/// Upstream `BLI_uniquename(list, vlink, defname, delim, name_offset, max)`:
/// make `names[index]` unique among the other entries.
pub fn uniquename(names: &mut [String], index: usize, defname: &str, delim: char) {
    let current = if names[index].is_empty() {
        defname.to_string()
    } else {
        names[index].clone()
    };
    let others: Vec<String> = names
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != index)
        .map(|(_, n)| n.clone())
        .collect();
    names[index] = uniquename_cb(|c| others.iter().any(|n| n == c), delim, &current);
}

/// Upstream `BLI_string_len_array`: total length of all strings.
pub fn string_len_array(strings: &[&str]) -> usize {
    strings.iter().map(|s| s.len()).sum()
}

/// Upstream `BLI_string_join_array`: concatenate into a fixed buffer,
/// truncating; returns bytes written excluding terminator.
pub fn string_join_array(result: &mut [u8], strings: &[&str]) -> usize {
    write_cstr(result, strings.concat().as_bytes())
}

/// Upstream `BLI_string_join_array_by_sep_char`.
pub fn string_join_array_by_sep_char(result: &mut [u8], sep: u8, strings: &[&str]) -> usize {
    write_cstr(result, string_join_array_by_sep_char_n(sep as char, strings).as_bytes())
}

/// Upstream `BLI_string_join_arrayN`: owned concatenation.
pub fn string_join_array_n(strings: &[&str]) -> String {
    strings.concat()
}

/// Upstream `BLI_string_join_array_by_sep_charN`: owned, separator between
/// (not after) elements.
pub fn string_join_array_by_sep_char_n(sep: char, strings: &[&str]) -> String {
    strings.join(&sep.to_string())
}

/// Upstream `BLI_string_join_array_by_sep_char_with_tableN`: joined string
/// plus the byte range of each element within it (upstream `table[i]`
/// pointers).
pub fn string_join_array_by_sep_char_with_table_n(
    sep: char,
    strings: &[&str],
) -> (String, Vec<Range<usize>>) {
    let mut out = String::new();
    let mut table = Vec::with_capacity(strings.len());
    for (i, s) in strings.iter().enumerate() {
        if i != 0 {
            out.push(sep);
        }
        let start = out.len();
        out.push_str(s);
        table.push(start..out.len());
    }
    (out, table)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replace_family() {
        assert_eq!(string_replace_n("a.b.c", ".", "_"), "a_b_c");
        let mut s = "aaa".to_string();
        string_replace(&mut s, "aa", "b");
        assert_eq!(s, "ba");
        assert_eq!(string_pad_number_sign("1.5"), format!("{FIGURE_SPACE}1.5"));
        assert_eq!(string_pad_number_sign("-1.5"), "-1.5");
        let mut buf = *b"a/b/c\0";
        string_replace_char(&mut buf, b'/', b'_');
        assert_eq!(&buf, b"a_b_c\0");
        let mut buf = [0u8; 16];
        write_cstr(&mut buf, b"old");
        assert!(string_replace_table_exact(&mut buf, &[("old", "new")]));
        assert_eq!(&buf[..4], b"new\0");
        let mut buf = [0u8; 16];
        write_cstr(&mut buf, b"hello world");
        assert_eq!(string_replace_range(&mut buf, 6, 11, b"there"), 11);
        assert_eq!(&buf[..12], b"hello there\0");
    }
    #[test]
    fn split_family() {
        assert_eq!(string_split_name_number("Cube.001", '.'), ("Cube", 1));
        assert_eq!(string_split_name_number("Cube", '.'), ("Cube", 0));
        assert_eq!(string_split_name_number("Cube.abc", '.'), ("Cube.abc", 0));
        assert!(string_is_decimal("123"));
        assert!(!string_is_decimal("12a"));
        assert!(!string_is_decimal(""));
        assert_eq!(string_split_suffix("bone.L"), ("bone", ".L"));
        assert_eq!(string_split_suffix("bone"), ("bone", ""));
        assert_eq!(string_split_prefix("L_bone"), ("L_", "bone"));
        assert_eq!(string_split_prefix("bone"), ("", "bone"));
    }
    #[test]
    fn flip_and_unique() {
        assert_eq!(string_flip_side_name("arm.L", false), "arm.R");
        assert_eq!(string_flip_side_name("arm.r.001", false), "arm.l.001");
        assert_eq!(string_flip_side_name("arm.r.001", true), "arm.l");
        assert_eq!(string_flip_side_name("L_arm", false), "R_arm");
        assert_eq!(string_flip_side_name("LeftArm", false), "RightArm");
        assert_eq!(string_flip_side_name("armRIGHT", false), "armLEFT");
        assert_eq!(string_flip_side_name("spine", false), "spine");
        assert_eq!(string_flip_side_name(".L", false), ".L");
        let taken = ["Cube", "Cube.001"];
        assert_eq!(
            uniquename_cb(|c| taken.contains(&c), '.', "Cube"),
            "Cube.002"
        );
        let mut names = vec!["Cube".to_string(), "Cube".to_string()];
        uniquename(&mut names, 1, "Cube", '.');
        assert_eq!(names[1], "Cube.001");
    }
    #[test]
    fn join_family() {
        assert_eq!(string_len_array(&["ab", "cde"]), 5);
        assert_eq!(string_join_array_n(&["ab", "cd"]), "abcd");
        assert_eq!(string_join_array_by_sep_char_n(',', &["a", "b"]), "a,b");
        let (joined, table) = string_join_array_by_sep_char_with_table_n(',', &["ab", "c"]);
        assert_eq!(joined, "ab,c");
        assert_eq!(table, vec![0..2, 3..4]);
        let mut buf = [0u8; 4];
        assert_eq!(string_join_array(&mut buf, &["hello"]), 3);
        assert_eq!(&buf, b"hel\0");
    }
}
