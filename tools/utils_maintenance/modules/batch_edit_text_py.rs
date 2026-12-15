//! Rust conversion of upstream Blender tool `tools/utils_maintenance/modules/batch_edit_text.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_maintenance/modules/batch_edit_text.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 66;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: directory walk, file read/write and multiprocessing pool recorded as actions, not executed";

/// A text operation: (file name, source) -> replacement, or None.
pub type TextOpFn = fn(&str, &str) -> Option<String>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    WalkDirectory(String),
    ReadFile(String),
    WriteFile { path: String, contents: String },
    /// Run the per-file operations on a pool of this many workers.
    Multiprocess { workers: usize, files: usize },
}

/// Decide the write for one file, if the operation changed anything.
pub fn operation_wrap(path: &str, data_src: &str, op: TextOpFn) -> Option<Action> {
    match op(path, data_src) {
        Some(dst) if dst != data_src =>
            Some(Action::WriteFile { path: path.to_string(), contents: dst }),
        _ => None,
    }
}

/// Files under a directory listing that survive the filters: no hidden
/// directory components, no hidden file names, `is_text` must pass.
/// `entries` are paths relative to the walked root.
pub fn source_files(entries: &[String], is_text: impl Fn(&str) -> bool) -> Vec<String> {
    entries.iter().filter(|path| {
        let parts: Vec<&str> = path.split('/').collect();
        !parts.iter().any(|p| p.starts_with('.')) && is_text(path)
    }).cloned().collect()
}

pub fn plan(directories: &[String], use_multiprocess: bool, cpu_count: usize,
            files_per_directory: &[Vec<String>]) -> Vec<Action> {
    let mut actions: Vec<Action> = directories.iter()
        .map(|d| Action::WalkDirectory(d.clone())).collect();
    let total: usize = files_per_directory.iter().map(|f| f.len()).sum();
    if use_multiprocess {
        actions.push(Action::Multiprocess { workers: cpu_count, files: total });
    }
    for files in files_per_directory {
        for f in files { actions.push(Action::ReadFile(f.clone())); }
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    fn shout(_: &str, s: &str) -> Option<String> { Some(s.to_uppercase()) }
    #[test] fn wrap_and_filter() {
        assert!(operation_wrap("a.txt", "x", shout).is_some());
        assert!(operation_wrap("a.txt", "X", shout).is_none());
        let entries = vec!["a/b.c".into(), ".git/c.c".into(), "a/.hidden.c".into(), "a/d.txt".into()];
        assert_eq!(source_files(&entries, |f| f.ends_with(".c")), vec!["a/b.c"]);
    }
}
