//! Rust conversion of upstream Blender tool `tools/utils_maintenance/autopep8_format_paths.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_maintenance/autopep8_format_paths.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 307;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: git subprocess listing, autopep8 subprocess/module execution and version probing recorded as actions, not executed";

pub const VERSION_MIN: (u32, u32, u32) = (2, 3, 1);
pub const VERSION_MAX_RECOMMENDED: (u32, u32, u32) = (2, 3, 1);
pub const AUTOPEP8_FORMAT_CMD: &str = "autopep8";
pub const AUTOPEP8_FORMAT_DEFAULT_ARGS: &[&str] =
    &["--recursive", "--in-place", "--jobs=0"];
pub const EXTENSIONS: &[&str] = &[".py"];
pub const IGNORE_FILES: &[&str] = &[
    "scripts/modules/_rna_manual_reference.py",
    "tools/svn_rev_map/rev_to_sha1.py",
    "tools/svn_rev_map/sha1_to_rev.py",
];
pub const DEFAULT_PATHS: &[&str] = &[
    "build_files", "intern", "release", "scripts", "doc", "source", "tests", "tools",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    RunCapture(Vec<String>),
    /// In-process autopep8 main with these argv entries.
    Autopep8Module(Vec<String>),
    Print(String),
    Stderr(String),
}

/// `exists` answers (is_dir, is_file) for a path.
pub fn compute_paths(paths: &[String], use_default_paths: bool,
                     exists: impl Fn(&str) -> (bool, bool)) -> Vec<String> {
    if use_default_paths {
        return DEFAULT_PATHS.iter().map(|s| s.to_string()).collect();
    }
    paths.iter().filter(|f| {
        let (is_dir, is_file) = exists(f);
        is_dir || (is_file && EXTENSIONS.iter().any(|e| f.ends_with(e)))
    }).cloned().collect()
}

pub fn source_files_from_git_command(paths: &[String], changed_only: bool) -> Vec<String> {
    let mut cmd: Vec<String> = if changed_only {
        ["git", "diff", "HEAD", "--name-only", "-z", "--"].iter().map(|s| s.to_string()).collect()
    } else {
        ["git", "ls-tree", "-r", "HEAD"].iter().map(|s| s.to_string()).collect()
    };
    cmd.extend(paths.iter().cloned());
    if !changed_only {
        cmd.push("--name-only".into());
        cmd.push("-z".into());
    }
    cmd
}

pub fn parse_git_file_list(output: &[u8]) -> Vec<String> {
    output.split(|b| *b == 0)
        .map(|f| String::from_utf8_lossy(f).into_owned()).collect()
}

pub fn autopep8_parse_version(version: &str) -> (u32, u32, u32) {
    let base = version.split('-').next().unwrap_or("");
    let mut nums = base.split('.').filter_map(|n| n.parse::<u32>().ok());
    (nums.next().unwrap_or(0), nums.next().unwrap_or(0), nums.next().unwrap_or(0))
}

pub fn version_str_from_tuple(version: &[u32]) -> String {
    version.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(".")
}

/// First digit-led token of `--version` output.
pub fn version_from_output(output: &str) -> Option<(u32, u32, u32)> {
    output.split_whitespace()
        .find(|v| v.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false))
        .map(autopep8_parse_version)
}

/// Command candidates tried in order: the passed command (if it
/// exists), then plain `autopep8`; `.py` commands run via Python.
pub fn version_probe_commands(argument: &str, argument_exists: bool,
                              python_executable: &str) -> Vec<Vec<String>> {
    let mut candidates = Vec::new();
    if !argument.is_empty() && argument_exists { candidates.push(argument.to_string()); }
    candidates.push(AUTOPEP8_FORMAT_CMD.to_string());
    candidates.into_iter().map(|cmd| {
        if cmd.ends_with(".py") {
            vec![python_executable.to_string(), cmd, "--version".into()]
        } else {
            vec![cmd, "--version".into()]
        }
    }).collect()
}

pub fn autopep8_format_command(cmd: &str, files: &[String],
                               python_executable: &str) -> Vec<String> {
    let mut argv: Vec<String> = Vec::new();
    if cmd.ends_with(".py") { argv.push(python_executable.to_string()); }
    argv.push(cmd.to_string());
    argv.extend(AUTOPEP8_FORMAT_DEFAULT_ARGS.iter().map(|s| s.to_string()));
    argv.extend(files.iter().cloned());
    argv
}

pub fn filter_files(files: &[String]) -> Vec<String> {
    files.iter()
        .filter(|f| EXTENSIONS.iter().any(|e| f.ends_with(e)))
        .filter(|f| !IGNORE_FILES.contains(&f.as_str()))
        .cloned().collect()
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Args {
    pub changed_only: bool,
    pub no_subprocess: bool,
    pub autopep8_command: String,
    pub paths: Vec<String>,
}

pub fn argparse_create(args: &[String]) -> Result<Args, String> {
    let mut parsed = Args { autopep8_command: AUTOPEP8_FORMAT_CMD.into(), ..Args::default() };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--changed-only" => parsed.changed_only = true,
            "--no-subprocess" => parsed.no_subprocess = true,
            "--autopep8-command" => {
                i += 1;
                parsed.autopep8_command = args.get(i).cloned()
                    .ok_or("--autopep8-command requires a value")?;
            }
            _ => { parsed.paths.extend(args[i..].iter().cloned()); break; }
        }
        i += 1;
    }
    Ok(parsed)
}

/// Version gate messages and exit code, as in `main`.
pub fn version_gate(source: &str, version: (u32, u32, u32)) -> (Vec<Action>, i32) {
    let v = [version.0, version.1, version.2];
    if version < VERSION_MIN {
        return (vec![Action::Stderr(format!(
            "Using {source:?}\nERROR: the autopep8 version is too old: {} < {}.\n",
            version_str_from_tuple(&v),
            version_str_from_tuple(&[VERSION_MIN.0, VERSION_MIN.1, VERSION_MIN.2])))], 1);
    }
    if version > VERSION_MAX_RECOMMENDED {
        return (vec![
            Action::Stderr(format!(
                "Using {source:?}\nWARNING: the autopep8 version is too recent: {} > {}.\n",
                version_str_from_tuple(&v),
                version_str_from_tuple(&[VERSION_MAX_RECOMMENDED.0,
                                         VERSION_MAX_RECOMMENDED.1,
                                         VERSION_MAX_RECOMMENDED.2]))),
            Action::Stderr(format!(
                "You may want to install autopep8-{}, or use the pre-compiled libs repository.\n",
                version_str_from_tuple(&[VERSION_MAX_RECOMMENDED.0,
                                         VERSION_MAX_RECOMMENDED.1]))),
        ], 0);
    }
    (vec![Action::Print(format!("Using {source:?}, ({})...",
                                 version_str_from_tuple(&v)))], 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn versions_and_files() {
        assert_eq!(autopep8_parse_version("2.3.1"), (2, 3, 1));
        assert_eq!(version_from_output("autopep8 2.3.1 (pycodestyle: 2.12)"), Some((2, 3, 1)));
        assert_eq!(filter_files(&["a.py".into(), "b.c".into(),
                                  "tools/svn_rev_map/rev_to_sha1.py".into()]),
                   vec!["a.py"]);
        assert_eq!(version_gate("autopep8", (1, 0, 0)).1, 1);
    }
}
