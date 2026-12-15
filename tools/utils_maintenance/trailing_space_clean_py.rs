//! Rust conversion of upstream Blender tool `tools/utils_maintenance/trailing_space_clean.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_maintenance/trailing_space_clean.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 110;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: filesystem walk and in-place file writes recorded as actions, not executed";

pub const SOURCE_EXT: &[&str] = &[
    ".c", ".h", ".cpp", ".hpp", ".cc", ".hh", ".cxx", ".hxx", ".inl",
    ".m", ".mm", ".glsl", ".py", ".toml", ".txt", ".cmake", ".rst",
    ".bat", ".cmd", ".html", ".xml",
];

pub fn is_source(filename: &str) -> bool {
    SOURCE_EXT.iter().any(|ext| filename.ends_with(ext))
}

/// Strip trailing whitespace per line, force a final newline, drop a
/// leading BOM. Returns (new text, report strings like `STRIP=3`).
pub fn rstrip_text(data_src: &str) -> (String, Vec<String>) {
    let mut data_dst = String::new();
    for line in data_src.trim_end().lines() {
        data_dst.push_str(line.trim_end());
        data_dst.push('\n');
    }
    if let Some(stripped) = data_dst.strip_prefix('\u{feff}') {
        data_dst = stripped.to_string();
    }
    let len_strip = data_src.len() as i64 - data_dst.len() as i64;
    let reports = if len_strip != 0 { vec![format!("STRIP={len_strip}")] } else { Vec::new() };
    (data_dst, reports)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Missing(String),
    WalkDirectory(String),
    WriteFile { path: String, contents: String },
    Print(String),
}

/// Expand configured paths against a known listing: missing paths are
/// reported, directories walked (hidden entries skipped), files kept.
pub fn path_expand(paths: &[String], existing_dirs: &[String],
                   listing: &[String]) -> Vec<Action> {
    let mut actions = Vec::new();
    for path in paths {
        if existing_dirs.contains(path) {
            actions.push(Action::WalkDirectory(path.clone()));
            for entry in listing {
                let name = entry.rsplit('/').next().unwrap_or(entry);
                if entry.starts_with(&format!("{path}/"))
                    && !entry.split('/').any(|p| p.starts_with('.'))
                    && !name.starts_with('.') && is_source(entry)
                {
                    actions.push(Action::Print(entry.clone()));
                }
            }
        } else if listing.contains(path) {
            actions.push(Action::Print(path.clone()));
        } else {
            actions.push(Action::Missing(path.clone()));
        }
    }
    actions
}

pub fn report_line(reports: &[String], path: &str) -> Option<String> {
    if reports.is_empty() { None }
    else { Some(format!("Strip ({}): {}", reports.join(", "), path)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn strips() {
        let (dst, reports) = rstrip_text("a  \nb\t\n\n");
        assert_eq!(dst, "a\nb\n");
        assert_eq!(reports, vec!["STRIP=5"]);
        assert!(is_source("x.cpp") && !is_source("x.png"));
    }
}
