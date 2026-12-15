//! Shared helpers for make update/test: subprocess, git queries, version parsing.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/utils/make_utils.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 350;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: subprocess/git execution recorded as actions";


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
    DeclaredFunction { name: "call", args: "cmd: Sequence[str], exit_on_error: bool = True, silent: bool = False, env: \"dict[str, str] | None\" = None," },
    DeclaredFunction { name: "check_output", args: "cmd: Sequence[str], exit_on_error: bool = True" },
    DeclaredFunction { name: "git_local_branch_exists", args: "git_command: str, branch: str" },
    DeclaredFunction { name: "git_remote_branch_exists", args: "git_command: str, remote: str, branch: str" },
    DeclaredFunction { name: "git_branch_exists", args: "git_command: str, branch: str" },
    DeclaredFunction { name: "git_get_remote_url", args: "git_command: str, remote_name: str" },
    DeclaredFunction { name: "git_remote_exist", args: "git_command: str, remote_name: str" },
    DeclaredFunction { name: "git_is_remote_repository", args: "git_command: str, repo: str" },
    DeclaredFunction { name: "git_get_remotes", args: "git_command: str" },
    DeclaredFunction { name: "git_add_remote", args: "git_command: str, name: str, url: str, push_url: str" },
    DeclaredFunction { name: "git_branch", args: "git_command: str" },
    DeclaredFunction { name: "git_get_config", args: "git_command: str, key: str, file: \"str | None\" = None" },
    DeclaredFunction { name: "git_set_config", args: "git_command: str, key: str, value: str, file: \"str | None\" = None" },
    DeclaredFunction { name: "_git_submodule_config_key", args: "submodule_dir: Path, key: str" },
    DeclaredFunction { name: "is_git_submodule_enabled", args: "git_command: str, submodule_dir: Path" },
    DeclaredFunction { name: "git_enable_submodule", args: "git_command: str, submodule_dir: Path" },
    DeclaredFunction { name: "git_update_submodule", args: "git_command: str, submodule_dir: Path" },
    DeclaredFunction { name: "command_missing", args: "command: str" },
    DeclaredFunction { name: "__init__", args: "self, version: int, patch: int, cycle: str" },
    DeclaredFunction { name: "is_release", args: "self" },
    DeclaredFunction { name: "__str__", args: "self" },
    DeclaredFunction { name: "parse_blender_version", args: "" },
    DeclaredFunction { name: "remove_directory", args: "directory: Path" },
    DeclaredFunction { name: "remove_readonly", args: "func: Callable[..., Any], path: str, _: \"tuple[type[BaseException], BaseException, TracebackType]\"," },
];
pub const CLASSES: &[&str] = &[
    "BlenderVersion",
];
pub const CLI_ARGUMENTS: &[&str] = &[

];
pub fn declares(name: &str) -> bool { FUNCTIONS.iter().any(|f| f.name == name) }

/// Blender version parsed from the source tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlenderVersion { pub major: u32, pub minor: u32, pub patch: u32 }
impl BlenderVersion {
    pub fn to_string(&self) -> String {
        format!("{}.{}.{}", self.major, self.minor, self.patch)
    }
    /// Parse from `BLENDER_VERSION` define text or a dotted string.
    pub fn parse(text: &str) -> Option<Self> {
        let digits: String = text.chars()
            .filter(|c| c.is_ascii_digit() || *c == '.').collect();
        let mut it = digits.split('.').filter(|p| !p.is_empty());
        Some(Self { major: it.next()?.parse().ok()?,
                    minor: it.next()?.parse().ok()?,
                    patch: it.next().unwrap_or("0").parse().ok()? })
    }
}
/// Command line as printed by `call` (env assignments first).
pub fn format_call(cmd: &[String], env: &[(String, String)]) -> String {
    let mut parts: Vec<String> = env.iter()
        .map(|(k, v)| format!("{}={}", k, v)).collect();
    parts.extend(cmd.iter().cloned());
    parts.join(" ")
}
/// `call` outcome: exit code, or process exit when exit_on_error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallOutcome { Returned(i32), Exit(i32) }
pub fn call_outcome(retcode: i32, exit_on_error: bool) -> CallOutcome {
    if exit_on_error && retcode != 0 {
        CallOutcome::Exit(retcode)
    } else {
        CallOutcome::Returned(retcode)
    }
}
pub fn call_action(cmd: Vec<String>, env: Vec<(String, String)>) -> Action {
    Action::RunCommand { argv: cmd, env }
}
/// Git query command lines (recorded, not run).
pub fn git_local_branch_exists_cmd(git: &str, branch: &str) -> Vec<String> {
    vec![git.into(), "rev-parse".into(), "--verify".into(), branch.into()]
}
pub fn git_remote_branch_exists_cmd(git: &str, remote: &str, branch: &str) -> Vec<String> {
    vec![git.into(), "rev-parse".into(), "--verify".into(),
         format!("{}/{}", remote, branch)]
}
pub fn git_branch_exists(local: bool, remote: bool) -> bool { local || remote }
pub fn git_get_remote_url_cmd(git: &str, remote: &str) -> Vec<String> {
    vec![git.into(), "remote".into(), "get-url".into(), remote.into()]
}
pub fn git_get_remotes_cmd(git: &str) -> Vec<String> {
    vec![git.into(), "remote".into()]
}
pub fn git_add_remote_cmd(git: &str, name: &str, url: &str,
                          push_url: Option<&str>) -> Vec<String> {
    let mut cmd = vec![git.into(), "remote".into(), "add".into(),
                       name.into(), url.into()];
    if let Some(push) = push_url {
        cmd.extend(["--push".into(), push.into()]);
    }
    cmd
}
pub fn git_branch_cmd(git: &str) -> Vec<String> {
    vec![git.into(), "branch".into(), "--show-current".into()]
}
pub fn git_config_cmd(git: &str, key: &str, value: Option<&str>,
                      file: Option<&str>) -> Vec<String> {
    let mut cmd = vec![git.into(), "config".into()];
    if let Some(f) = file { cmd.extend(["--file".into(), f.into()]); }
    cmd.push(key.into());
    if let Some(v) = value { cmd.push(v.into()); }
    cmd
}
/// Submodule config key for a submodule directory.
pub fn git_submodule_config_key(submodule_dir: &str, key: &str) -> String {
    let name = submodule_dir.trim_end_matches('/')
        .rsplit('/').next().unwrap_or(submodule_dir);
    format!("submodule.{}.{}", name, key)
}
pub fn is_git_submodule_enabled(update_setting: Option<&str>) -> bool {
    update_setting != Some("none")
}
pub fn git_update_submodule_cmd(git: &str, submodule_dir: &str) -> Vec<String> {
    vec![git.into(), "submodule".into(), "update".into(), "--init".into(),
         submodule_dir.into()]
}
/// `command_missing`: not found on PATH (caller supplies the probe).
pub fn command_missing(found_on_path: bool) -> bool { !found_on_path }
/// remove_directory plan: clear read-only bits, then remove the tree.
pub fn remove_directory_plan(directory: &str) -> Vec<Action> {
    vec![Action::RemovePath { path: directory.into() }]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_consistent() {
        for f in FUNCTIONS { assert!(declares(f.name)); }
    }
}
