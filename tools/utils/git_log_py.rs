//! Inspect git commits: author, co-authors, date, body, files, diff.
//! Converted from upstream Blender `tools/utils/git_log.py`
//! (GPL-2.0-or-later). Git subprocesses are recorded as actions and
//! their outputs supplied by the caller; nothing is executed here.

use std::path::{Path, PathBuf};

pub const ORIGINAL_PATH: &str = "tools/utils/git_log.py";
pub const ORIGINAL_LINES: u32 = 259;
pub const STATUS: &str =
    "written-partial: git log/rev-parse subprocesses recorded as actions with caller-supplied output, not executed";

/// A recorded git command.
pub type Action = Vec<String>;

#[derive(Debug, Clone, Default)]
pub struct GitCommit {
    pub sha1: Vec<u8>,
    git_dir: String,
    author: Option<String>,
    date_timestamp: Option<i64>,
    body: Option<String>,
    files: Option<Vec<Vec<u8>>>,
    files_status: Option<Vec<Vec<Vec<u8>>>>,
    diff: Option<String>,
}

impl GitCommit {
    pub fn new(sha1: Vec<u8>, git_dir: String) -> Self {
        GitCommit {
            sha1,
            git_dir,
            ..Default::default()
        }
    }

    /// `git [prefix] --git-dir <dir> log -1 <sha1> --format=<fmt> [suffix]`
    pub fn log_format_action(
        &self,
        format: &str,
        args_prefix: &[&str],
        args_suffix: &[&str],
    ) -> Action {
        let mut cmd: Action = vec!["git".into()];
        cmd.extend(args_prefix.iter().map(|s| s.to_string()));
        cmd.push("--git-dir".into());
        cmd.push(self.git_dir.clone());
        cmd.push("log".into());
        cmd.push("-1".into());
        cmd.push(String::from_utf8_lossy(&self.sha1).into_owned());
        cmd.push(format!("--format={format}"));
        cmd.extend(args_suffix.iter().map(|s| s.to_string()));
        cmd
    }

    pub fn sha1_short_action(&self) -> Action {
        vec![
            "git".into(),
            "--git-dir".into(),
            self.git_dir.clone(),
            "rev-parse".into(),
            "--short".into(),
            String::from_utf8_lossy(&self.sha1).into_owned(),
        ]
    }

    pub fn parse_sha1_short(output: &[u8]) -> String {
        String::from_utf8_lossy(output).trim().to_string()
    }

    /// Author from `%an <%ae>` output (trailing newline stripped,
    /// invalid UTF-8 ignored, cached).
    pub fn author_from_output(&mut self, output: &[u8]) -> &str {
        if self.author.is_none() {
            let content = strip_last_byte(output);
            self.author = Some(String::from_utf8_lossy(content).into_owned());
        }
        self.author.as_deref().unwrap()
    }

    pub fn author_action(&self) -> Action {
        self.log_format_action("%an <%ae>", &[], &[])
    }

    pub fn body_from_output(&mut self, output: &[u8]) -> &str {
        if self.body.is_none() {
            let content = strip_last_byte(output);
            self.body = Some(String::from_utf8_lossy(content).into_owned());
        }
        self.body.as_deref().unwrap()
    }

    pub fn body_action(&self) -> Action {
        self.log_format_action("%B", &[], &[])
    }

    pub fn cached_body(&self) -> Option<&str> {
        self.body.as_deref()
    }

    /// Co-authors from `Co-authored-by:` trailers in the body.
    /// Normalizes to `Name <email>` form.
    pub fn co_authors(&self) -> Vec<String> {
        let body = self.body.as_deref().unwrap_or("");
        co_authors_from_body(body)
    }

    pub fn date_action(&self) -> Action {
        self.log_format_action("%ct", &[], &[])
    }

    /// Committer timestamp from `%ct` output (cached). The original
    /// converted to a local datetime; the timestamp is kept here.
    pub fn date_from_output(&mut self, output: &[u8]) -> i64 {
        if self.date_timestamp.is_none() {
            let text = String::from_utf8_lossy(output);
            self.date_timestamp = Some(text.trim().parse().unwrap_or(0));
        }
        self.date_timestamp.unwrap()
    }

    pub fn subject(&self) -> String {
        let body = self.body.as_deref().unwrap_or("");
        body.trim_start()
            .split('\n')
            .next()
            .unwrap_or("")
            .to_string()
    }

    pub fn files_action(&self) -> Action {
        self.log_format_action(
            "format:",
            &["-c", "diff.renameLimit=10000"],
            &["--name-only"],
        )
    }

    pub fn files_from_output(&mut self, output: &[u8]) -> &[Vec<u8>] {
        if self.files.is_none() {
            self.files = Some(
                output
                    .split(|b| *b == b'\n')
                    .filter(|f| !f.is_empty())
                    .map(|f| f.to_vec())
                    .collect(),
            );
        }
        self.files.as_deref().unwrap()
    }

    pub fn files_status_action(&self) -> Action {
        self.log_format_action(
            "format:",
            &["-c", "diff.renameLimit=10000"],
            &["--name-status"],
        )
    }

    pub fn files_status_from_output(&mut self, output: &[u8]) -> &[Vec<Vec<u8>>] {
        if self.files_status.is_none() {
            self.files_status = Some(
                output
                    .split(|b| *b == b'\n')
                    .filter(|f| !f.is_empty())
                    .map(|line| split_whitespace_once(line))
                    .collect(),
            );
        }
        self.files_status.as_deref().unwrap()
    }

    pub fn diff_action(&self) -> Action {
        self.log_format_action("", &["-c", "diff.renameLimit=10000"], &["-p"])
    }

