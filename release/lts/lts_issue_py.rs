//! Rust conversion of upstream Blender tool `release/lts/lts_issue.py`.
//!
//! Extracts LTS release-note lines from a tracker issue description
//! and formats them as text, Steam BBCode, Markdown or HTML. The
//! `requests` HTTP calls are recorded as [`Action`] values; parsing
//! and formatting run over caller-supplied response bodies/titles.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "release/lts/lts_issue.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 174;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: requests HTTP GETs and printing recorded as actions, titles supplied by caller";

pub const BASE_URL: &str = "https://projects.blender.org";
pub const API_BASE_URL: &str = "https://projects.blender.org/api/v1/repos";

/// One line of the release log table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseLogLine {
    /// The original line used to create this log line.
    pub line: String,
    pub issue_id: Option<String>,
    pub issue_repo: Option<String>,
    pub commit_id: Option<String>,
    pub commit_repo: Option<String>,
    /// `#<issue_id>` for issues, bare commit id otherwise.
    pub reference: String,
    pub url: String,
    /// Filled in by the caller from the backend; empty at construction.
    pub title: String,
}

impl ReleaseLogLine {
    /// Parse a `|`-separated table row. Column 1 holds the issue
    /// reference (`#123` or `owner/repo#123`); when that column is
    /// missing, column 3 holds the commit reference (`[hash]`,
    /// `[owner/repo@hash]`, optionally followed by `, ...`).
    pub fn new(line: &str) -> Self {
        let items: Vec<&str> = line.split('|').collect();
        let mut parsed = Self {
            line: line.to_string(),
            issue_id: None,
            issue_repo: None,
            commit_id: None,
            commit_repo: None,
            reference: String::new(),
            url: String::new(),
            title: String::new(),
        };
        // Upstream tries the issue column and falls back to the commit
        // column on IndexError (missing column or missing '#').
        let issue_tokens: Option<Vec<&str>> = items
            .get(1)
            .map(|col| col.trim().split('#').collect())
            .filter(|tokens: &Vec<&str>| tokens.len() > 1);
        if let Some(tokens) = issue_tokens {
            let repo = if tokens[0].is_empty() { "blender/blender" } else { tokens[0] };
            parsed.issue_repo = Some(repo.to_string());
            parsed.issue_id = Some(tokens[1].to_string());
            parsed.reference = format!("#{}", tokens[1]);
            parsed.url = format!("{BASE_URL}/{repo}/issues/{}", tokens[1]);
        } else {
            let commit_col = items.get(3).copied().unwrap_or("");
            let commit_string = commit_col
                .trim()
                .split(',')
                .next()
                .unwrap_or("")
                .split(']')
                .next()
                .unwrap_or("")
                .replace('[', "");
            let (repo, commit_id) = match commit_string.split_once('@') {
                Some((repo, id)) => (repo.to_string(), id.to_string()),
                None => ("blender/blender".to_string(), commit_string),
            };
            parsed.url = format!("{BASE_URL}/{repo}/commit/{commit_id}");
            parsed.reference = commit_id.clone();
            parsed.commit_repo = Some(repo);
            parsed.commit_id = Some(commit_id);
        }
        parsed
    }

    fn format_as_html(&self) -> String {
        format!("  <li>{} [<a href=\"{}\">{}</a>]</li>", self.title, self.url, self.reference)
    }

    fn format_as_text(&self) -> String {
        format!("* {} [{}]", self.title, self.reference)
    }

    fn format_as_steam(&self) -> String {
        format!("* {} ([url={}]{}[/url])", self.title, self.url, self.reference)
    }

    fn format_as_markdown(&self) -> String {
        if let (Some(repo), Some(id)) = (&self.issue_repo, &self.issue_id) {
            format!("* {} ({repo}#{id})", self.title)
        } else {
            format!(
                "* {} ({}@{})",
                self.title,
                self.commit_repo.as_deref().unwrap_or(""),
                self.commit_id.as_deref().unwrap_or("")
            )
        }
    }

    /// Format this line; `format` is `html`, `steam`, `markdown`,
    /// anything else falls back to text (as upstream).
    pub fn format(&self, format: &str) -> String {
        match format {
            "html" => self.format_as_html(),
            "steam" => self.format_as_steam(),
            "markdown" => self.format_as_markdown(),
            _ => self.format_as_text(),
        }
    }

    /// API URL the title is fetched from, if this line has a target.
    pub fn title_url(&self) -> Option<String> {
        if let (Some(repo), Some(id)) = (&self.issue_repo, &self.issue_id) {
            Some(format!("{API_BASE_URL}/{repo}/issues/{id}"))
        } else if let (Some(repo), Some(id)) = (&self.commit_repo, &self.commit_id) {
            Some(format!("{API_BASE_URL}/{repo}/git/commits/{id}"))
        } else {
            None
        }
    }
}

pub fn format_title(title: &str) -> String {
    let title = title.trim();
    if title.ends_with('.') {
        title.to_string()
    } else {
        format!("{title}.")
    }
}

/// Effects the original performs, recorded for a caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// `requests.get(url, headers={'accept': 'application/json'})`.
    HttpGetJson { url: String },
    Print(String),
}

