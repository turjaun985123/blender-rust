//! Rust conversion of upstream Blender tool `tools/utils_maintenance/c_struct_clean.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_maintenance/c_struct_clean.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 102;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: pygments lexing pass (dead code upstream) omitted; batch file editing recorded, not executed";

use std::collections::HashMap;

pub const SOURCE_DIRS: &[&str] = &["source", "intern/ghost"];
pub const SOURCE_EXT: &[&str] = &[
    ".c", ".h", ".cpp", ".hpp", ".cc", ".hh", ".cxx", ".hxx", ".inl", ".m", ".mm",
];

pub fn word_occurrences(data: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    let mut word = String::new();
    for ch in data.chars().chain(std::iter::once(' ')) {
        if ch.is_ascii_alphanumeric() || ch == '_' { word.push(ch); }
        else if !word.is_empty() {
            if word.chars().next().map(|c| c.is_ascii_alphabetic() || c == '_').unwrap_or(false) {
                *counts.entry(word.clone()).or_insert(0) += 1;
            }
            word.clear();
        }
    }
    counts
}

/// Name in a `struct Name;` forward-declaration line, if it is one.
pub fn struct_forward_decl(line: &str) -> Option<&str> {
    let body = line.trim_end().strip_suffix(';')?;
    let words: Vec<&str> = body.split_whitespace().collect();
    match words.as_slice() {
        ["struct", name] => Some(name),
        _ => None,
    }
}

/// Remove forward declarations whose struct name occurs nowhere else.
/// Returns (replacement if changed, removed names in order).
pub fn clean_structs(data_src: &str) -> (Option<String>, Vec<String>) {
    let occurrences = word_occurrences(data_src);
    let mut removed = Vec::new();
    let mut kept: Vec<&str> = Vec::new();
    for line in data_src.split_inclusive('\n') {
        if let Some(name) = struct_forward_decl(line) {
            if occurrences.get(name) == Some(&1) {
                removed.push(name.to_string());
                continue;
            }
        }
        kept.push(line);
    }
    let dst = kept.concat();
    (if dst != data_src { Some(dst) } else { None }, removed)
}

pub fn is_text(path: &str) -> bool { SOURCE_EXT.iter().any(|e| path.ends_with(e)) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn removes_unused() {
        let src = "struct Used;\nstruct Unused;\nUsed *p;\n";
        let (dst, removed) = clean_structs(src);
        assert_eq!(removed, vec!["Unused"]);
        assert_eq!(dst.unwrap(), "struct Used;\nUsed *p;\n");
    }
}
