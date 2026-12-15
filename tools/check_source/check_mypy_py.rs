//! Run mypy --strict over the configured Python paths, one invocation per file with its extra args/env.
//!
//! Converted from upstream Blender `tools/check_source/check_mypy.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_source/check_mypy.py";
pub const ORIGINAL_LINES: u32 = 123;
pub const STATUS: &str = "written";


use std::collections::BTreeSet;

pub const SOURCE_EXT: &[&str] = &[".py"];

pub fn is_source(filename: &str) -> bool {
    SOURCE_EXT.iter().any(|ext| filename.ends_with(ext))
}

/// Walk decision: hidden dirs/files pruned.
pub fn keep_entry(name: &str) -> bool {
    !name.starts_with('.')
}

/// `(file, extra args, extra env)` — upstream `FileAndArgs`.
pub type FileAndArgs = (String, Vec<String>, Vec<(String, String)>);

/// Expand configured paths: directories yield their source files
/// (via the caller's walk), files yield themselves, missing paths are
/// reported. Explicitly listed files keep their own args/env.
pub fn path_expand_with_args(
    paths_and_args: &[FileAndArgs],
    exists: impl Fn(&str) -> bool,
    is_dir: impl Fn(&str) -> bool,
    walk: impl Fn(&str) -> Vec<String>,
) -> (Vec<FileAndArgs>, Vec<String>) {
    let mut out = Vec::new();
    let mut messages = Vec::new();
    for (f, args, env) in paths_and_args {
        if !exists(f) {
            messages.push(format!("Missing: {f}"));
        } else if is_dir(f) {
            for found in walk(f) {
                if is_source(&found) {
                    out.push((found, args.clone(), env.clone()));
                }
            }
        } else {
            out.push((f.clone(), args.clone(), env.clone()));
        }
    }
    (out, messages)
}

/// One mypy invocation as data: command, working directory (the file's
/// own dir, so config discovery matches upstream) and env overrides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MypyRun {
    pub file: String,
    pub command: Vec<String>,
    pub cwd: String,
    pub env: Vec<(String, String)>,
}

pub fn mypy_command(cache_dir: &str, file: &str, extra_args: &[String]) -> Vec<String> {
    let mut cmd = vec![
        "mypy".to_string(),
        "--strict".to_string(),
        format!("--cache-dir={cache_dir}"),
        "--color-output".to_string(),
        file.to_string(),
    ];
    cmd.extend(extra_args.iter().cloned());
    cmd
}

/// Plan all runs: skip excluded files and files that are explicitly
/// listed (they run with their own settings when reached directly —
/// upstream skips them in directory expansion; the explicit entry is
/// the one kept because expansion yields it too, so callers pass the
/// expanded list and this filter drops directory-discovered dupes by
/// keeping the first occurrence per file).
pub fn plan_runs(
    expanded: &[FileAndArgs],
    paths_exclude: &BTreeSet<String>,
    cache_dir: &str,
) -> Vec<MypyRun> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut runs = Vec::new();
    for (f, extra_args, extra_env) in expanded {
        if paths_exclude.contains(f) {
            continue;
        }
        if !seen.insert(f.as_str()) {
            continue;
        }
        let cwd = match f.rfind('/') {
            Some(i) => f[..i].to_string(),
            None => ".".to_string(),
        };
        runs.push(MypyRun {
            file: f.clone(),
            command: mypy_command(cache_dir, f, extra_args),
            cwd,
            env: extra_env.clone(),
        });
    }
    runs
}

/// Which paths `main` checks: the configured set when invoked as the
/// script itself, else the argv files with no extra args/env.
pub fn select_paths(argv: &[String], script_path: &str, configured: &[FileAndArgs]) -> Vec<FileAndArgs> {
    if argv.last().map(|a| a.as_str()) == Some(script_path) || argv.len() <= 1 {
        configured.to_vec()
    } else {
        argv[1..].iter().map(|p| (p.clone(), Vec::new(), Vec::new())).collect()
    }
}

/// Shell-quote one argument the way `shlex.quote` does (upstream joins
/// the command for `os.system`).
pub fn shlex_quote(arg: &str) -> String {
    if !arg.is_empty()
        && arg.chars().all(|c| c.is_ascii_alphanumeric() || "_@%+=:,./-".contains(c))
    {
        return arg.to_string();
    }
    format!("'{}'", arg.replace('\'', "'\"'\"'"))
}

pub fn shell_command(command: &[String]) -> String {
    command.iter().map(|a| shlex_quote(a)).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expand_and_plan() {
        let configured = vec![
            ("tools/".to_string(), vec![], vec![("MYPYPATH".into(), "modules".into())]),
            ("missing/".to_string(), vec![], vec![]),
        ];
        let (expanded, messages) = path_expand_with_args(
            &configured,
            |p| p != "missing/",
            |p| p.ends_with('/'),
            |_| vec!["tools/a.py".into(), "tools/b.txt".into()],
        );
        assert_eq!(expanded.len(), 1);
        assert_eq!(messages, vec!["Missing: missing/"]);
        let runs = plan_runs(&expanded, &BTreeSet::new(), "/cache");
        assert_eq!(runs[0].cwd, "tools");
        assert!(runs[0].command.contains(&"--strict".to_string()));
        assert_eq!(shlex_quote("a b"), "'a b'");
        assert_eq!(shell_command(&["mypy".into(), "a.py".into()]), "mypy a.py");
    }
}
