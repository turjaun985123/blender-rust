//! Rust conversion of upstream Blender tool `tools/utils_maintenance/cmake_sort_filelists.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_maintenance/cmake_sort_filelists.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 167;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: directory-existence check for header entries supplied by caller; batch file editing recorded, not executed";

use std::collections::HashSet;

pub const SOURCE_DIRS: &[&str] = &["source", "intern/ghost"];
pub const SOURCE_EXT: &[&str] = &[
    ".c", ".h", ".cpp", ".hpp", ".cc", ".hh", ".cxx", ".hxx", ".inl", ".m", ".mm",
];
/// Commands whose argument order is significant.
pub const SORT_SKIP_COMMANDS: &[&str] = &["add_custom_command"];
/// Variables whose entry order is significant.
pub const SORT_SKIP_VARIABLES: &[&str] = &["LIB", "TEST_LIB"];

fn strip_comment(line: &str) -> &str { line.split('#').next().unwrap_or("") }

/// `is_dir` answers the original's filesystem check for header dirs.
pub fn can_sort(line: &str, is_dir: impl Fn(&str) -> bool) -> bool {
    let l = strip_comment(line).trim();
    if SOURCE_EXT.iter().any(|e| l.ends_with(e)) && !l.contains('(') && !l.contains(')') {
        return true;
    }
    if !l.is_empty() && is_dir(l) { return true; }
    if (l.starts_with("bf_") || l.starts_with("extern_")) && !l.contains('.') && !l.contains('/') {
        return true;
    }
    false
}

pub fn can_sort_compat(a: &str, b: &str) -> bool {
    let (a, b) = (strip_comment(a), strip_comment(b));
    let indent = |s: &str| s.len() - s.trim_start().len();
    if indent(a) != indent(b) { return false; }
    let a_ls: Vec<&str> = a.split('/').collect();
    let b_ls: Vec<&str> = b.split('/').collect();
    if a_ls.len() == 1 && b_ls.len() == 1 { return true; }
    a_ls.len() == b_ls.len() && a_ls[..a_ls.len() - 1] == b_ls[..b_ls.len() - 1]
}

fn is_skip_command(cmd: &str, args: &[&str]) -> bool {
    if SORT_SKIP_COMMANDS.contains(&cmd) { return true; }
    if cmd == "set" && args.first().map(|a| SORT_SKIP_VARIABLES.contains(a)).unwrap_or(false) {
        return true;
    }
    if cmd == "list" && args.get(1).map(|a| SORT_SKIP_VARIABLES.contains(a)).unwrap_or(false) {
        return true;
    }
    false
}

/// Line indices inside order-significant commands.
pub fn calc_skip_lines(lines: &[&str]) -> HashSet<usize> {
    let mut skip = HashSet::new();
    let mut depth: i64 = 0;
    let mut in_skip = false;
    for (i, line) in lines.iter().enumerate() {
        let stripped = strip_comment(line);
        if !in_skip {
            let ls = stripped.trim_start();
            if let Some(paren) = ls.find('(') {
                let cmd = ls[..paren].trim();
                let args: Vec<&str> = ls[paren + 1..].split_whitespace().collect();
                if is_skip_command(cmd, &args) { in_skip = true; depth = 0; }
            }
        }
        if in_skip {
            skip.insert(i);
            depth += stripped.matches('(').count() as i64
                - stripped.matches(')').count() as i64;
            if depth <= 0 { in_skip = false; }
        }
    }
    skip
}

pub fn sort_cmake_file_lists(data_src: &str, is_dir: impl Fn(&str) -> bool) -> Option<String> {
    let mut lines: Vec<&str> = data_src.split_inclusive('\n').collect();
    let skip = calc_skip_lines(&lines);
    let mut i = 0;
    while i < lines.len() {
        if can_sort(lines[i], &is_dir) {
            let mut j = i;
            while j + 1 < lines.len()
                && can_sort(lines[j + 1], &is_dir)
                && can_sort_compat(lines[i], lines[j + 1])
            { j += 1; }
            if i != j && !skip.contains(&i) { lines[i..=j].sort(); }
            i = j;
        }
        i += 1;
    }
    let dst = lines.concat();
    if dst != data_src { Some(dst) } else { None }
}

pub fn is_text(path: &str) -> bool { path.ends_with("CMakeLists.txt") }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sorts_and_skips() {
        let src = "set(SRC\n  b.c\n  a.c\n)\nset(LIB\n  z\n  a\n)\n";
        let dst = sort_cmake_file_lists(src, |_| false).unwrap();
        assert!(dst.contains("  a.c\n  b.c\n"));
        assert!(dst.contains("  z\n  a\n"));
    }
}
