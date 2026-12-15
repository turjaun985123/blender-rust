//! Rust port of upstream Blender file `source/blender/blenlib/BLI_string_utils.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_string_utils.hh";
pub const ORIGINAL_LINES: u32 = 541;
pub const STATUS: &str = "written";

//! String utilities: replace, split name/number, flip left/right
//! names, unique names, joins. The variadic join macros
//! (`BLI_string_join`, `..._joinN`, `..._by_sep_char*`, up to 10
//! args) become slice functions plus `macro_rules` spellings.

/// `BLI_string_replaceN`: new string with all occurrences replaced.
pub fn bli_string_replace_n(s: &str, substr_old: &str, substr_new: &str) -> String {
    debug_assert!(!substr_old.is_empty());
    s.replace(substr_old, substr_new)
}
/// `BLI_string_replace(std::string&, needle, other)` in place.
pub fn bli_string_replace(haystack: &mut String, needle: &str, other: &str) {
    if needle.is_empty() {
        return;
    }
    let mut i = 0;
    while let Some(found) = haystack[i..].find(needle) {
        let index = i + found;
        haystack.replace_range(index..index + needle.len(), other);
        i = index + other.len();
    }
}
/// `BLI_string_pad_number_sign`: figure-space prefix unless negative.
pub fn bli_string_pad_number_sign(s: &str) -> String {
    if s.starts_with('-') {
        s.to_owned()
    } else {
        format!("\u{2007}{s}")
    }
}
/// `BLI_string_replace_char`.
pub fn bli_string_replace_char(s: &mut [u8], src: u8, dst: u8) {
    for b in s.iter_mut() {
        if *b == b'\0' {
            break;
        }
        if *b == src {
            *b = dst;
        }
    }
}
/// `BLI_string_replace_table_exact`: whole-string table lookup into
/// a fixed buffer; true when replaced.
pub fn bli_string_replace_table_exact(
    string: &mut [u8],
    replace_table: &[(&str, &str)],
) -> bool {
    let current = cstr_to_str(string).to_owned();
    for (from, to) in replace_table {
        if current == *from {
            copy_cstr(string, to);
            return true;
        }
    }
    false
}
/// `BLI_string_replace_range`: replace byte range in a fixed
/// buffer, clipping to fit; returns new length.
pub fn bli_string_replace_range(
    string: &mut [u8],
    src_beg: usize,
    src_end: usize,
    dst: &str,
) -> usize {
    let current = cstr_to_str(string).to_owned();
    assert!(src_beg <= src_end && src_end <= current.len());
    let mut result = String::with_capacity(current.len() + dst.len());
    result.push_str(&current[..src_beg]);
    result.push_str(dst);
    result.push_str(&current[src_end..]);
    // Clip on a char boundary to fit buffer + NUL.
    let max = string.len().saturating_sub(1);
    while result.len() > max {
        result.pop();
    }
    copy_cstr(string, &result);
    result.len()
}

fn cstr_to_str(buf: &[u8]) -> &str {
    let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    std::str::from_utf8(&buf[..end]).unwrap_or("")
}
fn copy_cstr(buf: &mut [u8], s: &str) {
    if buf.is_empty() {
        return;
    }
    let max = buf.len() - 1;
    let mut len = s.len().min(max);
    while len > 0 && !s.is_char_boundary(len) {
        len -= 1;
    }
    buf[..len].copy_from_slice(&s.as_bytes()[..len]);
    buf[len] = 0;
}

