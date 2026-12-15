//! Merge or rebase Blender main into a branch in three steps, so the
//! clang-format commits merge automatically. Converted from upstream
//! Blender `tools/utils/blender_merge_format_changes.py`
//! (GPL-2.0-or-later). Every git/make subprocess is recorded as an
//! action in a plan; nothing is executed here.

pub const ORIGINAL_PATH: &str = "tools/utils/blender_merge_format_changes.py";
pub const ORIGINAL_LINES: u32 = 127;
pub const STATUS: &str =
    "written-partial: git merge/rebase/format subprocess sequence recorded as an action plan, not executed";

/// The three clang-format commits, handled as a single block.
pub const FORMAT_COMMITS: &[&str] = &[
    "e12c08e8d170b7ca40f204a5b0423c23a9fbc2c1",
    "91a9cd0a94000047248598394c41ac30f893f147",
    "3076d95ba441cd32706a27d18922a30f8fd28b8a",
];

pub fn pre_format_commit() -> String {
    format!("{}~1", FORMAT_COMMITS[0])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Rebase,
    Merge,
}

impl Mode {
    pub fn name(&self) -> &'static str {
        match self {
            Mode::Rebase => "rebase",
            Mode::Merge => "merge",
        }
    }
    /// Recursive merge options; note rebase reverses theirs/ours.
    pub fn recursive_options(&self) -> &'static str {
        match self {
            Mode::Rebase => "-Xignore-all-space -Xtheirs",
            Mode::Merge => "-Xignore-all-space -Xours",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub mode: Option<Mode>,
    pub base_branch: String,
}

pub fn parse_args(argv: &[String]) -> Args {
    let mut args = Args {
        mode: None,
        base_branch: "main".to_string(),
    };
    if argv.len() >= 2 {
        match argv[1].as_str() {
            "--rebase" => args.mode = Some(Mode::Rebase),
            "--merge" => args.mode = Some(Mode::Merge),
            _ => {}
        }
        if argv.len() == 4 && argv[2] == "--base_branch" {
            args.base_branch = argv[3].clone();
        }
    }
    args
}

pub fn usage_text() -> String {
    [
        "Merge or rebase Blender main (or another base branch) into a branch in 3 steps,",
        "to automatically merge clang-format changes.",
        "",
        "  --rebase     Perform equivalent of 'git rebase main'",
        "  --merge      Perform equivalent of 'git merge main'",
        "",
        "Optional arguments:",
        "  --base_branch <branch name>  Use given branch instead of main",
        "                               (assuming that base branch has already been updated",
        "                                and has the initial clang-format commit).",
    ]
    .join("\n")
        + "\n"
}

/// Queries the original ran before acting (recorded actions).
pub fn preflight_actions() -> Vec<Vec<String>> {
    vec![
        vec!["git".into(), "rev-parse".into(), "--show-superproject-working-tree".into()],
        vec!["git".into(), "rev-parse".into(), "--git-path".into(), "rebase-merge".into()],
        vec!["git".into(), "rev-parse".into(), "--git-path".into(), "rebase-apply".into()],
        vec!["git".into(), "rev-parse".into(), "--git-path".into(), "MERGE_HEAD".into()],
        vec![
            "git".into(),
            "status".into(),
            "--porcelain".into(),
            "--untracked-files=no".into(),
        ],
    ]
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preflight {
    pub root_path: String,
    pub cwd: String,
    pub rebase_merge_exists: bool,
    pub rebase_apply_exists: bool,
    pub merge_head_exists: bool,
    pub uncommitted_changes: String,
}

/// Validate preconditions; returns the abort message, if any.
pub fn check_preflight(state: &Preflight) -> Option<&'static str> {
    if state.root_path != state.cwd {
        return Some("BLENDER MERGE: must run from blender repository root directory");
    }
    if state.rebase_merge_exists || state.rebase_apply_exists || state.merge_head_exists {
        return Some("BLENDER MERGE: rebase or merge in progress, complete it first");
    }
    if !state.uncommitted_changes.is_empty() {
        return Some("BLENDER MERGE: detected uncommitted changes, cannot run");
    }
    None
}

/// `git <mode>` command prefix, with merge commit message for merges.
pub fn mode_cmd(mode: Mode, base_branch: &str, branch: &str) -> String {
    match mode {
        Mode::Rebase => "rebase".to_string(),
        Mode::Merge => format!("merge --no-edit -m \"Merge '{base_branch}' into '{branch}'\""),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Run shell command; on non-zero exit, print message and stop
    /// returning the exit code.
    RunOrAbort { command: String, abort_message: String },
    /// Run shell command, ignoring its exit code.
    Run { command: String },
    /// Final step: message depends on exit code, which is returned.
    RunFinal { command: String, ok_message: String, fail_message: String },
}

/// Build the three-step plan. The caller supplies facts gathered from
/// the recorded queries: whether the pre-format / format commits are
/// already ancestors of HEAD, the changed paths after the format
/// merge, the commit count since the format commit, and platform.
pub struct PlanInputs<'a> {
    pub mode: Mode,
    pub base_branch: &'a str,
    pub branch: &'a str,
    pub pre_format_is_ancestor: bool,
    pub format_is_ancestor: bool,
    pub changed_paths: &'a str,
    pub commits_since_format: i64,
    pub is_windows: bool,
}