    pub fn diff_from_output(&mut self, output: &[u8]) -> &str {
        if self.diff.is_none() {
            self.diff = Some(String::from_utf8_lossy(output).into_owned());
        }
        self.diff.as_deref().unwrap()
    }

    /// Actions needed to cache all properties except the diff.
    pub fn cache_actions(&self) -> Vec<Action> {
        vec![
            self.author_action(),
            self.date_action(),
            self.body_action(),
            self.files_action(),
            self.files_status_action(),
        ]
    }
}

fn strip_last_byte(output: &[u8]) -> &[u8] {
    if output.is_empty() {
        output
    } else {
        &output[..output.len() - 1]
    }
}

/// Python `bytes.split(None, 1)`: split on first whitespace run.
pub fn split_whitespace_once(line: &[u8]) -> Vec<Vec<u8>> {
    let mut start = 0;
    while start < line.len() && line[start].is_ascii_whitespace() {
        start += 1;
    }
    let mut end = start;
    while end < line.len() && !line[end].is_ascii_whitespace() {
        end += 1;
    }
    if end == line.len() {
        return vec![line[start..end].to_vec()];
    }
    let mut rest = end;
    while rest < line.len() && line[rest].is_ascii_whitespace() {
        rest += 1;
    }
    vec![line[start..end].to_vec(), line[rest..].to_vec()]
}

/// Extract `Co-authored-by:` trailers (line-anchored, `[ \t]*` after
/// the colon), normalizing each to `Name <email>`.
pub fn co_authors_from_body(body: &str) -> Vec<String> {
    let mut authors = Vec::new();
    for line in body.lines() {
        let Some(rest) = line.strip_prefix("Co-authored-by:") else {
            continue;
        };
        let mut author = rest.trim_start_matches([' ', '\t']).to_string();
        if !(author.contains('<') && author.contains('>')) {
            author.push_str(" <>");
        } else if !author.ends_with('>') {
            if let Some(pos) = author.rfind('>') {
                author.truncate(pos + 1);
            }
        }
        authors.push(author);
    }
    authors
}

#[derive(Debug, Clone)]
pub struct GitCommitIter {
    path: String,
    git_dir: String,
    sha1_range: String,
}

impl GitCommitIter {
    pub fn new(path: &str, sha1_range: &str) -> Self {
        GitCommitIter {
            path: path.to_string(),
            git_dir: Path::new(path).join(".git").to_string_lossy().into_owned(),
            sha1_range: sha1_range.to_string(),
        }
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    /// `git --git-dir <dir> log <range> --format=%H` (recorded action).
    pub fn iter_action(&self) -> Action {
        vec![
            "git".into(),
            "--git-dir".into(),
            self.git_dir.clone(),
            "log".into(),
            self.sha1_range.clone(),
            "--format=%H".into(),
        ]
    }

    /// Parse the `%H` output lines into commits (empty line ends it,
    /// as in the original readline loop).
    pub fn commits_from_output(&self, output: &[u8]) -> Vec<GitCommit> {
        let mut commits = Vec::new();
        for line in output.split(|b| *b == b'\n') {
            if line.is_empty() {
                break;
            }
            commits.push(GitCommit::new(line.to_vec(), self.git_dir.clone()));
        }
        commits
    }
}

#[derive(Debug, Clone)]
pub struct GitRepo {
    path: String,
    git_dir: String,
}

impl GitRepo {
    pub fn new(path: &str) -> Self {
        GitRepo {
            path: path.to_string(),
            git_dir: Path::new(path).join(".git").to_string_lossy().into_owned(),
        }
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn git_dir(&self) -> PathBuf {
        PathBuf::from(&self.git_dir)
    }

    /// `git --git-dir <dir> rev-parse --abbrev-ref HEAD` (recorded).
    pub fn branch_action(&self) -> Action {
        vec![
            "git".into(),
            "--git-dir".into(),
            self.git_dir.clone(),
            "rev-parse".into(),
            "--abbrev-ref".into(),
            "HEAD".into(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn co_author_normalization() {
        let body = "Subject\n\nCo-authored-by: Jane <jane@x>\nCo-authored-by:  No Email\nCo-authored-by: Junk <j@x> trailing\n";
        assert_eq!(
            co_authors_from_body(body),
            vec!["Jane <jane@x>", "No Email <>", "Junk <j@x>"]
        );
    }

    #[test]
    fn commit_parsing_and_cache() {
        let mut commit = GitCommit::new(b"abc123".to_vec(), "/repo/.git".into());
        assert_eq!(commit.author_from_output(b"Dev <dev@x>\n"), "Dev <dev@x>");
        assert_eq!(commit.body_from_output(b"Fix thing\n\nbody\n"), "Fix thing\n\nbody");
        assert_eq!(commit.subject(), "Fix thing");
        assert_eq!(commit.date_from_output(b"1700000000\n"), 1700000000);
        let files = commit.files_from_output(b"a.c\nb.c\n").to_vec();
        assert_eq!(files.len(), 2);
        let status = commit.files_status_from_output(b"M\ta.c\nA  b.c\n").to_vec();
        assert_eq!(status[0], vec![b"M".to_vec(), b"a.c".to_vec()]);
        assert!(commit.files_action().contains(&"--name-only".to_string()));
    }

    #[test]
    fn iter_parsing_stops_at_blank() {
        let iter = GitCommitIter::new("/repo", "HEAD");
        let commits = iter.commits_from_output(b"aaa\nbbb\n\nccc\n");
        assert_eq!(commits.len(), 2);
        assert!(iter.iter_action().contains(&"--format=%H".to_string()));
    }
}
