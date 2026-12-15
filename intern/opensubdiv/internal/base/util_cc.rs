//! Rust port of upstream Blender file `intern/opensubdiv/internal/base/util.cc` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/base/util.cc";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written";

//! stringSplit: byte-wise split on a separator set. Note the exact
//! trailing-token rule: a final empty token is emitted only when
//! `!skip_empty` and the string ended on a separator (and was non-empty
//! up to it); an empty input yields no tokens either way.

pub fn string_split(tokens: &mut Vec<String>, s: &str, separators: &str, skip_empty: bool) {
    let bytes = s.as_bytes();
    let seps = separators.as_bytes();
    let mut token_start = 0usize;
    let mut token_length = 0usize;
    for i in 0..bytes.len() {
        if !seps.contains(&bytes[i]) {
            token_length += 1;
        } else {
            if token_length > 0 || !skip_empty {
                tokens.push(s[token_start..token_start + token_length].to_string());
            }
            token_start = i + 1;
            token_length = 0;
        }
    }
    if token_length != 0
        || (!skip_empty && token_start > 0 && seps.contains(&bytes[token_start - 1]))
    {
        tokens.push(s[token_start..token_start + token_length].to_string());
    }
}

/// Convenience wrapper returning a fresh vector.
pub fn split(s: &str, separators: &str, skip_empty: bool) -> Vec<String> {
    let mut t = Vec::new();
    string_split(&mut t, s, separators, skip_empty);
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cases() {
        assert_eq!(split("3_6_0", "_", true).len(), 3);
        assert_eq!(split("a__b", "_", true), vec!["a".to_string(), "b".to_string()]);
        assert_eq!(split("a__b", "_", false),
                   vec!["a".to_string(), "".to_string(), "b".to_string()]);
        assert_eq!(split("a_", "_", false), vec!["a".to_string(), "".to_string()]);
        assert_eq!(split("a_", "_", true), vec!["a".to_string()]);
        assert_eq!(split("", "_", false), Vec::<String>::new());
        assert_eq!(split("_", "_", false), vec!["".to_string(), "".to_string()]);
        assert_eq!(split("a,b;c", ",;", true), vec!["a".to_string(), "b".to_string(), "c".to_string()]);
        // Appends rather than clearing.
        let mut t = vec!["x".to_string()];
        string_split(&mut t, "y", "_", true);
        assert_eq!(t.len(), 2);
    }
}
