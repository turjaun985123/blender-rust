//! Conversion of upstream Blender build file `build_files/build_environment/utils/strip_libraries.py`.
//!
//! Logic as decisions plus recorded actions: which files under a
//! library directory get stripped, and with which command, so debug
//! data and non-reproducible hashes are removed. Subprocess execution
//! is recorded as actions, not performed; the original only acts on
//! Linux.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/build_environment/utils/strip_libraries.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 68;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: subprocess (strip/objcopy) and directory walking recorded as actions; selection/command logic implemented";

/// A candidate file found while walking the library directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Candidate<'a> {
    pub path: &'a str,
    pub is_symlink: bool,
}

/// One recorded strip invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StripAction {
    pub command: Vec<String>,
    /// Progress line the original prints before running the command.
    pub progress: String,
}

fn suffix(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    match name.rfind('.') {
        Some(dot) => &name[dot..],
        None => "",
    }
}

/// Shared libraries match `*.so*` recursively, except badly named
/// `sycl` scripts ending in `.py`; symlinks are never stripped twice.
pub fn is_strippable_shared(candidate: &Candidate) -> bool {
    let name = candidate.path.rsplit('/').next().unwrap_or(candidate.path);
    name.contains(".so") && suffix(candidate.path) != ".py" && !candidate.is_symlink
}

/// Static libraries match `*.a` recursively; symlinks are skipped.
pub fn is_strippable_static(candidate: &Candidate) -> bool {
    suffix(candidate.path) == ".a" && !candidate.is_symlink
}

/// Progress line handling: erase the previous line with carriage
/// return and spaces, then print `Stripping: <path>`; returns the
/// printed text and its length for the next call.
pub fn print_strip_lib(path: &str, prev_print_len: usize) -> (String, usize) {
    let print_str = format!("Stripping: {path}");
    let mut out = String::new();
    if prev_print_len > 0 {
        out.push('\r');
        out.push_str(&" ".repeat(prev_print_len));
        out.push('\r');
    }
    out.push_str(&print_str);
    let len = print_str.len();
    (out, len)
}

/// Plan all strip actions for a directory listing stand-in, in the
/// original's order: shared libraries first (`strip -s`), then static
/// libraries (`objcopy`), both with deterministic archives.
pub fn plan(candidates: &[Candidate]) -> Vec<StripAction> {
    let mut actions = Vec::new();
    let mut prev_len = 0usize;
    for candidate in candidates.iter().filter(|c| is_strippable_shared(c)) {
        let (progress, len) = print_strip_lib(candidate.path, prev_len);
        prev_len = len;
        actions.push(StripAction {
            command: vec![
                "strip".into(), "-s".into(),
                "--enable-deterministic-archives".into(), candidate.path.into(),
            ],
            progress,
        });
    }
    for candidate in candidates.iter().filter(|c| is_strippable_static(c)) {
        let (progress, len) = print_strip_lib(candidate.path, prev_len);
        prev_len = len;
        actions.push(StripAction {
            command: vec![
                "objcopy".into(),
                "--enable-deterministic-archives".into(), candidate.path.into(),
            ],
            progress,
        });
    }
    actions
}

/// `main()` gate: stripping only happens on Linux.
pub fn should_run(platform: &str) -> bool {
    platform == "linux"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_rules() {
        assert!(is_strippable_shared(&Candidate { path: "lib/libfoo.so.1", is_symlink: false }));
        assert!(!is_strippable_shared(&Candidate { path: "lib/libfoo.so.py", is_symlink: false }));
        assert!(!is_strippable_shared(&Candidate { path: "lib/libfoo.so", is_symlink: true }));
        assert!(is_strippable_static(&Candidate { path: "lib/libfoo.a", is_symlink: false }));
        assert!(!is_strippable_static(&Candidate { path: "lib/libfoo.a", is_symlink: true }));
    }

    #[test]
    fn plan_order_and_commands() {
        let candidates = [
            Candidate { path: "lib/liba.a", is_symlink: false },
            Candidate { path: "lib/libb.so", is_symlink: false },
        ];
        let actions = plan(&candidates);
        assert_eq!(actions.len(), 2);
        assert_eq!(actions[0].command[0], "strip");
        assert_eq!(actions[1].command[0], "objcopy");
        assert!(should_run("linux") && !should_run("darwin"));
    }
}
