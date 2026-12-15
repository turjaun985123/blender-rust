//! Generate a personal weekly report (pull requests created/reviewed,
//! issues closed/confirmed, commits) from the Gitea activity feed.
//! Converted from upstream Blender `tools/triage/weekly_report.py`
//! (GPL-2.0-or-later). Gitea HTTP requests are caller-supplied
//! closures; no network or subprocess is executed here.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "tools/triage/weekly_report.py";
pub const ORIGINAL_LINES: u32 = 575;
pub const STATUS: &str =
    "written-partial: Gitea HTTP activity/issue/compare requests supplied by caller closures, terminal progress rendering reduced to text helper";

pub const USE_FEED_MAX_COMMIT_NUM_HACK: bool = true;
pub const USE_COMMIT_DEDUPLICATE: bool = true;

/// Progress line padded to terminal width (TTY variant); non-TTY
/// callers simply drop it, as the original did.
pub fn print_progress_text(text: &str, term_width: usize) -> String {
    if term_width > text.len() {
        format!("{text}{}\r", " ".repeat(term_width - text.len()))
    } else {
        format!("{text}\r")
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FeedCommit {
    pub sha1: String,
    pub message: String,
    pub author_name: String,
}

/// All commits of a push. The feed lists at most FEED_MAX_COMMIT_NUM
/// (5); when `len` shows commits were left out, the caller-supplied
/// compare lookup fetches the rest. Forks and missing compare URLs
/// keep the feed list.
pub fn push_commits_get<F>(
    repo_is_fork: bool,
    repo_full_name: &str,
    content_len: usize,
    compare_url: &str,
    commits: Vec<FeedCommit>,
    compare_lookup: F,
) -> Vec<FeedCommit>
where
    F: Fn(&str, &str) -> Vec<FeedCommit>,
{
    if content_len <= commits.len() {
        return commits;
    }
    if repo_is_fork {
        return commits;
    }
    let compare = compare_url
        .split_once("/compare/")
        .map(|(_, rest)| rest)
        .unwrap_or("");
    if compare.is_empty() {
        return commits;
    }
    let commits_all = compare_lookup(repo_full_name, compare);
    if commits_all.is_empty() {
        return commits;
    }
    commits_all
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub username: Option<String>,
    pub weeks_ago: i64,
    pub date: Option<(i32, u32, u32)>,
    pub hash_length: usize,
    pub verbose: bool,
}

impl Default for Args {
    fn default() -> Self {
        Args {
            username: None,
            weeks_ago: 1,
            date: None,
            hash_length: 10,
            verbose: false,
        }
    }
}

/// Parse an ISO date `YYYY-MM-DD` (original used fromisoformat).
pub fn str_as_isodate(value: &str) -> Result<(i32, u32, u32), String> {
    let date_part = value.split('T').next().unwrap_or(value);
    let mut parts = date_part.split('-');
    let y: i32 = parts.next().and_then(|p| p.parse().ok()).ok_or("bad year")?;
    let m: u32 = parts.next().and_then(|p| p.parse().ok()).ok_or("bad month")?;
    let d: u32 = parts.next().and_then(|p| p.parse().ok()).ok_or("bad day")?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return Err(format!("Must be a valid ISO date (YYYY-MM-DD): {value}"));
    }
    Ok((y, m, d))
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
            "--username" => args.username = Some(value(&mut i)?),
            "--weeks-ago" => {
                args.weeks_ago = value(&mut i)?.parse().map_err(|_| "weeks-ago must be int")?
            }
            "--date" => args.date = Some(str_as_isodate(&value(&mut i)?)?),
            "--hash-length" => {
                args.hash_length =
                    value(&mut i)?.parse().map_err(|_| "hash-length must be int")?
            }
            "-v" | "--verbose" => args.verbose = true,
            other => return Err(format!("unrecognized argument: {other}")),
        }
        i += 1;
    }
    Ok(args)
}

// --- civil date helpers (Howard Hinnant's algorithms) ---
pub fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as i64;
    let mp = if m > 2 { m - 3 } else { m + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era as i64 * 146097 + doe - 719468
}

