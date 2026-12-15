//! Rust conversion of upstream Blender tool `release/lts/create_release_notes.py`.
//!
//! Generates release notes and download URLs to copy-paste into the
//! CMS of www.blender.org and stores. Argument parsing is modelled
//! directly; the calls into `lts_download`/`lts_issue` and printing
//! are recorded as [`Action`] values for a caller to perform.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "release/lts/create_release_notes.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 68;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: lts_download/lts_issue calls and printing recorded as actions, not executed";

/// Default backport/notes issue per LTS series, in upstream order:
/// `(version prefix, issue)`.
pub const ISSUE_BY_VERSION_PREFIX: &[(&str, &str)] = &[
    ("2.83.", "#77348"),
    ("2.93.", "#88449"),
    ("3.3.", "#100749"),
    ("3.6.", "#109399"),
    ("4.2.", "#124452"),
    ("4.5.", "#141871"),
    ("5.2.", "#161229"),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    /// `--version` (required): `{major}.{minor}.{patch}`, e.g. `3.3.2`.
    pub version: String,
    /// `--issue`: task containing the release notes, e.g. `#77348`.
    pub issue: Option<String>,
    /// `--format`: `text`, `steam`, `markdown` or `html` (default `text`).
    pub format: String,
}

impl Args {
    pub fn new(version: &str) -> Self {
        Self { version: version.into(), issue: None, format: "text".into() }
    }
}

/// Effects the original performs, recorded for a caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// `lts_download.print_urls(version=...)` (html format only).
    PrintUrls { version: String },
    Print(String),
    /// `lts_issue.print_notes(version=..., format=..., issue=...)`.
    PrintNotes { version: String, format: String, issue: String },
}

/// Resolve the issue for a version: the explicit `--issue` if given,
/// otherwise the table entry for its series.
pub fn determine_issue(version: &str, issue: Option<&str>) -> Result<String, String> {
    if let Some(issue) = issue.filter(|i| !i.is_empty()) {
        return Ok(issue.to_string());
    }
    for (prefix, default_issue) in ISSUE_BY_VERSION_PREFIX {
        if version.starts_with(prefix) {
            return Ok((*default_issue).to_string());
        }
    }
    Err("Specify --issue or update script to include issue number for this version".into())
}

pub fn main(args: &Args) -> Result<Vec<Action>, String> {
    let issue = determine_issue(&args.version, args.issue.as_deref())?;
    let mut actions = Vec::new();
    if args.format == "html" {
        actions.push(Action::PrintUrls { version: args.version.clone() });
        actions.push(Action::Print(String::new()));
    }
    actions.push(Action::PrintNotes {
        version: args.version.clone(),
        format: args.format.clone(),
        issue,
    });
    Ok(actions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issue_table_and_override() {
        assert_eq!(determine_issue("2.83.20", None).unwrap(), "#77348");
        assert_eq!(determine_issue("3.6.5", None).unwrap(), "#109399");
        assert_eq!(determine_issue("5.2.0", None).unwrap(), "#161229");
        assert_eq!(determine_issue("9.9.9", Some("#1")).unwrap(), "#1");
        assert!(determine_issue("9.9.9", None).is_err());
        // Prefix matching is textual, as upstream: "4.20.x" is not 4.2.
        assert!(determine_issue("4.20.1", None).is_err());
    }

    #[test]
    fn html_prints_urls_first() {
        let mut args = Args::new("4.2.3");
        args.format = "html".into();
        let actions = main(&args).unwrap();
        assert_eq!(actions.len(), 3);
        assert!(matches!(&actions[0], Action::PrintUrls { version } if version == "4.2.3"));
        assert!(matches!(&actions[2],
            Action::PrintNotes { issue, format, .. } if issue == "#124452" && format == "html"));

        let actions = main(&Args::new("4.2.3")).unwrap();
        assert_eq!(actions.len(), 1);
    }
}
