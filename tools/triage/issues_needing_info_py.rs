//! Print URLs of open issues labelled "Status/Needs Information from
//! User" that the given user last touched more than 7 days ago.
//! Converted from upstream Blender `tools/triage/issues_needing_info.py`
//! (GPL-2.0-or-later). Gitea requests are caller-supplied closures;
//! no HTTP or subprocess is executed here.

pub const ORIGINAL_PATH: &str = "tools/triage/issues_needing_info.py";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str =
    "written-partial: Gitea HTTP search/timeline requests and git username subprocess supplied by caller, not executed";

pub const NEEDS_INFO_LABEL: &str = "Status/Needs Information from User";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueRef {
    pub repository_full_name: String,
    pub number: u64,
    pub html_url: String,
}

impl IssueRef {
    pub fn fullname(&self) -> String {
        format!("{}/issues/{}", self.repository_full_name, self.number)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Args {
    pub username: Option<String>,
}

/// Parse `--username NAME` (original: argparse, optional).
pub fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut args = Args::default();
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--username" => {
                i += 1;
                args.username = Some(argv.get(i).cloned().ok_or("--username needs a value")?);
            }
            other if other.starts_with("--username=") => {
                args.username = Some(other["--username=".len()..].to_string());
            }
            other => return Err(format!("unrecognized argument: {other}")),
        }
        i += 1;
    }
    Ok(args)
}

/// Query parameters for the issue search the original performed:
/// type=issues, state=open, before=<before>, labels=<label>.
pub fn search_params(before: &str) -> Vec<(&'static str, String)> {
    vec![
        ("type", "issues".to_string()),
        ("state", "open".to_string()),
        ("before", before.to_string()),
        ("labels", NEEDS_INFO_LABEL.to_string()),
    ]
}

/// Core logic: given the searched issues and a timeline-event lookup
/// (fullname, username, label) -> whether any matching event exists,
/// return the URLs to print, in order.
pub fn needing_info_urls<F>(issues: &[IssueRef], username: &str, has_events: F) -> Vec<String>
where
    F: Fn(&str, &str, &str) -> bool,
{
    let mut urls = Vec::new();
    for issue in issues {
        if has_events(&issue.fullname(), username, NEEDS_INFO_LABEL) {
            urls.push(issue.html_url.clone());
        }
    }
    urls
}

/// Render the full report text (header, URLs, "concluded").
pub fn render_report<F>(username: &str, before: &str, issues: &[IssueRef], has_events: F) -> String
where
    F: Fn(&str, &str, &str) -> bool,
{
    let mut out = format!("Needs information from user before {before}:\n");
    for url in needing_info_urls(issues, username, has_events) {
        out.push_str(&url);
        out.push('\n');
    }
    out.push_str("concluded\n");
    out
}

/// Resolve the username: explicit argument, else the caller-detected
/// git username; `None` aborts silently, as in the original.
pub fn resolve_username(args: &Args, git_detected: Option<String>) -> Option<String> {
    match &args.username {
        Some(u) if !u.is_empty() => Some(u.clone()),
        _ => git_detected.filter(|u| !u.is_empty()),
    }
}

/// Days subtracted from "now" to form the `before` bound.
pub const BEFORE_DAYS_AGO: i64 = 7;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_by_events() {
        let issues = vec![
            IssueRef {
                repository_full_name: "blender/blender".into(),
                number: 1,
                html_url: "https://x/1".into(),
            },
            IssueRef {
                repository_full_name: "blender/blender".into(),
                number: 2,
                html_url: "https://x/2".into(),
            },
        ];
        let report = render_report("mano-wii", "2026-01-01T00:00:00Z", &issues, |full, user, label| {
            assert_eq!(user, "mano-wii");
            assert_eq!(label, NEEDS_INFO_LABEL);
            full.ends_with("/1")
        });
        assert!(report.contains("https://x/1"));
        assert!(!report.contains("https://x/2"));
        assert!(report.ends_with("concluded\n"));
    }

    #[test]
    fn args_and_username() {
        let args = parse_args(&["--username".into(), "u".into()]).unwrap();
        assert_eq!(resolve_username(&args, None).as_deref(), Some("u"));
        assert_eq!(resolve_username(&Args::default(), None), None);
    }
}
