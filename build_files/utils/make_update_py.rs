//! make update: update Blender, submodules and precompiled libraries (LFS/floating checkouts).
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/utils/make_update.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 742;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: git/LFS/network execution recorded as actions";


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
    DeclaredFunction { name: "print_stage", args: "text: str" },
    DeclaredFunction { name: "parse_arguments", args: "" },
    DeclaredFunction { name: "get_blender_git_root", args: "args: argparse.Namespace" },
    DeclaredFunction { name: "get_effective_platform", args: "args: argparse.Namespace" },
    DeclaredFunction { name: "get_effective_architecture", args: "args: argparse.Namespace" },
    DeclaredFunction { name: "get_submodule_directories", args: "args: argparse.Namespace" },
    DeclaredFunction { name: "ensure_git_lfs", args: "args: argparse.Namespace" },
    DeclaredFunction { name: "switch_blender_git_remotes", args: "args: argparse.Namespace" },
    DeclaredFunction { name: "prune_stale_files", args: "args: argparse.Namespace" },
    DeclaredFunction { name: "initialize_precompiled_libraries", args: "args: argparse.Namespace" },
    DeclaredFunction { name: "git_update_skip", args: "args: argparse.Namespace, check_remote_exists: bool = True" },
    DeclaredFunction { name: "use_upstream_workflow", args: "args: argparse.Namespace" },
    DeclaredFunction { name: "work_tree_update_upstream_workflow", args: "args: argparse.Namespace, use_fetch: bool = True" },
    DeclaredFunction { name: "work_tree_update", args: "args: argparse.Namespace, use_fetch: bool = True" },
    DeclaredFunction { name: "blender_update", args: "args: argparse.Namespace" },
    DeclaredFunction { name: "blender_lfs_update", args: "args: argparse.Namespace" },
    DeclaredFunction { name: "resolve_external_url", args: "blender_url: str, repo_name: str" },
    DeclaredFunction { name: "external_script_copy_old_submodule_over", args: "args: argparse.Namespace, directory: Path, old_submodules_dir: Path," },
    DeclaredFunction { name: "floating_checkout_initialize_if_needed", args: "args: argparse.Namespace, repo_name: str, directory: Path, old_submodules_dir: \"Path | None\" = None," },
    DeclaredFunction { name: "floating_checkout_add_origin_if_needed", args: "args: argparse.Namespace, repo_name: str, directory: Path," },
    DeclaredFunction { name: "floating_checkout_update", args: "args: argparse.Namespace, repo_name: str, directory: Path, branch: \"str | None\", old_submodules_dir: \"Path | None\" = None, only_update: bool = False," },
    DeclaredFunction { name: "floating_libraries_update", args: "args: argparse.Namespace, branch: \"str | None\"" },
    DeclaredFunction { name: "add_submodule_push_url", args: "args: argparse.Namespace" },
    DeclaredFunction { name: "submodules_lib_update", args: "args: argparse.Namespace, branch: \"str | None\"" },
    DeclaredFunction { name: "lfs_fallback_setup", args: "args: argparse.Namespace" },
    DeclaredFunction { name: "main", args: "" },
];
pub const CLASSES: &[&str] = &[

];
pub const CLI_ARGUMENTS: &[&str] = &[
    "--no-libraries",
    "--no-blender",
    "--no-lfs-fallback",
    "--git-command",
    "--architecture",
    "--prune-destructive",
    "--use-tests",
    "--no-submodules",
    "--use-linux-libraries",
];
pub fn declares(name: &str) -> bool { FUNCTIONS.iter().any(|f| f.name == name) }

pub fn print_stage(text: &str) -> String {
    format!("\n{}\n{}\n", text, "=".repeat(text.len()))
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Args {
    pub no_libraries: bool,
    pub no_blender: bool,
    pub no_lfs_fallback: bool,
    pub git_command: String,
    pub architecture: Option<String>,
    pub prune_destructive: bool,
    // Deprecated, suppressed in help, kept for compatibility.
    pub use_tests: bool,
    pub no_submodules: bool,
    pub use_linux_libraries: bool,
}
impl Default for Args {
    fn default() -> Self {
        Self { no_libraries: false, no_blender: false, no_lfs_fallback: false,
               git_command: "git".into(), architecture: None,
               prune_destructive: false, use_tests: false,
               no_submodules: false, use_linux_libraries: false }
    }
}
pub const ARCHITECTURE_CHOICES: &[&str] = &["x86_64", "amd64", "arm64"];
pub fn parse_arguments(argv: &[String]) -> Args {
    let mut args = Args::default();
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--no-libraries" => args.no_libraries = true,
            "--no-blender" => args.no_blender = true,
            "--no-lfs-fallback" => args.no_lfs_fallback = true,
            "--prune-destructive" => args.prune_destructive = true,
            "--use-tests" => args.use_tests = true,
            "--no-submodules" => args.no_submodules = true,
            "--use-linux-libraries" => args.use_linux_libraries = true,
            "--git-command" => if let Some(v) = it.next() { args.git_command = v.clone(); },
            "--architecture" => args.architecture = it.next().cloned(),
            _ => {}
        }
    }
    args
}
/// Normalized platform name: linux / macos / windows.
pub fn effective_platform(sys_platform: &str) -> Option<&'static str> {
    match sys_platform {
        "darwin" => Some("macos"),
        "win32" => Some("windows"),
        "linux" => Some("linux"),
        _ => None,
    }
}
/// Normalized architecture: x64 / arm64 (ARM64 in the version string
/// catches x86_64 Python running on ARM64 Windows).
pub fn effective_architecture(requested: Option<&str>, platform_version: &str,
                              machine: &str) -> String {
    let arch = match requested {
        Some(a) => a.to_lowercase(),
        None if platform_version.contains("ARM64") => "arm64".into(),
        None => machine.to_lowercase(),
    };
    match arch.as_str() {
        "x86_64" | "amd64" => "x64".into(),
        other => other.into(),
    }
}
/// Precompiled-libraries repository/directory name for a platform+arch.
pub fn libraries_dir_name(platform: &str, arch: &str) -> String {
    format!("{}_{}", platform, arch)
}
/// External (non-Blender-org) remote URL resolution: same host/path
/// shape, repository name swapped.
pub fn resolve_external_url(blender_url: &str, repo_name: &str) -> String {
    match blender_url.rfind('/') {
        Some(i) => format!("{}/{}", &blender_url[..i], repo_name),
        None => repo_name.into(),
    }
}
/// Whether the upstream workflow (fetch + rebase-style update) applies:
/// only when the checkout tracks the upstream remote.
pub fn use_upstream_workflow(has_upstream_remote: bool,
                             branch_tracks_upstream: bool) -> bool {
    has_upstream_remote && branch_tracks_upstream
}
/// Stages of a full update, honouring --no-blender/--no-libraries.
pub fn update_stages(args: &Args) -> Vec<&'static str> {
    let mut stages = Vec::new();
    if !args.no_blender { stages.push("blender"); }
    if !args.no_libraries { stages.push("libraries"); }
    if !args.no_lfs_fallback { stages.push("lfs-fallback"); }
    stages
}
/// Recorded git-root probe.
pub fn git_root_action(args: &Args) -> Action {
    Action::RunCommand { argv: vec![args.git_command.clone(), "rev-parse".into(),
        "--show-toplevel".into()], env: Vec::new() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_consistent() {
        for f in FUNCTIONS { assert!(declares(f.name)); }
    }
}
