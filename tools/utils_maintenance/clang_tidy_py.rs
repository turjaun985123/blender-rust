//! Rust conversion of upstream Blender tool `tools/utils_maintenance/clang_tidy.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_maintenance/clang_tidy.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 248;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: git subprocess listing and clang-tidy subprocess pool recorded as actions, not executed";

pub const EXTENSIONS: &[&str] = &[
    ".c", ".cc", ".cpp", ".cxx", ".h", ".hh", ".hpp", ".hxx", ".m", ".mm",
];

pub const CONFIG_SAFE: &str = "\nChecks: >\n  -*,\n  \
    modernize-min-max-use-initializer-list,\n  modernize-redundant-void-arg,\n  \
    modernize-use-bool-literals,\n  modernize-use-nullptr,\n  \
    modernize-use-override,\n  modernize-use-starts-ends-with,\n  \
    readability-braces-around-statements,\n  readability-container-contains,\n  \
    readability-duplicate-include,\n  readability-qualified-auto,\n  \
    readability-redundant-inline-specifier\n";

pub const CONFIG_UNSAFE: &str = "\nChecks: >\n  -*,\n  \
    modernize-deprecated-headers,\n  modernize-use-equals-default,\n  \
    modernize-use-ranges,\n  modernize-use-using,\n  \
    readability-redundant-casting,\n  readability-use-std-min-max\n";

pub const CONFIG_CONST: &str = "\nChecks: >\n  -*,\n  \
    misc-const-correctness,\n  readability-non-const-parameter,\n\nCheckOptions:\n  \
    - key: misc-const-correctness.WarnPointersAsPointers\n    value: 1\n  \
    - key: misc-const-correctness.TransformPointersAsPointers\n    value: 1\n";

pub const CONFIG_INCLUDES: &str = "\nChecks: >\n  -*,\n  \
    misc-include-cleaner\n\nCheckOptions:\n  \
    - key: misc-include-cleaner.MissingIncludes\n    value: 0\n  \
    - key: misc-include-cleaner.UnusedIncludes\n    value: 1\n";

/// Config name -> inline config text (`complete` uses the repo config).
pub fn config_for(name: &str) -> Option<Option<&'static str>> {
    match name {
        "complete" => Some(None),
        "safe" => Some(Some(CONFIG_SAFE)),
        "unsafe" => Some(Some(CONFIG_UNSAFE)),
        "const" => Some(Some(CONFIG_CONST)),
        "includes" => Some(Some(CONFIG_INCLUDES)),
        _ => None,
    }
}

pub const CONFIG_NAMES: &[&str] = &["complete", "safe", "unsafe", "const", "includes"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    RunCapture { argv: Vec<String>, cwd: String },
    /// clang-tidy for one file; output suppressed when fixing.
    ClangTidy { argv: Vec<String>, cwd: String, quiet_output: bool },
    Print(String),
    Stderr(String),
    Exit(i32),
}

pub fn source_files_from_git_command(paths: &[String]) -> Vec<String> {
    let mut cmd: Vec<String> =
        ["git", "ls-tree", "-r", "HEAD"].iter().map(|s| s.to_string()).collect();
    cmd.extend(paths.iter().cloned());
    cmd.push("--name-only".into());
    cmd.push("-z".into());
    cmd
}

pub fn filter_source_files(files: &[String]) -> Vec<String> {
    files.iter().filter(|f| !f.is_empty())
        .filter(|f| EXTENSIONS.iter().any(|e| f.ends_with(e)))
        .cloned().collect()
}

pub fn process_file_command(file_path: &str, tidy_config: Option<&str>,
                            fix: bool, compile_commands_dir: &str) -> Vec<String> {
    let mut cmd = vec!["clang-tidy".to_string(), "-p".into(),
                       compile_commands_dir.to_string()];
    if let Some(config) = tidy_config {
        cmd.push(format!("--config={config}"));
    }
    if fix { cmd.push("--fix".into()); }
    cmd.push("--quiet".into());
    cmd.push(file_path.to_string());
    cmd
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub command: String,
    pub config: String,
    pub compile_commands_dir: String,
    pub paths: Vec<String>,
}

pub fn argparse_create(args: &[String], base_dir: &str) -> Result<Args, String> {
    let mut parsed = Args {
        command: String::new(), config: "complete".into(),
        compile_commands_dir: base_dir.to_string(), paths: Vec::new(),
    };
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if let Some(v) = arg.strip_prefix("--config=") {
            parsed.config = v.to_string();
        } else if let Some(v) = arg.strip_prefix("--compile-commands-dir=") {
            parsed.compile_commands_dir = v.to_string();
        } else if arg == "--config" {
            i += 1;
            parsed.config = args.get(i).cloned().ok_or("--config requires a value")?;
        } else if arg == "--compile-commands-dir" {
            i += 1;
            parsed.compile_commands_dir = args.get(i).cloned()
                .ok_or("--compile-commands-dir requires a value")?;
        } else if arg == "--" {
            parsed.paths.extend(args[i + 1..].iter().cloned());
            break;
        } else if parsed.command.is_empty() {
            parsed.command = arg.clone();
        } else {
            parsed.paths.push(arg.clone());
        }
        i += 1;
    }
    if parsed.command != "check" && parsed.command != "fix" {
        return Err("command must be 'check' or 'fix'".into());
    }
    if config_for(&parsed.config).is_none() {
        return Err(format!("invalid --config: {}", parsed.config));
    }
    if parsed.paths.is_empty() { return Err("paths are required".into()); }
    Ok(parsed)
}

pub fn plan(args: &Args, base_dir: &str, compile_commands_exists: bool,
            files: &[String]) -> Vec<Action> {
    let compile_commands = format!("{}/compile_commands.json", args.compile_commands_dir);
    if !compile_commands_exists {
        return vec![
            Action::Stderr(format!("Error: {compile_commands} not found\n")),
            Action::Stderr("Enable CMAKE_EXPORT_COMPILE_COMMANDS or use \
                            --compile-commands-dir=/build/dir/\n".into()),
            Action::Exit(1),
        ];
    }
    if args.command == "fix" && args.config == "complete" {
        return vec![Action::Stderr(
            "The 'complete' configuration cannot be used with the 'fix' command.".into())];
    }
    let files = filter_source_files(files);
    if files.is_empty() {
        return vec![Action::Print("No files found to process.".into())];
    }
    let fix = args.command == "fix";
    let config = config_for(&args.config).unwrap_or(None);
    let total = files.len();
    let mut actions: Vec<Action> = files.iter().enumerate().flat_map(|(i, file)| {
        vec![
            Action::Print(format!("[{}/{total}] {file}", i + 1)),
            Action::ClangTidy {
                argv: process_file_command(file, config, fix, &args.compile_commands_dir),
                cwd: base_dir.to_string(),
                quiet_output: fix,
            },
        ]
    }).collect();
    actions.push(Action::Print("\nDone.".into()));
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn command_and_args() {
        let cmd = process_file_command("a.c", Some(CONFIG_SAFE), true, "/build");
        assert!(cmd.contains(&"--fix".to_string()));
        assert!(cmd.iter().any(|a| a.starts_with("--config=")));
        let args = argparse_create(
            &["fix".into(), "--config=safe".into(), "--".into(), "source".into()],
            "/repo").unwrap();
        assert_eq!(args.paths, vec!["source"]);
        assert!(CONFIG_SAFE.contains("modernize-use-nullptr"));
    }
}