/// `BLI_string_split_name_number`: ("name.001", '.') -> ("name", 1);
/// no numeric suffix -> (whole, 0). Overflow -> (whole, 0).
pub fn bli_string_split_name_number(name_full: &str, delim: char) -> (&str, i32) {
    let Some(delim_index) = name_full.rfind(delim) else {
        return (name_full, 0);
    };
    let num_str = &name_full[delim_index + delim.len_utf8()..];
    if num_str.is_empty() || !num_str.bytes().all(|b| b.is_ascii_digit()) {
        return (name_full, 0);
    }
    match num_str.parse::<i32>() {
        Ok(number) => (&name_full[..delim_index], number),
        Err(_) => (name_full, 0),
    }
}
/// `BLI_string_is_decimal`.
pub fn bli_string_is_decimal(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn is_char_sep(c: u8) -> bool {
    matches!(c, b'.' | b' ' | b'-' | b'_')
}
/// `BLI_string_split_suffix`: "a.b.c" -> ("a.b", ".c").
pub fn bli_string_split_suffix(s: &str) -> (&str, &str) {
    let bytes = s.as_bytes();
    for i in (1..bytes.len()).rev() {
        if is_char_sep(bytes[i]) {
            return (&s[..i], &s[i..]);
        }
    }
    (s, "")
}
/// `BLI_string_split_prefix`: "a.b.c" -> ("a.", "b.c").
pub fn bli_string_split_prefix(s: &str) -> (&str, &str) {
    let bytes = s.as_bytes();
    for i in 1..bytes.len() {
        if is_char_sep(bytes[i]) {
            return (&s[..i + 1], &s[i + 1..]);
        }
    }
    ("", s)
}

/// `BLI_string_flip_side_name`: flip L/R, l/r, left/right markers;
/// optionally strip a trailing `.###` number extension.
pub fn bli_string_flip_side_name(name_src: &str, strip_number: bool) -> String {
    let mut name = name_src.to_owned();
    if name.len() < 3 {
        return name;
    }
    let mut number = String::new();
    if name.as_bytes()[name.len() - 1].is_ascii_digit() {
        if let Some(index) = name.rfind('.') {
            if name.as_bytes().get(index + 1).is_some_and(|b| b.is_ascii_digit()) {
                if !strip_number {
                    number = name[index..].to_owned();
                }
                name.truncate(index);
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
        if let Some(c) = flipped {
            return format!("{}{}{}", &name[..len - 1], c, number);
        }
    }
    // l/r/L/R + separator at the start.
    if is_char_sep(bytes[1]) {
        let flipped = match bytes[0] {
            b'l' => Some('r'),
            b'r' => Some('l'),
            b'L' => Some('R'),
            b'R' => Some('L'),
            _ => None,
        };
        if let Some(c) = flipped {
            return format!("{}{}{}", c, &name[1..], number);
        }
    }
    // left/right word at start or end (case-insensitive).
    if len > 5 {
        let lower = name.to_ascii_lowercase();
        for (word, replacement) in [("right", "left"), ("left", "right")] {
            let at_start = lower.starts_with(word);
            let at_end = lower.ends_with(word);
            if at_start || at_end {
                let index = if at_start { 0 } else { len - word.len() };
                let original = &name[index..index + word.len()];
                let replacement = if original.as_bytes()[0].is_ascii_lowercase() {
                    replacement.to_owned()
                } else if original.as_bytes()[1].is_ascii_uppercase() {
                    replacement.to_ascii_uppercase()
                } else {
                    let mut r = replacement.to_owned();
                    r[..1].make_ascii_uppercase();
                    r
                };
                return format!(
                    "{}{}{}{}",
                    &name[..index],
                    replacement,
                    &name[index + word.len()..],
                    number
                );
            }
        }
    }
    format!("{name}{number}")
}

/// `BLI_uniquename_cb` (string form): increment numeric suffix
/// (`delim` + zero-padded 3 digits) until `unique_check` is false.
/// Note upstream's check returns true when the name is taken.
pub fn bli_uniquename_cb(
    mut unique_check: impl FnMut(&str) -> bool,
    delim: char,
    name: &str,
) -> String {
    if !unique_check(name) {
        return name.to_owned();
    }
    let (left, mut number) = bli_string_split_name_number(name, delim);
    let left = left.to_owned();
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
/// `BLI_uniquename_cb` (buffer form with default name).
pub fn bli_uniquename_cb_buffer(
    unique_check: impl FnMut(&str) -> bool,
    defname: &str,
    delim: char,
    name: &mut [u8],
) {
    let current = cstr_to_str(name).to_owned();
    let start = if current.is_empty() { defname } else { &current };
    let unique = bli_uniquename_cb(unique_check, delim, start);
    copy_cstr(name, &unique);
}
/// `BLI_uniquename`: unique within a list of names (offset form
/// upstream), skipping `skip_index` (the item itself).
pub fn bli_uniquename(
    names: &[String],
    skip_index: Option<usize>,
    defname: &str,
    delim: char,
    name: &mut String,
) {
    if name.is_empty() {
        *name = defname.to_owned();
    }
    let taken: Vec<&str> = names
        .iter()
        .enumerate()
        .filter(|(i, _)| Some(*i) != skip_index)
        .map(|(_, n)| n.as_str())
        .collect();
    *name = bli_uniquename_cb(|n| taken.contains(&n), delim, name);
}

/// `BLI_string_len_array`.
pub fn bli_string_len_array(strings: &[&str]) -> usize {
    strings.iter().map(|s| s.len()).sum()
}
/// `BLI_string_join_array`: into fixed buffer, returns length.
pub fn bli_string_join_array(result: &mut [u8], strings: &[&str]) -> usize {
    let joined: String = strings.concat();
    copy_cstr(result, &joined);
    cstr_to_str(result).len()
}
/// `BLI_string_join_arrayN` / `BLI_string_joinN`.
pub fn bli_string_join_array_n(strings: &[&str]) -> String {
    strings.concat()
}
/// `BLI_string_join_array_by_sep_char`.
pub fn bli_string_join_array_by_sep_char(
    result: &mut [u8],
    sep: char,
    strings: &[&str],
) -> usize {
    let joined = strings.join(&sep.to_string());
    copy_cstr(result, &joined);
    cstr_to_str(result).len()
}
/// `BLI_string_join_array_by_sep_charN`.
pub fn bli_string_join_array_by_sep_char_n(sep: char, strings: &[&str]) -> String {
    strings.join(&sep.to_string())
}
/// `BLI_string_join_array_by_sep_char_with_tableN`: joined string
/// plus the byte offset of each part within it.
pub fn bli_string_join_array_by_sep_char_with_table_n(
    sep: char,
    strings: &[&str],
) -> (String, Vec<usize>) {
    let mut joined = String::new();
    let mut table = Vec::with_capacity(strings.len());
    for (i, s) in strings.iter().enumerate() {
        if i != 0 {
            joined.push(sep);
        }
        table.push(joined.len());
        joined.push_str(s);
    }
    (joined, table)
}

/// Variadic-macro spellings (`BLI_string_join`, `..._joinN`,
/// `..._join_by_sep_char`, `..._join_by_sep_charN`,
/// `..._join_by_sep_char_with_tableN`).
macro_rules! bli_string_join {
    ($dst:expr, $($s:expr),+ $(,)?) => {
        bli_string_join_array($dst, &[$($s),+])
    };
}
macro_rules! bli_string_join_n {
    ($($s:expr),+ $(,)?) => {
        bli_string_join_array_n(&[$($s),+])
    };
}
macro_rules! bli_string_join_by_sep_char {
    ($dst:expr, $sep:expr, $($s:expr),+ $(,)?) => {
        bli_string_join_array_by_sep_char($dst, $sep, &[$($s),+])
    };
}
macro_rules! bli_string_join_by_sep_char_n {
    ($sep:expr, $($s:expr),+ $(,)?) => {
        bli_string_join_array_by_sep_char_n($sep, &[$($s),+])
    };
}

pub(crate) use {
    bli_string_join, bli_string_join_by_sep_char, bli_string_join_by_sep_char_n,
    bli_string_join_n,
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn string_utils() {
        assert_eq!(bli_string_replace_n("a-b-a", "a", "x"), "x-b-x");
        assert_eq!(bli_string_pad_number_sign("1.5"), "\u{2007}1.5");
        assert_eq!(bli_string_pad_number_sign("-1.5"), "-1.5");
        assert_eq!(bli_string_split_name_number("Cube.001", '.'), ("Cube", 1));
        assert_eq!(bli_string_split_name_number("Cube", '.'), ("Cube", 0));
        assert!(bli_string_is_decimal("123"));
        assert!(!bli_string_is_decimal("12a"));
        assert_eq!(bli_string_split_suffix("a.b.c"), ("a.b", ".c"));
        assert_eq!(bli_string_split_prefix("a.b.c"), ("a.", "b.c"));
        assert_eq!(bli_string_flip_side_name("arm.L", false), "arm.R");
        assert_eq!(bli_string_flip_side_name("arm.L.001", false), "arm.R.001");
        assert_eq!(bli_string_flip_side_name("arm.L.001", true), "arm.R");
        assert_eq!(bli_string_flip_side_name("L_arm", false), "R_arm");
        assert_eq!(bli_string_flip_side_name("LeftArm", false), "RightArm");
        assert_eq!(bli_string_flip_side_name("armRIGHT", false), "armLEFT");
        let taken = ["Cube", "Cube.001"];
        assert_eq!(
            bli_uniquename_cb(|n| taken.contains(&n), '.', "Cube"),
            "Cube.002"
        );
        assert_eq!(bli_string_join_array_n(&["a", "b"]), "ab");
        assert_eq!(bli_string_join_array_by_sep_char_n('/', &["a", "b"]), "a/b");
        let (joined, table) =
            bli_string_join_array_by_sep_char_with_table_n('/', &["ab", "c"]);
        assert_eq!((joined.as_str(), table), ("ab/c", vec![0, 3]));
    }
}
