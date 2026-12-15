//! Find `Fix #NUMBER` commits between two dates, resolve which module
//! each fixed issue belongs to, and report counts per module.
//! Converted from upstream Blender `tools/triage/bug_fixes_per_module.py`
//! (GPL-2.0-or-later). Git subprocess and Gitea HTTP effects are
//! recorded as actions / supplied by caller closures, not executed.

use std::collections::BTreeMap;

pub const ORIGINAL_PATH: &str = "tools/triage/bug_fixes_per_module.py";
pub const ORIGINAL_LINES: u32 = 286;
pub const STATUS: &str =
    "written-partial: git log/show subprocesses and Gitea HTTP lookups recorded as actions/caller closures, multiprocessing pool not reproduced";

pub const UNKNOWN_MODULE: &str = "UNKNOWN_MODULE";
pub const BASE_API_URL: &str = "https://projects.blender.org/api/v1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitInfo {
    pub hash: String,
    pub fixed_reports: Vec<String>,
    pub module: String,
}

/// All `#NUMBER` references in a commit message (original regex
/// `#(\d+)\b`). Revert commits fix nothing.
pub fn fixed_reports_from_message(message: &str) -> Vec<String> {
    if message.to_lowercase().contains("revert") {
        return Vec::new();
    }
    let bytes: Vec<char> = message.chars().collect();
    let mut reports = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '#' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit() {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && bytes[end].is_ascii_digit() {
                end += 1;
            }
            // \b after digits: next char must not be a word character.
            if end >= bytes.len() || !(bytes[end].is_alphanumeric() || bytes[end] == '_') {
                reports.push(bytes[start..end].iter().collect());
            }
            i = end;
        } else {
            i += 1;
        }
    }
    reports
}

impl CommitInfo {
    /// `commit_line` is `COMMIT_HASH Title of commit`; `full_message`
    /// is the output of the recorded `git show` action below.
    pub fn new(commit_line: &str, full_message: &str) -> Self {
        let hash = commit_line
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_string();
        CommitInfo {
            hash,
            fixed_reports: fixed_reports_from_message(full_message),
            module: UNKNOWN_MODULE.to_string(),
        }
    }

    pub fn show_message_action(&self) -> Vec<String> {
        vec![
            "git".into(),
            "show".into(),
            "-s".into(),
            "--format=%B".into(),
            self.hash.clone(),
        ]
    }

    /// Module from issue labels: first label whose name contains
    /// "module" (case-insensitive), name after the first `/` joined
    /// with spaces (`Module/NAME` -> `NAME`).
    pub fn get_module(labels: &[String]) -> String {
        for label in labels {
            if label.to_lowercase().contains("module") {
                return label
                    .split('/')
                    .skip(1)
                    .collect::<Vec<_>>()
                    .join(" ");
            }
        }
        UNKNOWN_MODULE.to_string()
    }

    /// Classify via caller-supplied issue lookup returning
    /// `(html_url, label_names)`, or `None` for a deleted report.
    /// Pull requests are skipped. Returns whether the commit sorted.
    pub fn classify<F>(&mut self, lookup: F) -> bool
    where
        F: Fn(&str) -> Option<(String, Vec<String>)>,
    {
        let mut sorted = false;
        for report_number in self.fixed_reports.clone() {
            let Some((html_url, labels)) = lookup(&report_number) else {
                continue;
            };
            if html_url.contains("pull") {
                continue;
            }
            sorted = true;
            let module = Self::get_module(&labels);
            if module != UNKNOWN_MODULE {
                self.module = module;
                break;
            }
        }
        sorted
    }

