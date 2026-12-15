//! Sort commit identifiers read from stdin by commit date, oldest first (for cherry-pick collection).
//!
//! Converted from upstream Blender `tools/git/git_sort_commits.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/git/git_sort_commits.py";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written";


/// Strip an `rB`/`rBA`-style Phabricator prefix: leading `r` followed
/// by uppercase letters.
pub fn strip_sha1(sha1: &str) -> &str {
    let bytes = sha1.as_bytes();
    if bytes.first() == Some(&b'r') {
        let mut i = 1;
        while i < bytes.len() && bytes[i].is_ascii_uppercase() {
            i += 1;
        }
        if i > 1 {
            return &sha1[i..];
        }
    }
    sha1
}

/// A commit with its date key, as supplied by the caller's git lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    pub sha1: String,
    /// Sortable date representation (epoch seconds upstream).
    pub date: i64,
}

/// Parse whitespace-separated identifiers from stdin text, stripping
/// prefixes, and look up dates through the caller.
pub fn collect_commits(input: &str, date_of: impl Fn(&str) -> i64) -> Vec<Commit> {
    input
        .split_whitespace()
        .map(|token| {
            let sha1 = strip_sha1(token).to_string();
            let date = date_of(&sha1);
            Commit { sha1, date }
        })
        .collect()
}

/// Sort oldest first (stable for equal dates) and return the SHA1s
/// to print, one per line.
pub fn sort_commits(commits: &mut [Commit]) -> Vec<String> {
    commits.sort_by_key(|c| c.date);
    commits.iter().map(|c| c.sha1.clone()).collect()
}

pub fn main_output(input: &str, date_of: impl Fn(&str) -> i64) -> String {
    let mut commits = collect_commits(input, date_of);
    let mut out = sort_commits(&mut commits).join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stripping_and_sorting() {
        assert_eq!(strip_sha1("rBabc123"), "abc123");
        assert_eq!(strip_sha1("rBAabc"), "abc");
        assert_eq!(strip_sha1("abc123"), "abc123");
        let dates = |sha: &str| match sha {
            "aaa" => 30,
            "bbb" => 10,
            _ => 20,
        };
        assert_eq!(main_output("rBaaa bbb ccc\n", dates), "bbb\nccc\naaa\n");
    }
}
