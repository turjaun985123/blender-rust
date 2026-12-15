//! Print numbers of open issues per module for a severity level.
//! Converted from upstream Blender `tools/triage/issues_module_listing.py`
//! (GPL-2.0-or-later). The Gitea search is caller-supplied; no HTTP is
//! executed here.

use std::collections::BTreeMap;

pub const ORIGINAL_PATH: &str = "tools/triage/issues_module_listing.py";
pub const ORIGINAL_LINES: u32 = 176;
pub const STATUS: &str =
    "written-partial: Gitea HTTP issue search supplied by caller, interactive label-rename prompt recorded as alert text";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModuleInfo {
    pub name: String,
    pub labelid: String,
    pub buglist: Vec<String>,
    pub buglist_full: Vec<String>,
}

/// (label name, display name, label id) — IDs from
/// https://projects.blender.org/blender/blender/labels
pub const MODULES: &[(&str, &str, &str)] = &[
    ("Module/Animation & Rigging", "Animation & Rigging", "268"),
    ("Module/Asset System", "Asset System", "1708"),
    ("Module/Core", "Core", "269"),
    ("Module/Development Management", "Development Management", "270"),
    ("Module/Grease Pencil", "Grease Pencil", "273"),
    ("Module/Modeling", "Modeling", "274"),
    ("Module/Nodes & Physics", "Nodes & Physics", "275"),
    ("Module/Pipeline & IO", "Pipeline & I/O", "276"),
    ("Module/Platforms & Builds", "Platforms & Builds", "278"),
    ("Module/Python API", "Python API", "279"),
    ("Module/Render & Cycles", "Render & Cycles", "280"),
    ("Module/Sculpt, Paint & Texture", "Sculpt, Paint & Texture", "281"),
    ("Module/Triaging", "Triaging", "282"),
    ("Module/User Interface", "User Interface", "283"),
    ("Module/VFX & Video", "VFX & Video", "284"),
    ("Module/Viewport & EEVEE", "Viewport & EEVEE", "272"),
];

pub const BASE_URL: &str =
    "https://projects.blender.org/blender/blender/issues?q=&type=all&sort=&state=open&labels=";
pub const TOTAL_URL: &str = "https://projects.blender.org/blender/blender/issues?q=&type=all&sort=&state=open&labels=285%2c-297%2c-298%2c-299%2c-301";

pub const SEVERITY_LABELID: &[(&str, &str)] = &[
    ("Low", "286"),
    ("Normal", "287"),
    ("High", "285"),
    ("Unbreak Now!", "288"),
];

pub fn severity_labelid(severity: &str) -> Option<&'static str> {
    SEVERITY_LABELID
        .iter()
        .find(|(name, _)| *name == severity)
        .map(|(_, id)| *id)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub number: u64,
    pub html_url: String,
    pub created_at: String,
    pub title: String,
    /// (label id, label name)
    pub labels: Vec<(String, String)>,
}

/// Search parameters the original passed to the Gitea search.
pub fn search_params(severity: &str) -> Vec<(&'static str, String)> {
    vec![
        ("repo", "blender/blender".to_string()),
        ("type", "issues".to_string()),
        ("state", "open".to_string()),
        ("labels", format!("Severity/{severity}")),
    ]
}

