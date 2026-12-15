//! Rust conversion of upstream Blender tool `tools/utils/git_log_review_commits.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils/git_log_review_commits.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 258;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: raw terminal key reading, git subprocess and accept/reject file appends recorded as actions, not executed";

pub const USE_COLOR: bool = true;

pub fn color_code(color: &str) -> &'static str {
    match color {
        "black" => "\x1b[0;30m", "bright_gray" => "\x1b[0;37m",
        "blue" => "\x1b[0;34m", "white" => "\x1b[1;37m",
        "green" => "\x1b[0;32m", "bright_blue" => "\x1b[1;34m",
        "cyan" => "\x1b[0;36m", "bright_green" => "\x1b[1;32m",
        "red" => "\x1b[0;31m", "bright_cyan" => "\x1b[1;36m",
        "purple" => "\x1b[0;35m", "bright_red" => "\x1b[1;31m",
        "yellow" => "\x1b[0;33m", "bright_purple" => "\x1b[1;35m",
        "dark_gray" => "\x1b[1;30m", "bright_yellow" => "\x1b[1;33m",
        _ => "\x1b[0m",
    }
}

pub fn colorize(msg: &str, color: &str) -> String {
    if USE_COLOR { format!("{}{}{}", color_code(color), msg, color_code("normal")) }
    else { msg.to_string() }
}

/// A commit as supplied by the `git_log` helper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    pub sha1: String,
    pub author: String,
    pub date: String,
    pub body: String,
    pub files_status: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    ClearScreen,
    /// `git --git-dir <dir> show <sha1> --format=%n`
    GitShow { git_dir: String, sha1: String },
    Print(String),
    ReadKey,
    AppendFile { path: String, contents: String },
}

pub const ACCEPT_FILE: &str = "review_accept.txt";
pub const REJECT_FILE: &str = "review_reject.txt";

