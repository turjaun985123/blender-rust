//! Run cppcheck over the build's translation units, writing an ordered log and a per-category summary.
//!
//! Converted from upstream Blender `tools/check_source/static_check_cppcheck.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_source/static_check_cppcheck.py";
pub const ORIGINAL_LINES: u32 = 488;
pub const STATUS: &str = "written";

/// cppcheck checks suppressed as noisy/false-positive prone.
pub const SUPPRESSED_CHECKS: &[&str] = &[
    "missingIncludeSystem",
    "constParameterCallback",
    "cstyleCast",
    "memsetClassFloat",
    "noCopyConstructor",
    "unusedFunction",
    "unusedPrivateFunction",
    "variableScope",
    "useStlAlgorithm",
    "functionStatic",
    "missingMemberCopy",
    "missingOverride",
    "noExplicitConstructor",
    "uninitDerivedMemberVar",
    "uninitDerivedMemberVarPrivate",
    "uninitMemberVar",
    "useInitializationList",
];

use std::collections::BTreeMap;

pub const USE_VERBOSE_PROGRESS: bool = true;
pub const CHECKER_BIN: &str = "cppcheck";
pub const CHECKER_IGNORE_PREFIX: &[&str] = &["extern"];
pub const CHECKER_ISOLATE_BUILD_DIR: bool = false;
pub const CHECKER_EXCLUDE_SOURCE_FILES_EXT: &[&str] = &[".glsl.c"];
pub const CHECKER_EXCLUDE_SOURCE_FILES: &[&str] = &[
    "source/blender/draw/engines/eevee/eevee_lut.cc",
    // Hangs for hours with CPPCHECK-2.14.0.
    "intern/cycles/blender/output_driver.cpp",
];
pub const CHECKER_EXCLUDE_SOURCE_DIRECTORIES_BUILD: &[&str] = &[
    "release/datafiles/",
    "source/blender/makesrna/intern/",
    "intern/ghost/libwayland/",
];
pub const CHECKER_ARGS_C: &[&str] = &["--std=c11"];
pub const CHECKER_ARGS_CXX: &[&str] = &["--std=c++17"];
pub const CHECKER_EXCLUDE_FROM_SUMMARY: &[&str] = &["allocaCalled", "nonoOperatorEq"];

/// Base cppcheck arguments; `--quiet` unless verbose. The build dir
/// argument is appended per file.
pub fn checker_args(verbose: bool) -> Vec<String> {
    let mut args = vec![
        "--max-configs=1".to_string(),
        "--check-level=exhaustive".to_string(),
        "--enable=all".to_string(),
        "--disable=unusedFunction".to_string(),
        "--inconclusive".to_string(),
    ];
    args.extend(SUPPRESSED_CHECKS.iter().map(|s| format!("--suppress={s}")));
    if !verbose {
        args.push("--quiet".to_string());
    }
    args
}

/// Filter build info: drop generated shaders, excluded source files
/// and excluded build directories. Missing excluded files error out.
pub fn source_info_filter(
    source_info: &[(String, Vec<String>, Vec<String>)],
    source_dir: &str,
    cmake_dir: &str,
) -> Result<Vec<(String, Vec<String>, Vec<String>)>, String> {
    let source_prefix = format!("{}/", source_dir.trim_end_matches('/'));
    let cmake_prefix = format!("{}/", cmake_dir.trim_end_matches('/'));
    let mut excluded_remaining: Vec<&str> = CHECKER_EXCLUDE_SOURCE_FILES.to_vec();
    let mut result = Vec::new();
    for item in source_info {
        let c = &item.0;
        if CHECKER_EXCLUDE_SOURCE_FILES_EXT.iter().any(|ext| c.ends_with(ext)) {
            continue;
        }
        if let Some(rel) = c.strip_prefix(&source_prefix) {
            if let Some(pos) = excluded_remaining.iter().position(|e| *e == rel) {
                excluded_remaining.remove(pos);
                continue;
            }
        } else if let Some(rel) = c.strip_prefix(&cmake_prefix) {
            if CHECKER_EXCLUDE_SOURCE_DIRECTORIES_BUILD.iter().any(|d| rel.starts_with(d)) {
                continue;
            }
        }
        result.push(item.clone());
    }
    if !excluded_remaining.is_empty() {
        excluded_remaining.sort();
        return Err(format!("Error: exclude file(s) are missing: {excluded_remaining:?}"));
    }
    Ok(result)
}

