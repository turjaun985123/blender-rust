//! Validate the code-layout documentation page against the source tree: listed paths exist, directories are documented, order is alphabetical.
//!
//! Converted from upstream Blender `tools/check_docs/check_docs_code_layout.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_docs/check_docs_code_layout.py";
pub const ORIGINAL_LINES: u32 = 218;
pub const STATUS: &str = "written";


use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub const MARKDOWN_URL: &str =
    "https://projects.blender.org/blender/blender-developer-docs/raw/branch/main/docs/features/code_layout.md";
pub const DEFAULT_MARKDOWN_NAME: &str = "markdown_file_structure.txt";

pub fn text_with_title_underline(text: &str, underline: &str) -> String {
    format!("\n{text}\n{}\n", underline.repeat(text.len()))
}

/// A recorded download for the caller (the original fetches the raw
/// markdown over HTTPS when no local copy exists).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Download {
    pub url: &'static str,
}

pub fn download_request() -> Download {
    Download { url: MARKDOWN_URL }
}

/// Extract documented paths from the markdown table: strip the inline
/// HTML the docs renderer leaves, then take `<td markdown>/...` rows,
/// dropping trailing slashes.
pub fn markdown_to_paths(markdown: &str) -> Vec<String> {
    let cleaned = markdown
        .replace("<p>", "")
        .replace("</p>", "")
        .replace("<strong>", "")
        .replace("</strong>", "")
        .replace("</td>", "");
    let prefix = "<td markdown>/";
    cleaned
        .lines()
        .map(str::trim)
        .filter_map(|line| line.strip_prefix(prefix))
        .map(|p| p.trim_end_matches('/').to_string())
        .collect()
}

fn report(heading: &str, items: &[String], intro: Option<&str>) -> String {
    let amount = if items.is_empty() { "none found".to_string() } else { items.len().to_string() };
    let mut out = text_with_title_underline(&format!("{heading} ({amount})"), "=");
    if !items.is_empty() {
        if let Some(intro) = intro {
            out.push_str(intro);
            out.push('\n');
        }
        for item in items {
            out.push_str(&format!("- {item}\n"));
        }
    }
    out
}

pub fn report_known_markdown_paths(file_paths: &[String]) -> String {
    let mut out = text_with_title_underline("Paths Found in markdown Table", "=");
    for p in file_paths {
        out.push_str(&format!("- {p}\n"));
    }
    out
}

/// Paths documented but absent from the source tree. `exists` is the
/// caller's filesystem probe over source-relative paths.
pub fn missing_source(file_paths: &[String], exists: impl Fn(&str) -> bool) -> Vec<String> {
    file_paths.iter().filter(|p| !exists(p)).cloned().collect()
}

pub fn report_missing_source(file_paths: &[String], exists: impl Fn(&str) -> bool) -> (usize, String) {
    let test = missing_source(file_paths, exists);
    let text = report(
        "Missing in Source Dir",
        &test,
        Some("The following paths were found in the markdown\nbut were not found in Blender's source directory:\n"),
    );
    (test.len(), text)
}

/// Directories present next to documented paths but not documented
/// themselves. `list_dir` yields `(name, is_dir)` for a source-relative
/// base directory, or `None` when it does not exist.
pub fn incomplete(
    file_paths: &[String],
    list_dir: impl Fn(&str) -> Option<Vec<(String, bool)>>,
) -> Vec<String> {
    let basedirs: BTreeSet<String> = file_paths
        .iter()
        .map(|p| Path::new(p).parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default())
        .collect();
    let mut test = Vec::new();
    for base in &basedirs {
        if let Some(entries) = list_dir(base) {
            for (name, is_dir) in entries {
                if name.starts_with('.') || !is_dir {
                    continue;
                }
                let rel = if base.is_empty() { name } else { format!("{base}/{name}") };
                if !file_paths.contains(&rel) {
                    test.push(rel);
                }
            }
        }
    }
    test.sort();
    test
}

pub fn report_incomplete(
    file_paths: &[String],
    list_dir: impl Fn(&str) -> Option<Vec<(String, bool)>>,
) -> (usize, String) {
    let test = incomplete(file_paths, list_dir);
    let text = report(
        "Missing Documentation",
        &test,
        Some("The following paths were found in Blender's source directory\nbut are missing from the markdown:\n"),
    );
    (test.len(), text)
}

/// Adjacent same-directory entries that are out of alphabetical order,
/// as `(previous, current)` pairs where current should come first.
pub fn alphabetical_violations(file_paths: &[String]) -> Vec<(String, String)> {
    let mut test = Vec::new();
    let mut prev = "";
    let mut prev_dir = String::new();
    for p in file_paths {
        let dir = Path::new(p).parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
        if !prev.is_empty() && dir == prev_dir && p.as_str() < prev {
            test.push((prev.to_string(), p.clone()));
        }
        prev_dir = dir;
        prev = p;
    }
    test
}

pub fn report_alphabetical_order(file_paths: &[String]) -> (usize, String) {
    let test = alphabetical_violations(file_paths);
    let amount = if test.is_empty() { "none found".to_string() } else { test.len().to_string() };
    let mut out = text_with_title_underline(&format!("Non-Alphabetically Ordered ({amount})"), "=");
    for (prev, p) in &test {
        out.push_str(&format!("- {p} (should be before)\n  {prev}\n"));
    }
    (test.len(), out)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub markdown: PathBuf,
}

/// `-m/--markdown PATH`, defaulting to `<source>/markdown_file_structure.txt`.
pub fn parse_args(argv: &[String], source_dir: &Path) -> Result<Args, String> {
    let mut markdown = source_dir.join(DEFAULT_MARKDOWN_NAME);
    let mut it = argv.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "-m" | "--markdown" => {
                markdown = PathBuf::from(it.next().ok_or("argument --markdown: expected one argument")?);
            }
            other => {
                if let Some(v) = other.strip_prefix("--markdown=") {
                    markdown = PathBuf::from(v);
                } else {
                    return Err(format!("unrecognized argument: {other}"));
                }
            }
        }
    }
    Ok(Args { markdown })
}

/// What `main` should do about the markdown file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkdownPlan {
    UseExisting(PathBuf),
    Download { url: &'static str, to: PathBuf },
}

pub fn markdown_plan(args: &Args, exists: bool) -> MarkdownPlan {
    if exists {
        MarkdownPlan::UseExisting(args.markdown.clone())
    } else {
        MarkdownPlan::Download { url: MARKDOWN_URL, to: args.markdown.clone() }
    }
}

pub fn summary_line(issues: usize) -> String {
    if issues > 0 {
        format!("Warning, found {issues} issues!\n")
    } else {
        "Success! The markdown text is up to date with Blender's source tree!\n".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_and_reports() {
        let md = "<p><td markdown>/source/blender/</td></p>\n<td markdown>/intern</td>\nnoise\n";
        let paths = markdown_to_paths(md);
        assert_eq!(paths, vec!["source/blender", "intern"]);
        assert_eq!(missing_source(&paths, |p| p == "intern"), vec!["source/blender"]);
        let paths = vec!["a/z".to_string(), "a/b".to_string(), "c/a".to_string()];
        assert_eq!(alphabetical_violations(&paths).len(), 1);
        let inc = incomplete(&paths, |base| {
            if base == "a" { Some(vec![("z".into(), true), ("new".into(), true), (".git".into(), true)]) } else { None }
        });
        assert_eq!(inc, vec!["a/new"]);
        assert!(summary_line(0).starts_with("Success"));
    }
}