pub fn print_commit(c: &Commit) -> String {
    let mut out = String::from(
        "------------------------------------------------------------------------------\n");
    out.push_str(&format!("{} {}\n\n", colorize(&format!("{{{{GitCommit|{}}}}}", c.sha1), "green"),
                          colorize(&c.author, "bright_blue")));
    out.push_str(&format!("{}\n\n", colorize(&c.body, "normal")));
    out.push_str(&format!("{}\n", colorize(&format!("Files: ({})", c.files_status.len()), "yellow")));
    for (status, path) in &c.files_status {
        out.push_str(&format!("{}\n", colorize(&format!("  {status} {path}"), "yellow")));
    }
    out.push('\n');
    out
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Args {
    pub source_dir: String,
    pub range_sha1: String,
    pub author: Option<String>,
    pub filter_type: Option<String>,
}

pub fn argparse_create(args: &[String]) -> Result<Args, String> {
    let mut parsed = Args::default();
    let mut i = 0;
    while i < args.len() {
        let (flag, inline) = match args[i].split_once('=') {
            Some((f, v)) => (f.to_string(), Some(v.to_string())),
            None => (args[i].clone(), None),
        };
        let mut value = || -> Result<String, String> {
            if let Some(v) = &inline { return Ok(v.clone()); }
            i += 1;
            args.get(i).cloned().ok_or_else(|| format!("{flag} requires a value"))
        };
        match flag.as_str() {
            "--source" => parsed.source_dir = value()?,
            "--range" => parsed.range_sha1 = value()?,
            "--author" => parsed.author = Some(value()?),
            "--filter" => parsed.filter_type = Some(value()?),
            other => return Err(format!("unrecognized argument: {other}")),
        }
        i += 1;
    }
    if parsed.source_dir.is_empty() { return Err("--source is required".into()); }
    if parsed.range_sha1.is_empty() { return Err("--range is required".into()); }
    Ok(parsed)
}

/// BUGFIX / NOISE / author filtering.
pub fn match_commit(c: &Commit, args: &Args) -> Result<bool, String> {
    if let Some(filter) = &args.filter_type {
        let first_line = c.body.trim().lines().next().unwrap_or("");
        let starts = |prefixes: &[&str]| first_line.split_whitespace()
            .any(|w| prefixes.iter().any(|p| w.to_lowercase().starts_with(p)));
        match filter.as_str() {
            "BUGFIX" => if !starts(&["fix", "bugfix", "bug-fix"]) { return Ok(false); },
            "NOISE" => if !starts(&["cleanup"]) { return Ok(false); },
            other => return Err(format!("Filter type {other:?} isn't known")),
        }
    }
    if let Some(author) = &args.author {
        if *author != c.author { return Ok(false); }
    }
    Ok(true)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyOutcome { Accept, Reject, Quit, Unknown }

pub fn key_outcome(ch: u8) -> KeyOutcome {
    match ch {
        0x03 | b'q' => KeyOutcome::Quit,
        b' ' => KeyOutcome::Accept,
        b'\r' => KeyOutcome::Reject,
        _ => KeyOutcome::Unknown,
    }
}

pub fn prompt(index: usize, total: usize, accept: usize, reject: usize) -> String {
    format!("Space={} Enter={} Ctrl+C or Q={} [{} of {}] (+{} | -{})",
        colorize("Accept", "green"), colorize("Skip", "red"),
        colorize("Quit", "white"), index + 1, total, accept, reject)
}

pub fn exit_message(accept: usize, reject: usize) -> String {
    format!("  Written {} ({}) {} ({})",
        colorize(ACCEPT_FILE, "green"), accept,
        colorize(REJECT_FILE, "red"), reject)
}

/// Interactive review as a state machine over supplied commits/keys
/// (oldest first). Returns the recorded actions.
pub fn review(commits: &[Commit], git_dir: &str, keys: &[u8]) -> Vec<Action> {
    let mut actions = Vec::new();
    let (mut accept, mut reject) = (0usize, 0usize);
    let mut key_iter = keys.iter();
    for (i, c) in commits.iter().enumerate() {
        actions.push(Action::ClearScreen);
        actions.push(Action::GitShow { git_dir: git_dir.to_string(), sha1: c.sha1.clone() });
        actions.push(Action::Print(print_commit(c)));
        loop {
            actions.push(Action::Print(prompt(i, commits.len(), accept, reject)));
            actions.push(Action::ReadKey);
            match key_iter.next().map(|k| key_outcome(*k)) {
                Some(KeyOutcome::Quit) | None => {
                    actions.push(Action::Print(exit_message(accept, reject)));
                    actions.push(Action::Print(format!("Goodbye! ({})", c.sha1)));
                    return actions;
                }
                Some(KeyOutcome::Accept) => {
                    accept += 1;
                    actions.push(Action::AppendFile {
                        path: ACCEPT_FILE.into(), contents: format!("{}\n", c.sha1) });
                    break;
                }
                Some(KeyOutcome::Reject) => {
                    reject += 1;
                    actions.push(Action::AppendFile {
                        path: REJECT_FILE.into(), contents: format!("{}\n", c.sha1) });
                    break;
                }
                Some(KeyOutcome::Unknown) => {
                    actions.push(Action::Print("Unknown input".into()));
                }
            }
        }
    }
    actions.push(Action::Print(exit_message(accept, reject)));
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    fn commit(body: &str) -> Commit {
        Commit { sha1: "abc".into(), author: "Ann".into(), date: "2026/01/01".into(),
                 body: body.into(), files_status: vec![] }
    }
    #[test] fn filters_and_keys() {
        let args = argparse_create(&["--source=/r".into(), "--range=a..b".into(),
                                     "--filter=BUGFIX".into()]).unwrap();
        assert!(match_commit(&commit("Fix T123: crash"), &args).unwrap());
        assert!(!match_commit(&commit("Add feature"), &args).unwrap());
        assert_eq!(key_outcome(b' '), KeyOutcome::Accept);
        assert_eq!(key_outcome(b'q'), KeyOutcome::Quit);
    }
}
