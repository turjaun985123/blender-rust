//! Rust conversion of upstream Blender tool `tools/utils_ide/qtcreator/externaltools/qtc_blender_diffusion.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_ide/qtcreator/externaltools/qtc_blender_diffusion.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 51;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: git subprocess queries and browser opening recorded as actions, not executed";

pub const BASE_URL: &str = "https://developer.blender.org/diffusion/B/browse";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// `git rev-parse --symbolic-full-name --abbrev-ref @{u}` in `cwd`.
    GitUpstreamBranch { cwd: String },
    /// `git rev-parse --show-toplevel` in `cwd`.
    GitTopLevel { cwd: String },
    Print(String),
    OpenBrowser(String),
}

/// Branch name is the last `/`-separated component of the upstream ref.
pub fn branch_name(upstream_output: &str) -> &str {
    upstream_output.trim_end().rsplit('/').next().unwrap_or("")
}

/// Path of `file` relative to `toplevel` (lexical, `/`-separated).
pub fn relpath(file: &str, toplevel: &str) -> String {
    let f: Vec<&str> = file.split('/').filter(|s| !s.is_empty()).collect();
    let t: Vec<&str> = toplevel.trim_end().split('/').filter(|s| !s.is_empty()).collect();
    let mut common = 0;
    while common < f.len() && common < t.len() && f[common] == t[common] { common += 1; }
    let mut parts: Vec<&str> = vec![".."; t.len() - common];
    parts.extend_from_slice(&f[common..]);
    parts.join("/")
}

pub fn diffusion_url(branch: &str, filepath: &str, row: &str) -> String {
    format!("{BASE_URL}/{branch}/{filepath}${row}")
}

/// Plan for `qtc_blender_diffusion.py [--browse] <file> <row>`.
pub fn plan(args: &[String], upstream: &str, toplevel: &str) -> Vec<Action> {
    let (file, row) = (&args[args.len() - 2], &args[args.len() - 1]);
    let dirname = file.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_default();
    let url = diffusion_url(branch_name(upstream), &relpath(file, toplevel), row);
    let mut actions = vec![
        Action::GitUpstreamBranch { cwd: dirname.clone() },
        Action::GitTopLevel { cwd: dirname },
        Action::Print(url.clone()),
    ];
    if args.iter().any(|a| a == "--browse") { actions.push(Action::OpenBrowser(url)); }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn url() {
        assert_eq!(branch_name("origin/main\n"), "main");
        assert_eq!(relpath("/repo/source/a.c", "/repo"), "source/a.c");
        assert!(diffusion_url("main", "source/a.c", "42").ends_with("/main/source/a.c$42"));
    }
}