/// Compile the listing. `today` is `YYYY-MM-DD`. Returns the report
/// text plus any label-rename alerts (original printed them and, on a
/// TTY, waited for Enter).
pub fn compile_list(severity: &str, today: &str, issues: &[Issue]) -> (String, Vec<String>) {
    let mut modules: Vec<(String, ModuleInfo)> = MODULES
        .iter()
        .map(|(label, name, id)| {
            (
                label.to_string(),
                ModuleInfo {
                    name: name.to_string(),
                    labelid: id.to_string(),
                    ..Default::default()
                },
            )
        })
        .collect();
    // {module label id: module label name}
    let module_label_ids: BTreeMap<String, String> = modules
        .iter()
        .map(|(label, info)| (info.labelid.clone(), label.clone()))
        .collect();

    let mut alerts = Vec::new();
    let mut uncategorized: Vec<String> = Vec::new();
    let mut sorted: Vec<&Issue> = issues.iter().collect();
    sorted.sort_by_key(|issue| issue.number);

    for issue in sorted {
        let created_at = issue
            .created_at
            .rsplit_once('T')
            .map(|(date, _)| date)
            .unwrap_or(&issue.created_at);
        let mut categorized = false;
        for (label_id, label_name) in &issue.labels {
            let Some(current_module_name) = module_label_ids.get(label_id) else {
                continue;
            };
            if current_module_name != label_name {
                alerts.push(format!(
                    "ALERT: The name of label of '{current_module_name}' changed.\nThe new name is '{label_name}'."
                ));
            }
            let module = modules
                .iter_mut()
                .find(|(label, _)| label == current_module_name)
                .map(|(_, info)| info)
                .unwrap();
            module
                .buglist
                .push(format!("[#{}]({})", issue.number, issue.html_url));
            module.buglist_full.push(format!(
                "* [{}]({}) - {}\n",
                issue.title, issue.html_url, created_at
            ));
            categorized = true;
            break;
        }
        if !categorized {
            uncategorized.push(format!("[#{}]({})", issue.number, issue.html_url));
        }
    }

    let severity_id = severity_labelid(severity).unwrap_or("");
    let mut out = format!("Open {severity} Severity bugs as of {today}:\n\n");
    let mut total = 0usize;
    let mut modules_with_no_bugs: Vec<String> = Vec::new();
    for (_, module) in &modules {
        let buglist_len = module.buglist.len();
        let full_url = format!("{BASE_URL}{severity_id}%2c{}", module.labelid);
        if buglist_len > 0 {
            total += buglist_len;
            if severity != "High" {
                out.push_str(&format!("- [{}]({full_url}): *{buglist_len}*\n", module.name));
            } else {
                out.push_str(&format!(
                    "- [{}]({full_url}): *{buglist_len}* _{}_\n",
                    module.name,
                    module.buglist.join(", ")
                ));
            }
        } else {
            modules_with_no_bugs.push(format!("[{}]({full_url})", module.name));
        }
    }
    out.push_str(&format!("- {}: *0*\n\n", modules_with_no_bugs.join(", ")));
    out.push_str(&format!("[Total]({TOTAL_URL}): {total}\n\n"));
    out.push_str(&format!("Uncategorized: {}\n\n", uncategorized.join(", ")));
    for (_, module) in &modules {
        if !module.buglist_full.is_empty() {
            out.push_str(&format!("{}:\n", module.name));
            out.push_str(&module.buglist_full.concat());
            out.push('\n');
        }
    }
    (out, alerts)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub severity: String,
}

impl Default for Args {
    fn default() -> Self {
        Args {
            severity: "High".to_string(),
        }
    }
}

pub fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut args = Args::default();
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--severity" => {
                i += 1;
                args.severity = argv.get(i).cloned().ok_or("--severity needs a value")?;
            }
            other if other.starts_with("--severity=") => {
                args.severity = other["--severity=".len()..].to_string();
            }
            other => return Err(format!("unrecognized argument: {other}")),
        }
        i += 1;
    }
    if severity_labelid(&args.severity).is_none() {
        return Err(format!(
            "invalid choice: {:?} (choose from Low, Normal, High, Unbreak Now!)",
            args.severity
        ));
    }
    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listing_counts_and_uncategorized() {
        let issues = vec![
            Issue {
                number: 2,
                html_url: "https://x/2".into(),
                created_at: "2026-01-02T03:04:05Z".into(),
                title: "Crash".into(),
                labels: vec![("269".into(), "Module/Core".into())],
            },
            Issue {
                number: 1,
                html_url: "https://x/1".into(),
                created_at: "2026-01-01T00:00:00Z".into(),
                title: "Other".into(),
                labels: vec![],
            },
        ];
        let (text, alerts) = compile_list("High", "2026-01-03", &issues);
        assert!(alerts.is_empty());
        assert!(text.contains("[Core]"));
        assert!(text.contains("*1* _[#2](https://x/2)_"));
        assert!(text.contains("Uncategorized: [#1](https://x/1)"));
        assert!(text.contains("* [Crash](https://x/2) - 2026-01-02"));
    }

    #[test]
    fn severity_choices() {
        assert!(parse_args(&[]).is_ok());
        assert!(parse_args(&["--severity".into(), "Bogus".into()]).is_err());
    }
}
