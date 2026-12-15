//! Rust conversion of upstream Blender tool `tools/utils_maintenance/clang_format_paths.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_maintenance/clang_format_paths.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 287;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: git subprocess listing, clang-format subprocess pool, version probing and tab-expansion file writes recorded as actions, not executed";

pub const VERSION_MIN: (u32, u32, u32) = (22, 1, 7);
pub const VERSION_MAX_RECOMMENDED: (u32, u32, u32) = (22, 1, 7);
pub const CLANG_FORMAT_CMD: &str = "clang-format";
pub const EXTENSIONS: &[&str] = &[
    ".c", ".cc", ".cpp", ".cxx", ".h", ".hh", ".hpp", ".hxx",
    ".m", ".mm", ".osl", ".glsl", ".msl", ".metal",
];
pub const EXTENSIONS_ONLY_RETAB: &[&str] = &[".cmake", "CMakeLists.txt", ".sh"];
pub const IGNORE_FILES: &[&str] = &[];
pub const IGNORE_DIRECTORIES: &[&str] = &["intern/itasc"];
pub const DEFAULT_PATHS: &[&str] = &["intern", "source", "tests/gtests"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    RunCapture(Vec<String>),
    /// One pooled clang-format chunk.
    ClangFormatChunk(Vec<String>),
    WriteFile { path: String, contents: String },
    Print(String),
}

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

fn expand_tabs(line: &str, tabsize: usize) -> String {
    let mut out = String::new();
    let mut col = 0usize;
    for ch in line.chars() {
        if ch == '\t' {
            let n = tabsize - (col % tabsize);
            out.extend(std::iter::repeat_n(' ', n));
            col += n;
        } else { out.push(ch); col += 1; }
    }
    out
}

/// Leading tabs become two spaces each; the rest expands at width 4.
pub fn convert_tabs_in_text(data: &str) -> String {
    data.split_inclusive('\n').map(|line| {
        let stripped = line.trim_start_matches('\t');
        let d = line.len() - stripped.len();
        if d != 0 {
            format!("{}{}", "  ".repeat(d), expand_tabs(stripped, 4))
        } else {
            expand_tabs(line, 4)
        }
    }).collect()
}

/// Candidate command names, most specific first.
pub fn version_probe_commands() -> Vec<String> {
    vec![
        format!("clang-format-{}.{}.{}", VERSION_MIN.0, VERSION_MIN.1, VERSION_MIN.2),
        format!("clang-format-{}.{}", VERSION_MIN.0, VERSION_MIN.1),
        format!("clang-format-{}", VERSION_MIN.0),
        CLANG_FORMAT_CMD.to_string(),
    ]
}

pub fn parse_version_output(output: &str) -> Option<(u32, u32, u32)> {
    let token = output.split_whitespace()
        .find(|v| v.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false))?;
    let base = token.split('-').next().unwrap_or("");
    let mut nums = base.split('.').filter_map(|n| n.parse::<u32>().ok());
    Some((nums.next().unwrap_or(0), nums.next().unwrap_or(0), nums.next().unwrap_or(0)))
}

pub fn clang_format_file_command(cmd: &str, files: &[String]) -> Vec<String> {
    let mut argv = vec![cmd.to_string(), "-i".into(), "-verbose".into()];
    argv.extend(files.iter().cloned());
    argv
}

/// Chunk size used by the multiprocessing pool.
pub fn chunk_size(file_count: usize, cpu_count: usize) -> usize {
    let cpu = cpu_count.max(1);
    (file_count / cpu / 2).clamp(1, 32)
}

pub fn filter_files(files: &[String], extensions: &[&str]) -> Vec<String> {
    let ignore_prefixes: Vec<String> = IGNORE_DIRECTORIES.iter()
        .map(|p| format!("{}/", p.trim_end_matches('/'))).collect();
    files.iter()
        .filter(|f| extensions.iter().any(|e| f.ends_with(e)))
        .filter(|f| !IGNORE_FILES.contains(&f.as_str()))
        .filter(|f| !ignore_prefixes.iter().any(|p| f.starts_with(p.as_str())))
        .cloned().collect()
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Args {
    pub expand_tabs: bool,
    pub changed_only: bool,
    pub paths: Vec<String>,
}

pub fn argparse_create(args: &[String]) -> Args {
    let mut parsed = Args::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--expand-tabs" => parsed.expand_tabs = true,
            "--changed-only" => parsed.changed_only = true,
            _ => { parsed.paths.extend(args[i..].iter().cloned()); break; }
        }
        i += 1;
    }
    parsed
}

/// Version gate: (message, exit code if fatal).
pub fn version_gate(version: Option<(u32, u32, u32)>) -> (Option<String>, Option<i32>) {
    match version {
        None => (Some("Unable to detect 'clang-format -version'".into()), Some(1)),
        Some(v) if v < VERSION_MIN => (Some(format!(
            "Version of clang-format is too old: {v:?} < {VERSION_MIN:?}")), Some(1)),
        Some(v) if v > VERSION_MAX_RECOMMENDED => (Some(format!(
            "\nWARNING: Version of clang-format is too recent: {v:?} > \
             {VERSION_MAX_RECOMMENDED:?}\nYou may want to install clang-format-{}.{}, \
             or use the precompiled libs repository.\n",
            VERSION_MAX_RECOMMENDED.0, VERSION_MAX_RECOMMENDED.1)), None),
        Some(_) => (None, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn tabs_and_filter() {
        assert_eq!(convert_tabs_in_text("\t\tint x;\n"), "    int x;\n");
        assert_eq!(filter_files(&["source/a.c".into(), "intern/itasc/b.c".into(),
                                  "source/c.py".into()], EXTENSIONS),
                   vec!["source/a.c"]);
        assert_eq!(parse_version_output("clang-format version 22.1.7"),
                   Some((22, 1, 7)));
        assert_eq!(chunk_size(1000, 8), 32);
    }
}