pub fn build_plan(inputs: &PlanInputs) -> Vec<Step> {
    let mode = inputs.mode;
    let cmd = mode_cmd(mode, inputs.base_branch, inputs.branch);
    let mut steps = Vec::new();

    // Step 1: rebase/merge up to the clang-format commit.
    steps.push(Step::Run {
        command: format!("git merge-base --is-ancestor {} HEAD", pre_format_commit()),
    });
    if !inputs.pre_format_is_ancestor {
        steps.push(Step::RunOrAbort {
            command: format!("git {cmd} {}", pre_format_commit()),
            abort_message: format!(
                "BLENDER MERGE: resolve conflicts, complete {} and run again",
                mode.name()
            ),
        });
    }

    // Step 2: the clang-format commits themselves.
    steps.push(Step::Run {
        command: format!(
            "git merge-base --is-ancestor {} HEAD",
            FORMAT_COMMITS[FORMAT_COMMITS.len() - 1]
        ),
    });
    if !inputs.format_is_ancestor {
        steps.push(Step::Run {
            command: format!(
                "git {cmd} {} {}",
                mode.recursive_options(),
                FORMAT_COMMITS[FORMAT_COMMITS.len() - 1]
            ),
        });
        steps.push(Step::Run {
            command: format!(
                "git --no-pager diff --name-only {}",
                FORMAT_COMMITS[FORMAT_COMMITS.len() - 1]
            ),
        });
        let paths = inputs.changed_paths.replace('\n', " ");
        if inputs.is_windows && paths.len() > 8000 {
            // Windows command line limit.
            steps.push(Step::Run {
                command: "make format".to_string(),
            });
        } else {
            steps.push(Step::Run {
                command: format!("make format PATHS=\"{paths}\""),
            });
        }
        steps.push(Step::Run {
            command: "git add -u".to_string(),
        });
        steps.push(Step::Run {
            command: format!(
                "git rev-list --count {}..HEAD",
                FORMAT_COMMITS[FORMAT_COMMITS.len() - 1]
            ),
        });
        if inputs.commits_since_format == 1 || mode == Mode::Merge {
            steps.push(Step::Run {
                command: "git commit --amend --no-edit".to_string(),
            });
        } else {
            steps.push(Step::Run {
                command: "git commit -m \"Cleanup: apply clang format\"".to_string(),
            });
        }
    }

    // Step 3: remaining commits.
    steps.push(Step::RunFinal {
        command: format!("git {cmd} {}", inputs.base_branch),
        ok_message: "BLENDER MERGE: done".to_string(),
        fail_message: format!(
            "BLENDER MERGE: resolve conflicts, complete {} and you're done",
            mode.name()
        ),
    });
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_and_options() {
        let args = parse_args(&[
            "prog".into(),
            "--rebase".into(),
            "--base_branch".into(),
            "blender-v4.2-release".into(),
        ]);
        assert_eq!(args.mode, Some(Mode::Rebase));
        assert_eq!(args.base_branch, "blender-v4.2-release");
        assert_eq!(Mode::Merge.recursive_options(), "-Xignore-all-space -Xours");
        assert_eq!(parse_args(&["prog".into()]).mode, None);
    }

    #[test]
    fn plan_three_steps() {
        let plan = build_plan(&PlanInputs {
            mode: Mode::Merge,
            base_branch: "main",
            branch: "feature",
            pre_format_is_ancestor: false,
            format_is_ancestor: false,
            changed_paths: "a.c\nb.c",
            commits_since_format: 3,
            is_windows: false,
        });
        let commands: Vec<String> = plan
            .iter()
            .map(|s| match s {
                Step::Run { command }
                | Step::RunOrAbort { command, .. }
                | Step::RunFinal { command, .. } => command.clone(),
            })
            .collect();
        assert!(commands.iter().any(|c| c.contains("make format PATHS=\"a.c b.c\"")));
        assert!(commands.iter().any(|c| c == "git commit --amend --no-edit"));
        assert!(commands.last().unwrap().contains("Merge 'main' into 'feature'"));
    }

    #[test]
    fn preflight_aborts() {
        let state = Preflight {
            root_path: "/repo".into(),
            cwd: "/elsewhere".into(),
            rebase_merge_exists: false,
            rebase_apply_exists: false,
            merge_head_exists: false,
            uncommitted_changes: String::new(),
        };
        assert!(check_preflight(&state).unwrap().contains("repository root"));
    }
}