/// Per-source cppcheck build dir when isolating (relative path with
/// `..` folded to `__`), else the shared build dir.
pub fn build_dir_for_source(cppcheck_build_dir: &str, source: &str, source_dir: &str) -> String {
    if !CHECKER_ISOLATE_BUILD_DIR {
        return cppcheck_build_dir.to_string();
    }
    let dir = source.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    let rel = dir.strip_prefix(source_dir).unwrap_or(dir).trim_matches('/');
    let folded = rel.replace("/../", "/__/").trim_matches('/').to_string();
    format!("{cppcheck_build_dir}/{folded}")
}

/// One recorded cppcheck invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckCommand {
    pub source: String,
    pub command: Vec<String>,
}

pub fn check_commands(
    source_info: &[(String, Vec<String>, Vec<String>)],
    source_dir: &str,
    cppcheck_build_dir: &str,
    compiler_header: &str,
    verbose: bool,
) -> Vec<CheckCommand> {
    source_info
        .iter()
        .map(|(c, inc_dirs, defs)| {
            let mut command = vec![CHECKER_BIN.to_string()];
            command.extend(checker_args(verbose));
            command.extend(
                if c.ends_with(".c") { CHECKER_ARGS_C } else { CHECKER_ARGS_CXX }
                    .iter()
                    .map(|s| s.to_string()),
            );
            command.push(format!(
                "--cppcheck-build-dir={}",
                build_dir_for_source(cppcheck_build_dir, c, source_dir)
            ));
            command.push(format!("--include={compiler_header}"));
            // MEM_guardedalloc.h needs this to avoid syntax errors.
            command.push(format!(
                "--include={source_dir}/source/blender/blenlib/BLI_compiler_attrs.hh"
            ));
            command.push(c.clone());
            command.extend(inc_dirs.iter().map(|i| format!("-I{i}")));
            command.extend(defs.iter().map(|d| format!("-D{d}")));
            CheckCommand { source: c.clone(), command }
        })
        .collect()
}

/// Content of the generated `cppcheck_compiler.h`: compiler defines
/// plus the `UCHAR_MAX` fix Python's pyport.h needs.
pub fn compiler_header_content(build_defines: &str) -> String {
    format!("{build_defines}\n#define UCHAR_MAX 255\n")
}

/// Ordered log assembly: results may complete out of order but are
/// written in command order (upstream `process_finalize`).
#[derive(Debug, Default)]
pub struct OrderedLog {
    pub next_index: usize,
    pub pending: BTreeMap<usize, (Vec<u8>, Vec<u8>)>,
    pub written: Vec<u8>,
}

impl OrderedLog {
    pub fn finalize(&mut self, index: usize, stdout: Vec<u8>, stderr: Vec<u8>) {
        self.pending.insert(index, (stdout, stderr));
        while let Some((stdout, stderr)) = self.pending.remove(&self.next_index) {
            self.written.extend_from_slice(&stderr);
            self.written.push(b'\n');
            self.written.extend_from_slice(&stdout);
            self.written.push(b'\n');
            self.next_index += 1;
        }
    }
}

pub fn progress_line(done: usize, total: usize, rel_source: &str, seconds: f64) -> String {
    let percent = if total == 0 { 100.0 } else { 100.0 * done as f64 / total as f64 };
    format!("[{:>6}] %: {rel_source} ({seconds:.2})", format!("{percent:.2}"))
}

