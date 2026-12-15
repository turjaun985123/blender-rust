//! make benchmark: update the benchmarks repo, init once, run the default profile.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/utils/make_benchmark.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 69;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: git/benchmark execution recorded as actions";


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
    "build_directory",
    "--git-command",
];
pub fn declares(name: &str) -> bool { FUNCTIONS.iter().any(|f| f.name == name) }

pub const BENCHMARKS_REPO: &str = "blender-benchmarks";
pub const BENCHMARKS_DIR: &str = "tests/benchmarks";
pub const BENCHMARKS_BRANCH: &str = "main";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Args { pub build_directory: String, pub git_command: String }
pub fn parse_arguments(argv: &[String]) -> Args {
    let mut args = Args { build_directory: String::new(), git_command: "git".into() };
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--git-command" => {
                if let Some(v) = it.next() { args.git_command = v.clone(); }
            }
            other if !other.starts_with('-') => args.build_directory = other.into(),
            _ => {}
        }
    }
    args
}
/// Recorded plan. `benchmark_dir_exists`/`bin_exists` are caller probes;
/// a missing bin dir is the original's exit-1 error.
pub fn plan(args: &Args, benchmark_dir_exists: bool,
            bin_exists: bool) -> Result<Vec<Action>, &'static str> {
    let mut actions = vec![Action::RunCommand {
        argv: vec![args.git_command.clone(), "checkout".into(),
                   BENCHMARKS_REPO.into(), BENCHMARKS_DIR.into(),
                   BENCHMARKS_BRANCH.into()],
        env: Vec::new() }];
    if !benchmark_dir_exists {
        if !bin_exists {
            return Err("blender `bin` directory not found, can't initialize benchmarks");
        }
        actions.push(Action::RunCommand {
            argv: vec!["./tests/performance/benchmark.py".into(), "init".into(),
                       "--blender".into(),
                       format!("{}/bin", args.build_directory.trim_end_matches('/'))],
            env: Vec::new() });
    }
    actions.push(Action::RunCommand {
        argv: vec!["./tests/performance/benchmark.py".into(), "run".into(),
                   "default".into()],
        env: Vec::new() });
    Ok(actions)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_consistent() {
        for f in FUNCTIONS { assert!(declares(f.name)); }
    }
}
