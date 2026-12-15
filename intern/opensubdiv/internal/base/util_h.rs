//! Rust port of upstream Blender file `intern/opensubdiv/internal/base/util.h` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/base/util.h";
pub const ORIGINAL_LINES: u32 = 20;
pub const STATUS: &str = "written";

//! Declaration mirror for stringSplit (see util_cc for the definition).

/// Split `s` on any char in `separators`, appending tokens to `tokens`.
/// Empty tokens are dropped iff `skip_empty`.
pub fn string_split(tokens: &mut Vec<String>, s: &str, separators: &str, skip_empty: bool) {
    // Definition lives in util_cc.rs; this header mirror forwards to the
    // same algorithm so the declaration is usable standalone.
    let mut start = 0usize;
    let mut len = 0usize;
    let bytes = s.as_bytes();
    for i in 0..bytes.len() {
        if !separators.as_bytes().contains(&bytes[i]) {
            len += 1;
        } else {
            if len > 0 || !skip_empty {
                tokens.push(s[start..start + len].to_string());
            }
            start = i + 1;
            len = 0;
        }
    }
    if len != 0
        || (!skip_empty && start > 0 && separators.as_bytes().contains(&bytes[start - 1]))
    {
        tokens.push(s[start..start + len].to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decl_usable() {
        let mut t = Vec::new();
        string_split(&mut t, "a_b", "_", true);
        assert_eq!(t, vec!["a".to_string(), "b".to_string()]);
    }
}