/// Summarise a cppcheck log by category: only `source/` and `intern/`
/// lines, paths made relative, duplicates and excluded categories
/// dropped, `[category]` suffix parsed from the line end.
pub fn generate_summary(log_text: &str, source_dir: &str) -> String {
    let source_prefix = format!("{}/source/", source_dir.trim_end_matches('/'));
    let intern_prefix = format!("{}/intern/", source_dir.trim_end_matches('/'));
    let prefix_len = source_dir.trim_end_matches('/').len();
    let mut seen: std::collections::BTreeSet<String> = Default::default();
    let mut category: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in log_text.lines() {
        if !(line.starts_with(&source_prefix) || line.starts_with(&intern_prefix)) {
            continue;
        }
        let line = format!(".{}", &line[prefix_len..]);
        let Some(open) = line.rfind(" [") else { continue };
        if !line.ends_with(']') {
            continue;
        }
        let name = &line[open + 2..line.len() - 1];
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphabetic() || c == '_') {
            continue;
        }
        if CHECKER_EXCLUDE_FROM_SUMMARY.contains(&name) {
            continue;
        }
        if !seen.insert(line.clone()) {
            continue;
        }
        category.entry(name.to_string()).or_default().push(line);
    }
    let mut out = String::new();
    for (name, lines) in &category {
        out.push_str(&format!("\n\n{name}\n"));
        for line in lines {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub build_dir: String,
    pub output_dir: String,
}

pub fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut args = Args { build_dir: ".".into(), output_dir: String::new() };
    let mut i = 0;
    while i < argv.len() {
        let (flag, inline) = match argv[i].split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f.to_string(), Some(v.to_string())),
            _ => (argv[i].clone(), None),
        };
        let mut value = |i: &mut usize| -> Result<String, String> {
            if let Some(v) = &inline {
                return Ok(v.clone());
            }
            *i += 1;
            argv.get(*i).cloned().ok_or_else(|| format!("argument {flag}: expected one argument"))
        };
        match flag.as_str() {
            "--build-dir" => args.build_dir = value(&mut i)?,
            "--output-dir" => args.output_dir = value(&mut i)?,
            _ => return Err(format!("unrecognized argument: {flag}")),
        }
        i += 1;
    }
    Ok(args)
}

/// Output layout: partial logs are renamed into place at the end,
/// previous logs kept as `.old.log` for comparison.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputPlan {
    pub cppcheck_dir: String,
    pub log_part: String,
    pub summary_part: String,
    pub log_final: String,
    pub summary_final: String,
}

pub fn output_plan(args: &Args, cmake_dir_abs: &str) -> OutputPlan {
    let cppcheck_dir = if args.output_dir.is_empty() {
        format!("{cmake_dir_abs}/cppcheck")
    } else {
        args.output_dir.clone()
    };
    OutputPlan {
        log_part: format!("{cppcheck_dir}/cppcheck.part.log"),
        summary_part: format!("{cppcheck_dir}/cppcheck_summary.part.log"),
        log_final: format!("{cppcheck_dir}/cppcheck.log"),
        summary_final: format!("{cppcheck_dir}/cppcheck_summary.log"),
        cppcheck_dir,
    }
}

/// Rename steps for one partial log given what already exists:
/// `(from, to)` pairs in execution order.
pub fn rename_steps(part: &str, final_path: &str, final_exists: bool, old_exists: bool) -> Vec<(String, String)> {
    if !final_exists {
        return vec![(part.to_string(), final_path.to_string())];
    }
    let old = format!("{}.old.log", final_path.strip_suffix(".log").unwrap_or(final_path));
    let mut steps = Vec::new();
    if old_exists {
        steps.push((old.clone(), String::new())); // remove
    }
    steps.push((final_path.to_string(), old));
    steps.push((part.to_string(), final_path.to_string()));
    steps
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn commands_and_summary() {
        let info = vec![("/src/source/a.c".to_string(), vec!["/inc".into()], vec!["X".into()])];
        let cmds = check_commands(&info, "/src", "/build/cppcheck/build", "/tmp/cppcheck_compiler.h", false);
        assert!(cmds[0].command.contains(&"--std=c11".to_string()));
        assert!(cmds[0].command.contains(&"--quiet".to_string()));
        assert!(cmds[0].command.iter().any(|a| a == "--suppress=missingIncludeSystem"));
        let log = "/src/source/a.c:1: warning [nullPointer]\n/src/source/a.c:1: warning [nullPointer]\n/src/extern/b.c:2: x [nullPointer]\n/src/intern/c.cc:3: y [allocaCalled]\n";
        let summary = generate_summary(log, "/src");
        assert!(summary.contains("nullPointer"));
        assert_eq!(summary.matches("a.c:1").count(), 1);
        assert!(!summary.contains("allocaCalled"));
    }
    #[test]
    fn ordered_log_and_filter() {
        let mut log = OrderedLog::default();
        log.finalize(1, b"out1".to_vec(), b"err1".to_vec());
        assert!(log.written.is_empty());
        log.finalize(0, b"out0".to_vec(), b"err0".to_vec());
        assert_eq!(String::from_utf8(log.written).unwrap(), "err0\nout0\nerr1\nout1\n");
        // Missing excluded files error, as upstream.
        assert!(source_info_filter(&[], "/src", "/build").is_err());
    }
}
