//! Shared helpers for the release checks: argument slicing/parsing and running a probe script inside Blender.
//!
//! Converted from upstream Blender `tools/check_blender_release/check_utils.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_blender_release/check_utils.py";
pub const ORIGINAL_LINES: u32 = 86;
pub const STATUS: &str = "written";


use std::path::{Path, PathBuf};

/// Split argv at the first `--`: before it belongs to the test runner,
/// after it to this tool's own parser. Without `--`, everything is the
/// runner's and the parser sees nothing.
pub fn slice_command_line_arguments(argv: &[String]) -> (Vec<String>, Vec<String>) {
    match argv.iter().position(|a| a == "--") {
        Some(i) => (argv[..i].to_vec(), argv[i + 1..].to_vec()),
        None => (argv.to_vec(), Vec::new()),
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReleaseArgs {
    pub directory: Option<PathBuf>,
    /// ASAN builds link extra libraries; the static-binary check must know.
    pub is_sanitizer_build: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    UnknownArgument(String),
    MissingValue(&'static str),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownArgument(a) => write!(f, "unrecognized argument: {a}"),
            Self::MissingValue(a) => write!(f, "argument {a}: expected one argument"),
        }
    }
}

/// Parse the post-`--` arguments (`--directory`, `--sanitizer-build`).
/// Both `--directory DIR` and `--directory=DIR` spellings are accepted.
pub fn parse_arguments(parser_args: &[String]) -> Result<ReleaseArgs, ParseError> {
    let mut args = ReleaseArgs::default();
    let mut it = parser_args.iter();
    while let Some(arg) = it.next() {
        if arg == "--sanitizer-build" {
            args.is_sanitizer_build = true;
        } else if arg == "--directory" {
            let v = it.next().ok_or(ParseError::MissingValue("--directory"))?;
            args.directory = Some(PathBuf::from(v));
        } else if let Some(v) = arg.strip_prefix("--directory=") {
            args.directory = Some(PathBuf::from(v));
        } else {
            return Err(ParseError::UnknownArgument(arg.clone()));
        }
    }
    Ok(args)
}

/// A subprocess invocation recorded as data for the caller to execute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub program: PathBuf,
    pub args: Vec<String>,
}

/// Command that runs `scripts/<script>.py` inside the Blender binary in
/// `blender_directory`, headless with factory startup, exiting 1 on a
/// Python error. `scripts_dir` is this tool's own `scripts/` folder.
pub fn run_script_command(blender_directory: &Path, scripts_dir: &Path, script: &str) -> Command {
    let python = scripts_dir.join(format!("{script}.py"));
    Command {
        program: blender_directory.join("blender"),
        args: vec![
            "-b".into(),
            "--factory-startup".into(),
            "--python-exit-code".into(),
            "1".into(),
            "--python".into(),
            python.to_string_lossy().into_owned(),
        ],
    }
}

/// Outcome of a probe run: success is exactly exit code 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptResult {
    pub success: bool,
    pub stderr: String,
}

pub fn script_result(returncode: i32, stderr: String) -> ScriptResult {
    ScriptResult { success: returncode == 0, stderr }
}

/// Base behaviour of the release test cases: run one probe script and
/// turn a failure into an assertion message carrying the stderr output.
/// `run` is the caller's subprocess closure.
pub fn check_script<F>(script: &str, run: F) -> Result<(), String>
where
    F: FnOnce(&str) -> ScriptResult,
{
    let result = run(script);
    if result.success {
        Ok(())
    } else {
        Err(format!(
            "Failed to run script {script} in Blender.\nError output:\n{}",
            result.stderr
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn v(xs: &[&str]) -> Vec<String> { xs.iter().map(|s| s.to_string()).collect() }

    #[test]
    fn slicing() {
        let (a, b) = slice_command_line_arguments(&v(&["prog", "-v", "--", "--directory", "x"]));
        assert_eq!(a, v(&["prog", "-v"]));
        assert_eq!(b, v(&["--directory", "x"]));
        let (a, b) = slice_command_line_arguments(&v(&["prog"]));
        assert_eq!(a, v(&["prog"]));
        assert!(b.is_empty());
    }

    #[test]
    fn parsing() {
        let a = parse_arguments(&v(&["--directory=rel", "--sanitizer-build"])).unwrap();
        assert_eq!(a.directory, Some(PathBuf::from("rel")));
        assert!(a.is_sanitizer_build);
        assert!(parse_arguments(&v(&["--nope"])).is_err());
        assert!(parse_arguments(&v(&["--directory"])).is_err());
    }

    #[test]
    fn command_shape() {
        let c = run_script_command(Path::new("/rel"), Path::new("/tools/scripts"), "numpy_import");
        assert_eq!(c.program, PathBuf::from("/rel/blender"));
        assert_eq!(c.args.last().unwrap(), "/tools/scripts/numpy_import.py");
        assert!(check_script("s", |_| script_result(1, "boom".into())).is_err());
        assert!(check_script("s", |_| script_result(0, String::new())).is_ok());
    }
}
