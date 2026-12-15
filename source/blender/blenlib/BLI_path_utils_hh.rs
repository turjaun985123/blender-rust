//! Rust conversion of upstream Blender file `source/blender/blenlib/BLI_path_utils.hh`.
//!
//! Upstream commit: 7d892b4e. The header declares the `BLI_path_*` API
//! (implemented in `intern/path_utils.cc`, mirrored in
//! `intern/path_utils_cc.rs`) and owns: the native separator constants,
//! `BLI_path_slash_is_native_compat`, the variadic `BLI_path_join` overloads
//! (forwarding to `BLI_path_join_array`), the `BLI_path_cmp`/`BLI_path_ncmp`
//! aliases and the `FILENAME_*` macros. Those are implemented here.
//! Blender path semantics preserved: `//` is the blend-file-relative prefix,
//! and on Unix only `/` is a separator (on Windows both `/` and `\` are).

use std::cmp::Ordering;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_path_utils.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 803;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Upstream `SEP` — native path separator.
#[cfg(windows)]
pub const SEP: u8 = b'\\';
#[cfg(not(windows))]
pub const SEP: u8 = b'/';
/// Upstream `ALTSEP` — the other separator.
#[cfg(windows)]
pub const ALTSEP: u8 = b'/';
#[cfg(not(windows))]
pub const ALTSEP: u8 = b'\\';
/// Upstream `SEP_STR`.
#[cfg(windows)]
pub const SEP_STR: &str = "\\";
#[cfg(not(windows))]
pub const SEP_STR: &str = "/";
/// Upstream `ALTSEP_STR`.
#[cfg(windows)]
pub const ALTSEP_STR: &str = "/";
#[cfg(not(windows))]
pub const ALTSEP_STR: &str = "\\";

/// Upstream `FILENAME_PARENT`.
pub const FILENAME_PARENT: &str = "..";
/// Upstream `FILENAME_CURRENT`.
pub const FILENAME_CURRENT: &str = ".";
/// Upstream `FILENAME_IS_PARENT(_n)`.
pub fn filename_is_parent(name: &str) -> bool {
    name == FILENAME_PARENT
}
/// Upstream `FILENAME_IS_CURRENT(_n)`.
pub fn filename_is_current(name: &str) -> bool {
    name == FILENAME_CURRENT
}
/// Upstream `FILENAME_IS_CURRPAR(_n)`.
pub fn filename_is_currpar(name: &str) -> bool {
    filename_is_current(name) || filename_is_parent(name)
}

/// Upstream `BLI_path_slash_is_native_compat(ch)`: true when `ch` can be a
/// separator on this platform (Unix: only `/`; Windows: `/` or `\`).
pub fn path_slash_is_native_compat(ch: u8) -> bool {
    if ch == SEP {
        return true;
    }
    cfg!(windows) && ch == ALTSEP
}

/// Upstream `BLI_path_cmp`: case-insensitive on Windows, bytewise elsewhere.
pub fn path_cmp(p1: &str, p2: &str) -> Ordering {
    #[cfg(windows)]
    {
        p1.to_ascii_lowercase().cmp(&p2.to_ascii_lowercase())
    }
    #[cfg(not(windows))]
    {
        p1.cmp(p2)
    }
}

/// Upstream `BLI_path_ncmp`: `path_cmp` over at most `n` bytes.
pub fn path_ncmp(p1: &str, p2: &str, n: usize) -> Ordering {
    let a = &p1.as_bytes()[..n.min(p1.len())];
    let b = &p2.as_bytes()[..n.min(p2.len())];
    #[cfg(windows)]
    {
        a.to_ascii_lowercase().cmp(&b.to_ascii_lowercase())
    }
    #[cfg(not(windows))]
    {
        a.cmp(b)
    }
}

/// Upstream `BLI_path_join_array` semantics, returning an owned `String`
/// (the buffer/truncation form lives in the `.cc` conversion):
/// components are joined with `SEP`, leading/trailing separators of inner
/// components are collapsed, a leading all-slashes component (e.g. `//`
/// blend-relative or `/`) is kept verbatim, and a trailing separator on the
/// last non-empty component is preserved.
pub fn path_join_array(parts: &[&str]) -> String {
    assert!(!parts.is_empty(), "BLI_path_join_array needs >= 1 component");
    let first = parts[0];
    // All-slashes first component: keep as-is, join the rest after it.
    if !first.is_empty() && first.bytes().all(|c| c == b'/') {
        if parts.len() == 1 {
            return first.to_string();
        }
        let rest = path_join_array(&parts[1..]);
        return format!("{first}{rest}");
    }
    let mut out = String::new();
    let mut has_trailing_slash = false;
    // First component: strip trailing separators unless it is only separators.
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

/// Upstream variadic `BLI_path_join(dst, a, b, ...)` (1..=10 components);
/// in Rust the components are a slice. See `path_join_array`.
pub fn path_join(parts: &[&str]) -> String {
    path_join_array(parts)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separators() {
        assert!(path_slash_is_native_compat(b'/'));
        #[cfg(not(windows))]
        assert!(!path_slash_is_native_compat(b'\\'));
        assert!(filename_is_currpar(".."));
        assert!(filename_is_currpar("."));
        assert!(!filename_is_currpar("..."));
    }
    #[test]
    fn join_semantics() {
        let s = SEP_STR;
        assert_eq!(path_join(&["a", "b", "c"]), format!("a{s}b{s}c"));
        assert_eq!(path_join(&["a/", "/b/", "/c"]), format!("a{s}b{s}c"));
        // Blend-relative `//` prefix is kept verbatim (Unix separators).
        #[cfg(not(windows))]
        assert_eq!(path_join(&["//", "textures", "a.png"]), "//textures/a.png");
        assert_eq!(path_join(&["a", "b/"]), format!("a{s}b{s}"));
        assert_eq!(path_join(&["", "b"]), "b");
        assert_eq!(path_join(&["only"]), "only");
        assert_eq!(path_join(&["/"]), "/");
    }
}
