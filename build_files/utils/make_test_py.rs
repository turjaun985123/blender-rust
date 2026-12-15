//! make test: run ctest in the build dir, logging into tests/.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/utils/make_test.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 64;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: ctest execution recorded as an action";


/// A recorded side effect (execution is the caller's job).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    RunCommand { argv: Vec<String>, env: Vec<(String, String)> },
    ReadFile { path: String },
    WriteFile { path: String },
    RemovePath { path: String },
    CopyTree { from: String, to: String },
    MakeDir { path: String },
    Print { text: String },
    PrintError { text: String },
}
/// One function declared by the original script.
#[derive(Clone, Copy, Debug)]
pub struct DeclaredFunction { pub name: &'static str, pub args: &'static str }
pub const FUNCTIONS: &[DeclaredFunction] = &[
    DeclaredFunction { name: "parse_arguments", args: "" },
    DeclaredFunction { name: "main", args: "" },
];
pub const CLASSES: &[&str] = &[

];
pub const CLI_ARGUMENTS: &[&str] = &[
    "--ctest-command",
    "--git-command",
    "--config",
    "build_directory",
];
pub fn declares(name: &str) -> bool { FUNCTIONS.iter().any(|f| f.name == name) }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Args {
    pub ctest_command: String,
    pub git_command: String,
    pub config: String,
    pub build_directory: String,
}
impl Default for Args {
    fn default() -> Self {
        Self { ctest_command: "ctest".into(), git_command: "git".into(),
               config: String::new(), build_directory: String::new() }
    }
}
pub fn parse_arguments(argv: &[String]) -> Args {
    let mut args = Args::default();
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--ctest-command" => if let Some(v) = it.next() { args.ctest_command = v.clone(); },
            "--git-command" => if let Some(v) = it.next() { args.git_command = v.clone(); },
            "--config" => if let Some(v) = it.next() { args.config = v.clone(); },
            other if !other.starts_with('-') => args.build_directory = other.into(),
            _ => {}
        }
    }
    args
}
/// Missing-tool errors, checked ctest first, then git.
pub fn missing_tool_error(ctest_missing: bool, git_missing: bool) -> Option<&'static str> {
    if ctest_missing {
        Some("ctest not found, can't run tests")
    } else if git_missing {
        Some("git not found, can't run tests")
    } else {
        None
    }
}
pub fn tests_log_name(config: &str) -> String {
    if config.is_empty() { "log.txt".into() } else { format!("log_{}.txt", config) }
}
/// The ctest command line (run inside the build directory).
pub fn ctest_command(args: &Args) -> Vec<String> {
    let mut cmd = vec![args.ctest_command.clone(), ".".into(),
                       "--output-on-failure".into()];
    if !args.config.is_empty() {
        cmd.push("-C".into());
        cmd.push(args.config.clone());
    }
    cmd.push("-O".into());
    cmd.push(format!("tests/{}", tests_log_name(&args.config)));
    cmd
}
pub fn plan(args: &Args) -> Vec<Action> {
    vec![
        Action::MakeDir { path: format!("{}/tests",
            args.build_directory.trim_end_matches('/')) },
        Action::RunCommand { argv: ctest_command(args), env: Vec::new() },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_consistent() {
        for f in FUNCTIONS { assert!(declares(f.name)); }
    }
}