pub fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    ((if m <= 2 { y + 1 } else { y }) as i32, m, d)
}

/// Monday=0 .. Sunday=6, like Python's `weekday()`.
pub fn weekday(y: i32, m: u32, d: u32) -> i64 {
    (days_from_civil(y, m, d) + 3).rem_euclid(7)
}

pub const MONTH_NAMES: &[&str] = &[
    "January", "February", "March", "April", "May", "June", "July", "August", "September",
    "October", "November", "December",
];

/// Week window for the report: returns (start date, heading) following
/// the original's "made at the last moment" adjustment.
pub fn week_window(today: (i32, u32, u32), weeks_ago: i64) -> ((i32, u32, u32), String) {
    let end_days = days_from_civil(today.0, today.1, today.2) - 7 * (weeks_ago - 1);
    let (ey, em, ed) = civil_from_days(end_days);
    let wd = weekday(ey, em, ed);
    let start_days = if wd < 2 {
        end_days - (7 + wd)
    } else {
        end_days - wd
    };
    let start = civil_from_days(start_days);
    let sunday = civil_from_days(start_days + 6);
    let start_str = format!("{} {}", MONTH_NAMES[(start.1 - 1) as usize], start.2);
    let end_str = if start.1 == sunday.1 {
        format!("{}", sunday.2)
    } else {
        format!("{} {}", MONTH_NAMES[(sunday.1 - 1) as usize], sunday.2)
    };
    (start, format!("## {start_str} - {end_str}\n"))
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Branch {
    pub repository_full_name: String,
    pub commits: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Repository {
    pub name: String,
    pub branches: BTreeMap<String, Branch>,
    /// (branch repo, branch name) -> PR title string
    pub prs: BTreeMap<(String, String), String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Activity {
    pub op_type: String,
    pub repo_full_name: String,
    pub repo_name: String,
    pub repo_is_fork: bool,
    pub parent_full_name: Option<String>,
    pub parent_default_branch: Option<String>,
    pub content: String,
    pub ref_name: String,
    // Parsed commit_repo content:
    pub content_len: usize,
    pub compare_url: String,
    pub commits: Vec<FeedCommit>,
}

#[derive(Debug, Default)]
pub struct Report {
    pub pulls_closed: BTreeSet<String>,
    pub pulls_commented: BTreeSet<String>,
    pub pulls_created: BTreeSet<String>,
    pub issues_closed: BTreeSet<String>,
    pub issues_commented: BTreeSet<String>,
    pub issues_created: BTreeSet<String>,
    pub pulls_reviewed: BTreeSet<String>,
    pub issues_confirmed: Vec<String>,
    pub issues_needing_user_info: Vec<String>,
    pub issues_needing_developer_info: Vec<String>,
    pub issues_fixed: Vec<String>,
    pub issues_duplicated: Vec<String>,
    pub issues_archived: Vec<String>,
    pub repositories: BTreeMap<String, Repository>,
}

/// Release branch pattern `^blender-v\d+\.\d+(\.\d+)?-release$`.
pub fn is_release_branch(branch: &str) -> bool {
    let Some(rest) = branch
        .strip_prefix("blender-v")
        .and_then(|s| s.strip_suffix("-release"))
    else {
        return false;
    };
    let parts: Vec<&str> = rest.split('.').collect();
    (parts.len() == 2 || parts.len() == 3)
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

/// Substitute `#123` with `repo#123` in a commit title.
pub fn qualify_issue_refs(title: &str, repo_fullname: &str) -> String {
    let chars: Vec<char> = title.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '#' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit() {
            out.push_str(repo_fullname);
            out.push('#');
            i += 1;
            while i < chars.len() && chars[i].is_ascii_digit() {
                out.push(chars[i]);
                i += 1;
            }
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

/// Aggregate one user's activities. `compare_lookup` fetches push
/// commits beyond the feed limit; `pr_lookup` finds a PR by
/// (target repo, base branch, "owner/repo:branch") -> (title, number).
pub fn aggregate_activities<C, P>(
    activities: &[Activity],
    user_full_name: &str,
    hash_length: usize,
    compare_lookup: C,
    pr_lookup: P,
) -> Report
where
    C: Fn(&str, &str) -> Vec<FeedCommit>,
    P: Fn(&str, &str, &str) -> Option<(String, u64)>,
{
    let mut report = Report::default();
    let mut commits_seen: HashSet<(String, String)> = HashSet::new();
    for activity in activities {
        let number = activity.content.split('|').next().unwrap_or("");
        match activity.op_type.as_str() {
            "close_issue" => {
                report
                    .issues_closed
                    .insert(format!("{}/issues/{number}", activity.repo_full_name));
            }
            "comment_issue" => {
                report
                    .issues_commented
                    .insert(format!("{}/issues/{number}", activity.repo_full_name));
            }
            "create_issue" => {
                report
                    .issues_created
                    .insert(format!("{}/issues/{number}", activity.repo_full_name));
            }
            "merge_pull_request" => {
                report
                    .pulls_closed
                    .insert(format!("{}/pulls/{number}", activity.repo_full_name));
            }
            "comment_pull" => {
                report
                    .pulls_commented
                    .insert(format!("{}/pulls/{number}", activity.repo_full_name));
            }
            "create_pull_request" => {
                report
                    .pulls_created
                    .insert(format!("{}/pulls/{number}", activity.repo_full_name));
            }
            "approve_pull_request" | "reject_pull_request" => {
                report
                    .pulls_reviewed
                    .insert(format!("{}/pulls/{number}", activity.repo_full_name));
            }
            "commit_repo" => {
                if activity.content.is_empty() || activity.repo_name == ".profile" {
                    continue;
                }
                let mut commits = activity.commits.clone();
                if USE_FEED_MAX_COMMIT_NUM_HACK {
                    commits = push_commits_get(
                        activity.repo_is_fork,
                        &activity.repo_full_name,
                        activity.content_len,
                        &activity.compare_url,
                        commits,
                        &compare_lookup,
                    );
                }
                for commit in commits {
                    if commit.author_name != user_full_name {
                        continue;
                    }
                    if USE_COMMIT_DEDUPLICATE {
                        let key = (activity.repo_full_name.clone(), commit.sha1.clone());
                        if !commits_seen.insert(key) {
                            continue;
                        }
                    }
                    let mut title = commit.message.split('\n').next().unwrap_or("").to_string();
                    if title.starts_with("Merge branch ") {
                        continue;
                    }
                    let hash_value = if hash_length > 0 {
                        commit.sha1.chars().take(hash_length).collect::<String>()
                    } else {
                        commit.sha1.clone()
                    };
                    let branch_name = activity
                        .ref_name
                        .strip_prefix("refs/heads/")
                        .unwrap_or(&activity.ref_name)
                        .to_string();
                    let target_repo_fullname = activity
                        .parent_full_name
                        .clone()
                        .unwrap_or_else(|| activity.repo_full_name.clone());
                    title = qualify_issue_refs(&title, &target_repo_fullname);

                    let target_repo = report
                        .repositories
                        .entry(target_repo_fullname.clone())
                        .or_insert_with(|| Repository {
                            name: target_repo_fullname.clone(),
                            ..Default::default()
                        });
                    let mut pr: Option<(String, u64)> = None;
                    if !target_repo.branches.contains_key(&branch_name) {
                        target_repo.branches.insert(
                            branch_name.clone(),
                            Branch {
                                repository_full_name: activity.repo_full_name.clone(),
                                commits: Vec::new(),
                            },
                        );
                        if !is_release_branch(&branch_name) {
                            if let Some(default_branch) = &activity.parent_default_branch {
                                pr = pr_lookup(
                                    &target_repo_fullname,
                                    default_branch,
                                    &format!("{}:{branch_name}", activity.repo_full_name),
                                );
                            }
                        }
                    }
                    if let Some((pr_title, pr_id)) = pr {
                        target_repo.prs.insert(
                            (activity.repo_full_name.clone(), branch_name.clone()),
                            format!("{pr_title} ({target_repo_fullname}!{pr_id})"),
                        );
                    }
                    if let Some(branch) = target_repo.branches.get_mut(&branch_name) {
                        branch.commits.push(format!(
                            "{title} ({}@{hash_value})",
                            activity.repo_full_name
                        ));
                    }
                }
            }
            _ => {}
        }
    }
    report
}

/// Classify commented/closed issues from their timeline events.
/// `events_for` returns (event_type, label_name) pairs already filtered
/// by user/date; `pull_author` resolves a pull's author login.
pub fn classify_issues<E, A>(
    report: &mut Report,
    username: &str,
    commented_events: E,
    closed_events: E,
    pull_commented: &dyn Fn(&str) -> bool,
    pull_author: A,
) where
    E: Fn(&str) -> Vec<(String, String)>,
    A: Fn(&str) -> String,
{
    for issue in report.issues_commented.clone() {
        for (_event_type, label_name) in commented_events(&issue) {
            match label_name.as_str() {
                "Status/Confirmed" => report.issues_confirmed.push(issue.clone()),
                "Status/Needs Information from User" => {
                    report.issues_needing_user_info.push(issue.clone())
                }
                "Status/Needs Info from Developers" => {
                    report.issues_needing_developer_info.push(issue.clone())
                }
                _ => {}
            }
        }
    }
    for issue in report.issues_closed.clone() {
        for (event_type, _label) in closed_events(&issue) {
            match event_type.as_str() {
                "commit_ref" => report.issues_fixed.push(issue.clone()),
                "label" => report.issues_duplicated.push(issue.clone()),
                _ => report.issues_archived.push(issue.clone()),
            }
        }
    }
    for pull in report.pulls_commented.clone() {
        if pull_commented(&pull.replace("pulls", "issues"))
            && pull_author(&pull) != username
        {
            report.pulls_reviewed.insert(pull);
        }
    }
}

pub const NICE_REPO_NAMES: &[(&str, &str)] = &[
    ("blender/blender-developer-docs", "Developer Documentation"),
    ("blender/blender-manual", "Blender Manual"),
];

fn print_pulls(pulls: &BTreeSet<String>, titles: &HashMap<String, String>, out: &mut String) {
    let mut display: Vec<(String, String)> = pulls
        .iter()
        .map(|pull| {
            let parts: Vec<&str> = pull.split('/').collect();
            let formatted = if parts.len() == 4 {
                format!("{}/{}!{}", parts[0], parts[1], parts[3])
            } else {
                pull.clone()
            };
            (titles.get(pull).cloned().unwrap_or_default(), formatted)
        })
        .collect();
    display.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    for (title, formatted) in display {
        out.push_str(&format!("* {title} ({formatted})\n"));
    }
}

fn print_repo(repo: &Repository, indent_level: usize, out: &mut String) {
    let indent = "  ".repeat(indent_level);
    if let Some(main_branch) = repo.branches.get("main") {
        for commit in &main_branch.commits {
            out.push_str(&format!("{indent}* {commit}\n"));
        }
    }
    for (branch_name, branch) in &repo.branches {
        if branch_name == "main" {
            continue;
        }
        match repo
            .prs
            .get(&(branch.repository_full_name.clone(), branch_name.clone()))
        {
            Some(pr) => out.push_str(&format!("{indent}* {pr}\n")),
            None => out.push_str(&format!(
                "{indent}* {}:{branch_name}\n",
                branch.repository_full_name
            )),
        }
        for commit in &branch.commits {
            out.push_str(&format!("  {indent}* {commit}\n"));
        }
    }
}

/// Render the report body (triaging stats, review, created PRs,
/// commits; optional debug links).
pub fn render_report(
    report: &Report,
    pull_titles: &HashMap<String, String>,
    verbose: bool,
    start_iso: &str,
    end_iso: &str,
) -> String {
    let mut out = String::new();
    let issues_involved: BTreeSet<&String> = report
        .issues_closed
        .iter()
        .chain(report.issues_commented.iter())
        .chain(report.issues_created.iter())
        .collect();
    out.push_str(&format!("**Involved in {} reports:**\n", issues_involved.len()));
    out.push_str(&format!("* Confirmed: {}\n", report.issues_confirmed.len()));
    out.push_str(&format!("* Closed as Resolved: {}\n", report.issues_fixed.len()));
    out.push_str(&format!("* Closed as Archived: {}\n", report.issues_archived.len()));
    out.push_str(&format!("* Closed as Duplicate: {}\n", report.issues_duplicated.len()));
    out.push_str(&format!("* Needs Info from User: {}\n", report.issues_needing_user_info.len()));
    out.push_str(&format!(
        "* Needs Info from Developers: {}\n",
        report.issues_needing_developer_info.len()
    ));
    out.push_str(&format!(
        "* Actions total: {}\n\n",
        report.issues_closed.len() + report.issues_commented.len() + report.issues_created.len()
    ));

    out.push_str(&format!("**Review: {}**\n", report.pulls_reviewed.len()));
    print_pulls(&report.pulls_reviewed, pull_titles, &mut out);
    out.push('\n');
    out.push_str(&format!("**Created Pull Requests: {}**\n", report.pulls_created.len()));
    print_pulls(&report.pulls_created, pull_titles, &mut out);
    out.push('\n');

    out.push_str("**Commits:**\n");
    if let Some(blender_repo) = report.repositories.get("blender/blender") {
        print_repo(blender_repo, 0, &mut out);
    }
    for repo in report.repositories.values() {
        if repo.name == "blender/blender" {
            continue;
        }
        let nice = NICE_REPO_NAMES
            .iter()
            .find(|(name, _)| *name == repo.name)
            .map(|(_, nice)| *nice)
            .unwrap_or(&repo.name);
        out.push_str(&format!("* {nice}:\n"));
        print_repo(repo, 1, &mut out);
    }

    if verbose {
        out.push_str("Debug:\n");
        out.push_str(&format!("Activities from {start_iso} to {end_iso}:\n\n"));
        let sections: [(&str, Vec<&String>); 8] = [
            ("Pull Requests Created:", report.pulls_created.iter().collect()),
            ("Pull Requests Reviewed:", report.pulls_reviewed.iter().collect()),
            ("Issues Confirmed:", report.issues_confirmed.iter().collect()),
            ("Issues Closed as Resolved:", report.issues_fixed.iter().collect()),
            ("Issues Closed as Archived:", report.issues_closed.iter().collect()),
            ("Issues Closed as Duplicate:", report.issues_duplicated.iter().collect()),
            ("Issues Needing Info from User:", report.issues_needing_user_info.iter().collect()),
            (
                "Issues Needing Info from Developers:",
                report.issues_needing_developer_info.iter().collect(),
            ),
        ];
        for (title, items) in sections {
            out.push_str(title);
            out.push('\n');
            for fullname in items {
                out.push_str(&format!("https://projects.blender.org/{fullname}\n"));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_week() {
        assert_eq!(weekday(2026, 12, 15), 1); // Tuesday
        assert_eq!(civil_from_days(days_from_civil(2024, 2, 29)), (2024, 2, 29));
        let (start, heading) = week_window((2026, 12, 16), 1);
        assert_eq!(weekday(start.0, start.1, start.2), 0);
        assert!(heading.starts_with("## "));
    }

    #[test]
    fn aggregate_commits_dedupes_and_qualifies() {
        let commit = FeedCommit {
            sha1: "0123456789abcdef".into(),
            message: "Fix #42 crash\n\nbody".into(),
            author_name: "Dev".into(),
        };
        let activity = Activity {
            op_type: "commit_repo".into(),
            repo_full_name: "blender/blender".into(),
            repo_name: "blender".into(),
            content: "{}".into(),
            ref_name: "refs/heads/main".into(),
            content_len: 1,
            commits: vec![commit.clone(), commit],
            ..Default::default()
        };
        let report = aggregate_activities(&[activity], "Dev", 10, |_, _| vec![], |_, _, _| None);
        let repo = &report.repositories["blender/blender"];
        assert_eq!(
            repo.branches["main"].commits,
            vec!["Fix blender/blender#42 crash (blender/blender@0123456789)".to_string()]
        );
    }

    #[test]
    fn release_branch_pattern() {
        assert!(is_release_branch("blender-v4.2-release"));
        assert!(is_release_branch("blender-v4.2.1-release"));
        assert!(!is_release_branch("blender-v4-release"));
        assert!(!is_release_branch("main"));
    }
}
