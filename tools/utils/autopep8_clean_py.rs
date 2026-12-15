//! Run autopep8 over the Python sources listed in
//! `autopep8_clean_config`. Converted from upstream Blender
//! `tools/utils/autopep8_clean.py` (GPL-2.0-or-later).
//! Directory walking and the autopep8 subprocess are recorded as
//! actions / caller-supplied listings, not executed here.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub const ORIGINAL_PATH: &str = "tools/utils/autopep8_clean.py";
pub const ORIGINAL_LINES: u32 = 122;
pub const STATUS: &str =
    "written-partial: os.walk directory traversal and autopep8 subprocess recorded as actions/caller listings, multiprocessing pool not reproduced";

pub const USE_MULTIPROCESS: bool = true;
pub const SOURCE_EXT: &[&str] = &[".py"];

/// autopep8 error codes left alone, with the original's reasons:
/// E721 type comparison, E722 bare except, E402 import order,
/// E501 line length wrapping, W690 lib2to3 fixes.
pub const AUTOPEP8_IGNORE: &[&str] = &["E721", "E722", "E402", "E501", "W690"];
pub const AUTOPEP8_MAX_LINE_LENGTH: &str = "120";

pub fn is_source_and_included(filename: &str, paths_exclude: &HashSet<String>) -> bool {
    SOURCE_EXT.iter().any(|ext| filename.ends_with(ext)) && !paths_exclude.contains(filename)
}

/// One directory entry from a caller-supplied walk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkEntry {
    pub dirpath: String,
    pub dirnames: Vec<String>,
    pub filenames: Vec<String>,
}

/// `path_iter`: yield files under a tree, pruning dot-directories and
/// dot-files, applying the optional filename check.
pub fn path_iter<F>(entries: &[WalkEntry], filename_check: Option<F>) -> Vec<String>
where
    F: Fn(&str) -> bool,
{
    let mut out = Vec::new();
    for entry in entries {
        // The original pruned dirnames in-place; entries under a
        // dot-directory are therefore never visited. Caller listings
        // that include them are filtered here by path component.
        if entry
            .dirpath
            .split(['/', '\\'])
            .any(|part| part.starts_with('.') && part.len() > 1)
        {
            continue;
        }
        for filename in &entry.filenames {
            if filename.starts_with('.') {
                continue;
            }
            let filepath = Path::new(&entry.dirpath)
                .join(filename)
                .to_string_lossy()
                .into_owned();
            if filename_check.as_ref().is_none_or(|check| check(&filepath)) {
                out.push(filepath);
            }
        }
    }
    out
}

/// Expand paths: missing paths are reported, directories walked,
/// plain files yielded as-is. `kind` classifies each path.
pub fn path_expand<F, G>(
    paths: &[String],
    kind: F,
    walk: G,
    filename_check: &dyn Fn(&str) -> bool,
) -> (Vec<String>, Vec<String>)
where
    F: Fn(&str) -> PathKind,
    G: Fn(&str) -> Vec<WalkEntry>,
{
    let mut out = Vec::new();
    let mut missing = Vec::new();
    for path in paths {
        match kind(path) {
            PathKind::Missing => missing.push(format!("Missing: {path}")),
            PathKind::Directory => {
                out.extend(path_iter(&walk(path), Some(filename_check)));
            }
            PathKind::File => out.push(path.clone()),
        }
    }
    (out, missing)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathKind {
    Missing,
    Directory,
    File,
}

/// The autopep8 command for one file (recorded action).
pub fn autopep8_format_action(filepath: &str) -> Vec<String> {
    vec![
        "autopep8".into(),
        "--ignore".into(),
        AUTOPEP8_IGNORE.join(","),
        "--aggressive".into(),
        "--in-place".into(),
        "--max-line-length".into(),
        AUTOPEP8_MAX_LINE_LENGTH.into(),
        filepath.into(),
    ]
}

/// Decide the paths to clean: no arguments (script invoked as itself)
/// means the configured PATHS, otherwise the given arguments.
pub fn paths_to_clean(argv: &[String], configured_paths: &[PathBuf]) -> Vec<String> {
    if argv.len() <= 1 {
        configured_paths
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect()
    } else {
        argv[1..].to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inclusion_check() {
        let exclude: HashSet<String> = ["/x/skip.py".to_string()].into_iter().collect();
        assert!(is_source_and_included("/x/a.py", &exclude));
        assert!(!is_source_and_included("/x/skip.py", &exclude));
        assert!(!is_source_and_included("/x/a.c", &exclude));
    }

    #[test]
    fn walk_prunes_dotfiles() {
        let entries = vec![
            WalkEntry {
                dirpath: "/src/tools".into(),
                dirnames: vec![".git".into()],
                filenames: vec!["a.py".into(), ".hidden.py".into(), "b.txt".into()],
            },
            WalkEntry {
                dirpath: "/src/tools/.git".into(),
                dirnames: vec![],
                filenames: vec!["c.py".into()],
            },
        ];
        let files = path_iter(&entries, Some(|f: &str| f.ends_with(".py")));
        assert_eq!(files, vec!["/src/tools/a.py".to_string()]);
    }

    #[test]
    fn action_shape() {
        let cmd = autopep8_format_action("x.py");
        assert_eq!(cmd[2], "E721,E722,E402,E501,W690");
        assert_eq!(cmd.last().unwrap(), "x.py");
    }
}
