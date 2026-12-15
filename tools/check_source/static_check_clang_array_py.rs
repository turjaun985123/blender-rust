//! Driver: run the clang array-size checker over every translation unit in the build.
//!
//! Converted from upstream Blender `tools/check_source/static_check_clang_array.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_source/static_check_clang_array.py";
pub const ORIGINAL_LINES: u32 = 76;
pub const STATUS: &str = "written";


pub const CHECKER_IGNORE_PREFIX: &[&str] = &["extern", "intern/moto"];
pub const CHECKER_BIN: &str = "python3";

/// Checker script plus its fixed extra flags (glew include path and
/// the `bool` define), relative to the source dir.
pub fn checker_args(source_dir: &str, checker_script: &str) -> Vec<String> {
    vec![
        checker_script.to_string(),
        format!("-I{source_dir}/extern/glew/include"),
        "-Dbool=char".to_string(),
    ]
}

/// One recorded checker invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckCommand {
    pub source: String,
    pub command: Vec<String>,
}

pub fn check_commands(
    source_info: &[(String, Vec<String>, Vec<String>)],
    source_dir: &str,
    checker_script: &str,
) -> Vec<CheckCommand> {
    source_info
        .iter()
        .map(|(c, inc_dirs, defs)| {
            let mut command = vec![CHECKER_BIN.to_string()];
            command.extend(checker_args(source_dir, checker_script));
            command.push(c.clone());
            command.extend(inc_dirs.iter().map(|i| format!("-I{i}")));
            command.extend(defs.iter().map(|d| format!("-D{d}")));
            CheckCommand { source: c.clone(), command }
        })
        .collect()
}

/// Progress line unless `QUIET` is set in the environment.
pub fn progress_line(index: usize, total: usize, source: &str, quiet: bool) -> Option<String> {
    if quiet || total <= 1 {
        return None;
    }
    let percent = 100.0 * (index as f64 / (total - 1) as f64);
    Some(format!("[{:>7}] %: {source}", format!("{percent:.2}")))
}

pub fn use_quiet(env: impl Fn(&str) -> Option<String>) -> bool {
    env("QUIET").is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn commands() {
        let info = vec![("a.c".to_string(), vec!["/inc".into()], vec!["X=1".into()])];
        let cmds = check_commands(&info, "/src", "/tools/clang_array_check.py");
        assert_eq!(cmds[0].command[0], "python3");
        assert!(cmds[0].command.contains(&"-Dbool=char".to_string()));
        assert!(cmds[0].command.contains(&"-I/inc".to_string()));
        assert!(progress_line(0, 2, "a.c", false).unwrap().contains("0.00"));
        assert!(progress_line(0, 2, "a.c", true).is_none());
    }
}
