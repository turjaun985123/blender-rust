//! Rust conversion of upstream Blender tool `tools/utils_ide/qtcreator/externaltools/qtc_expand_tabmix.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_ide/qtcreator/externaltools/qtc_expand_tabmix.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 25;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const TABSIZE: usize = 4;

/// Expand tabs after any leading tab run (which is preserved verbatim),
/// then strip trailing spaces/tabs. Mirrors the original line filter.
pub fn expand_line(line: &str) -> String {
    let lead = line.len() - line.trim_start_matches('\t').len();
    let (pre, post) = line.split_at(lead);
    let mut out = String::from(pre);
    let mut col = 0usize;
    for ch in post.chars() {
        if ch == '\t' {
            let n = TABSIZE - (col % TABSIZE);
            out.extend(std::iter::repeat_n(' ', n));
            col += n;
        } else { out.push(ch); col += 1; }
    }
    out.trim_end_matches([' ', '\t']).to_string()
}

pub fn transform(txt: &str) -> String {
    txt.split('\n').map(expand_line).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn leading_tabs_kept() { assert_eq!(expand_line("\t\ta\tb  "), "\t\ta   b"); }
    #[test] fn plain() { assert_eq!(transform("a\nb\t"), "a\nb"); }
}