/// Select the log lines for `version` from an issue `description`:
/// rows after the `## Blender <version>` heading, up to the next
/// `## Blender` heading, skipping blank lines, the table header and
/// the separator row. Returns `None` if the heading is absent
/// (upstream raises `ValueError` from `list.index`).
pub fn release_log_lines(description: &str, version: &str) -> Option<Vec<ReleaseLogLine>> {
    let lines: Vec<&str> = description.split('\n').collect();
    let heading = format!("## Blender {version}");
    let start = lines.iter().position(|l| *l == heading)?;
    let mut result = Vec::new();
    for line in &lines[start + 1..] {
        if line.trim().is_empty() {
            continue;
        }
        if line.starts_with("| **Report**") {
            continue;
        }
        if line.starts_with("## Blender") {
            break;
        }
        if line.contains("| -- |") {
            continue;
        }
        result.push(ReleaseLogLine::new(line));
    }
    Some(result)
}

/// Plan `extract_release_notes`: the description fetch, then one
/// title fetch per line. Titles themselves are applied with
/// [`apply_title`], mirroring the per-line response handling
/// (non-200 raises `ValueError` upstream).
pub fn extract_release_notes_plan(version: &str, issue: &str, description: &str)
    -> Result<(Vec<ReleaseLogLine>, Vec<Action>), String>
{
    let mut actions = vec![Action::HttpGetJson {
        url: format!("{API_BASE_URL}/blender/blender/issues/{}", &issue[1.min(issue.len())..]),
    }];
    let lines = release_log_lines(description, version)
        .ok_or_else(|| format!("no '## Blender {version}' section in issue {issue}"))?;
    for line in &lines {
        if let Some(url) = line.title_url() {
            actions.push(Action::HttpGetJson { url });
        }
    }
    Ok((lines, actions))
}

/// Apply a fetched title (issue title, or first line of a commit
/// message) to a log line, with upstream `format_title` handling.
pub fn apply_title(line: &mut ReleaseLogLine, fetched: &str, status_code: u16)
    -> Result<(), String>
{
    if status_code != 200 {
        return Err(if line.issue_id.is_some() {
            format!("Issue not found: {}", line.issue_id.as_deref().unwrap_or(""))
        } else {
            format!("Commit not found: {}", line.commit_id.as_deref().unwrap_or(""))
        });
    }
    let title = if line.issue_id.is_some() {
        fetched
    } else {
        fetched.split('\n').next().unwrap_or("")
    };
    line.title = format_title(title);
    Ok(())
}

/// Plan `print_notes` over already-titled lines.
pub fn print_notes(lines: &[ReleaseLogLine], format: &str) -> Vec<Action> {
    let mut actions = Vec::new();
    match format {
        "html" => actions.push(Action::Print("<ul>".into())),
        "steam" => actions.push(Action::Print("[ul]".into())),
        _ => {}
    }
    for line in lines {
        actions.push(Action::Print(line.format(format)));
    }
    match format {
        "html" => actions.push(Action::Print("</ul>".into())),
        "steam" => actions.push(Action::Print("[/ul]".into())),
        _ => {}
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issue_and_commit_rows() {
        let line = ReleaseLogLine::new("| Fix thing | #12345 | x | [abc] |");
        assert_eq!(line.issue_id.as_deref(), Some("12345"));
        assert_eq!(line.issue_repo.as_deref(), Some("blender/blender"));
        assert_eq!(line.reference, "#12345");
        assert_eq!(line.url, "https://projects.blender.org/blender/blender/issues/12345");

        let line = ReleaseLogLine::new("| Fix | other/repo#7 | x | y |");
        assert_eq!(line.issue_repo.as_deref(), Some("other/repo"));

        // No '#' in column 1: upstream IndexError path uses column 3.
        let line = ReleaseLogLine::new("| Fix | - | x | [deadbeef, more] |");
        assert_eq!(line.commit_id.as_deref(), Some("deadbeef"));
        assert_eq!(line.url, "https://projects.blender.org/blender/blender/commit/deadbeef");

        let line = ReleaseLogLine::new("| Fix | - | x | [other/repo@cafe] |");
        assert_eq!(line.commit_repo.as_deref(), Some("other/repo"));
        assert_eq!(line.commit_id.as_deref(), Some("cafe"));
    }

    #[test]
    fn formats() {
        let mut line = ReleaseLogLine::new("| Fix | #9 | x | y |");
        apply_title(&mut line, "Crash on startup", 200).unwrap();
        assert_eq!(line.title, "Crash on startup.");
        assert_eq!(line.format("text"), "* Crash on startup. [#9]");
        assert_eq!(line.format("markdown"), "* Crash on startup. (blender/blender#9)");
        assert!(line.format("html").contains("<li>Crash on startup. [<a href="));
        assert!(line.format("steam").contains("([url=https://"));
        assert_eq!(line.format("bogus"), line.format("text"));
        assert!(apply_title(&mut line, "x", 404).is_err());
    }

    #[test]
    fn section_selection() {
        let desc = "intro\n## Blender 4.2.1\n| **Report** | #1 |\n| -- | -- |\n\
                    | A | #10 | x | y |\n\n| B | #11 | x | y |\n## Blender 4.2.0\n| C | #12 | x | y |";
        let lines = release_log_lines(desc, "4.2.1").unwrap();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[1].issue_id.as_deref(), Some("11"));
        assert!(release_log_lines(desc, "9.9.9").is_none());
    }
}