    pub fn issue_url(report_number: &str) -> String {
        format!("{BASE_API_URL}/repos/blender/blender/issues/{report_number}")
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Args {
    pub start: String,
    pub end: String,
    pub jobs: i64,
}

pub fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut args = Args::default();
    let mut i = 0;
    while i < argv.len() {
        let (flag, inline) = match argv[i].split_once('=') {
            Some((f, v)) => (f.to_string(), Some(v.to_string())),
            None => (argv[i].clone(), None),
        };
        let mut value = |i: &mut usize| -> Result<String, String> {
            if let Some(v) = &inline {
                return Ok(v.clone());
            }
            *i += 1;
            argv.get(*i).cloned().ok_or_else(|| format!("{flag} needs a value"))
        };
        match flag.as_str() {
            "-s" | "--start" => args.start = value(&mut i)?,
            "-e" | "--end" => args.end = value(&mut i)?,
            "-j" | "--jobs" => {
                args.jobs = value(&mut i)?.parse().map_err(|_| "jobs must be an int")?
            }
            other => return Err(format!("unrecognized argument: {other}")),
        }
        i += 1;
    }
    if args.start.is_empty() || args.end.is_empty() {
        return Err("-s/--start and -e/--end are required".to_string());
    }
    Ok(args)
}

/// Date validation: non-empty, exactly three `-`-separated sections.
/// Returns the error lines the original printed, if invalid.
pub fn valid_date(date_string: &str) -> Result<(), Vec<String>> {
    if date_string.is_empty() {
        return Err(vec!["Date is missing".into(), date_string.into()]);
    }
    if date_string.split('-').count() != 3 {
        return Err(vec![
            "Date has too many or too few sections. It should be in the format YYYY-MM-DD".into(),
            date_string.into(),
        ]);
    }
    Ok(())
}

pub fn validate_arguments(args: &Args) -> bool {
    valid_date(&args.start).is_ok() && valid_date(&args.end).is_ok()
}

/// The git log command that lists fix commits (recorded action).
pub fn get_fix_commits_action(start_date: &str, end_date: &str) -> Vec<String> {
    vec![
        "git".into(),
        "--no-pager".into(),
        "log".into(),
        "--oneline".into(),
        "--no-abbrev-commit".into(),
        format!("--since={start_date}"),
        format!("--until={end_date}"),
        "-i".into(),
        "-P".into(),
        "--grep".into(),
        r"Fix.*#+\d+".into(),
    ]
}

/// Keep only commits that reference at least one fixed report.
pub fn setup_commit_info(commit_line: &str, full_message: &str) -> Option<CommitInfo> {
    let info = CommitInfo::new(commit_line, full_message);
    if info.fixed_reports.is_empty() {
        None
    } else {
        Some(info)
    }
}

/// Estimated minutes remaining, as in the progress line.
pub fn eta_minutes(elapsed_secs: f64, done: usize, total: usize) -> f64 {
    if done == 0 {
        return 0.0;
    }
    ((elapsed_secs / done as f64) * (total - done) as f64) / 60.0
}

/// Render the per-module summary (modules sorted, unknown last with
/// commit URLs), exactly as `print_info` printed it.
pub fn print_info(commits: &[CommitInfo], start_date: &str, end_date: &str) -> String {
    let mut out = format!(
        "Between {start_date} and {end_date}, there were a total of {} Fix #NUMBER commits.\nThese are the numbers per module:\n\n",
        commits.len()
    );
    let mut by_module: BTreeMap<&str, Vec<&CommitInfo>> = BTreeMap::new();
    for commit in commits {
        by_module.entry(&commit.module).or_default().push(commit);
    }
    for (module, list) in &by_module {
        if *module == UNKNOWN_MODULE {
            continue;
        }
        out.push_str(&format!("{module}: {}\n", list.len()));
    }
    if let Some(unknown) = by_module.get(UNKNOWN_MODULE) {
        out.push_str(&format!("\nUnknown: {}\n", unknown.len()));
        out.push_str("Here is a list of the commits with unknown modules.\n");
        out.push_str(
            "Go through each of the commit messages, find the bug reports they fixed, then update the module label.\n",
        );
        for commit in unknown {
            out.push_str(&format!(
                "https://projects.blender.org/blender/blender/commit/{}\n",
                commit.hash
            ));
        }
    }
    out
}

/// Effective job count: CPU count when `--jobs` < 1.
pub fn effective_jobs(requested: i64, cpu_count: usize) -> usize {
    if requested < 1 {
        cpu_count
    } else {
        requested as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_and_revert() {
        assert_eq!(fixed_reports_from_message("Fix #123 and #45."), vec!["123", "45"]);
        assert!(fixed_reports_from_message("Revert \"Fix #123\"").is_empty());
        assert!(fixed_reports_from_message("see #12a").is_empty());
    }

    #[test]
    fn classify_skips_pulls() {
        let mut info = CommitInfo::new("abc123 Fix things", "Fix #1 #2");
        let sorted = info.classify(|n| match n {
            "1" => Some(("https://x/pull/1".into(), vec!["Module/Core".into()])),
            _ => Some(("https://x/issues/2".into(), vec!["Module/Nodes & Physics".into()])),
        });
        assert!(sorted);
        assert_eq!(info.module, "Nodes & Physics");
    }

    #[test]
    fn summary_unknown_last() {
        let mut a = CommitInfo::new("aaa Fix", "Fix #1");
        a.module = "Core".into();
        let b = CommitInfo::new("bbb Fix", "Fix #2");
        let text = print_info(&[a, b], "2026-01-01", "2026-02-01");
        assert!(text.contains("Core: 1"));
        assert!(text.contains("Unknown: 1"));
        assert!(text.contains("/commit/bbb"));
    }
}
