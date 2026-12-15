//! Shared build introspection: CMake cache values, compile commands from make/ninja logs, compiler defines, and a process queue.
//!
//! Converted from upstream Blender `tools/check_source/project_source_info.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_source/project_source_info.py";
pub const ORIGINAL_LINES: u32 = 340;
pub const STATUS: &str = "written";


use std::collections::VecDeque;

pub const SOURCE_DIR_REL: &str = "../..";
pub const DEFAULT_CMAKE_DIR: &str = ".";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectInfo {
    pub source_dir: String,
    pub cmake_dir: String,
}

impl ProjectInfo {
    pub fn new(source_dir: String) -> Self {
        Self { source_dir, cmake_dir: DEFAULT_CMAKE_DIR.to_string() }
    }
    /// Callers may not run from the build dir; allow setting it.
    pub fn cmake_dir_set(&mut self, cmake_dir: &str) {
        self.cmake_dir = cmake_dir.to_string();
    }
}

pub fn extension(filename: &str) -> &str {
    match filename.rfind('.') {
        Some(i) if !filename[i..].contains('/') => &filename[i..],
        _ => "",
    }
}

pub fn is_c_header(filename: &str) -> bool {
    matches!(extension(filename), ".h" | ".hpp" | ".hxx" | ".hh")
}

pub fn is_c(filename: &str) -> bool {
    matches!(extension(filename), ".c" | ".cpp" | ".cxx" | ".m" | ".mm" | ".rc" | ".cc" | ".inl" | ".osl")
}

pub fn is_c_any(filename: &str) -> bool {
    is_c(filename) || is_c_header(filename)
}

/// Parse `CMakeCache.txt` lines into `(var, type, value)`.
pub fn cmake_cache_var_iter(cache_text: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for line in cache_text.lines() {
        let line = line.trim();
        let Some(eq) = line.find('=') else { continue };
        let (lhs, value) = (&line[..eq], &line[eq + 1..]);
        let (var, ty) = match lhs.split_once(':') {
            Some((v, t)) => (v, t),
            None => (lhs, ""),
        };
        let valid = |s: &str| {
            s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        };
        if valid(var) && valid(ty) {
            out.push((var.to_string(), ty.to_string(), value.to_string()));
        }
    }
    out
}

pub fn cmake_cache_var(cache_text: &str, var: &str) -> Option<String> {
    cmake_cache_var_iter(cache_text)
        .into_iter()
        .find(|(v, _, _)| v == var)
        .map(|(_, _, value)| value)
}

pub fn cmake_cache_var_or_exit(cache_text: &str, var: &str) -> Result<String, String> {
    cmake_cache_var(cache_text, var)
        .ok_or_else(|| format!("Unable to find {var:?} exiting!"))
}

pub fn do_ignore(filepath: &str, source_dir: &str, ignore_prefix_list: Option<&[&str]>) -> bool {
    let Some(prefixes) = ignore_prefix_list else { return false };
    let rel = filepath
        .strip_prefix(source_dir)
        .map(|r| r.trim_start_matches('/'))
        .unwrap_or(filepath);
    prefixes.iter().any(|prefix| rel.starts_with(prefix))
}

/// How to obtain the compile-command log for a build tool, as a
/// recorded command. Supports make/gmake (dry-run) and ninja.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MakefileLogPlan {
    Command(Vec<String>),
    UnknownMakeProgram(String),
}

pub fn makefile_log_plan(make_exe: &str, cmake_dir: &str) -> MakefileLogPlan {
    let basename = make_exe.rsplit('/').next().unwrap_or(make_exe);
    if basename.starts_with("make") || basename.starts_with("gmake") {
        MakefileLogPlan::Command(vec![
            make_exe.into(),
            "-C".into(),
            cmake_dir.into(),
            "--always-make".into(),
            "--dry-run".into(),
            "--keep-going".into(),
            "VERBOSE=1".into(),
        ])
    } else if basename.starts_with("ninja") {
        MakefileLogPlan::Command(vec![
            make_exe.into(),
            "-C".into(),
            cmake_dir.into(),
            "-t".into(),
            "commands".into(),
        ])
    } else {
        MakefileLogPlan::UnknownMakeProgram(make_exe.to_string())
    }
}

/// Split a command line respecting single/double quotes (shlex-like,
/// enough for compile commands).
pub fn shlex_split(line: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut chars = line.chars().peekable();
    let mut has_token = false;
    while let Some(c) = chars.next() {
        match quote {
            Some(q) => {
                if c == q {
                    quote = None;
                } else if c == '\\' && q == '"' {
                    if let Some(next) = chars.next() {
                        current.push(next);
                    }
                } else {
                    current.push(c);
                }
            }
            None => match c {
                '\'' | '"' => {
                    quote = Some(c);
                    has_token = true;
                }
                '\\' => {
                    if let Some(next) = chars.next() {
                        current.push(next);
                        has_token = true;
                    }
                }
                c if c.is_whitespace() => {
                    if has_token || !current.is_empty() {
                        args.push(std::mem::take(&mut current));
                        has_token = false;
                    }
                }
                c => {
                    current.push(c);
                    has_token = true;
                }
            },
        }
    }
    if has_token || !current.is_empty() {
        args.push(current);
    }
    args
}

/// `(source file, include dirs, defines)` per compile command.
pub type BuildInfoEntry = (String, Vec<String>, Vec<String>);

/// Parse a make/ninja log into build info. Lines without a known
/// compiler are skipped; `-isystem` becomes `-I`, split `-D`/`-I`
/// forms are joined. Include dirs are made absolute against
/// `cmake_dir` and validated by the caller's `exists` probe.
pub fn build_info(
    makelog: &[String],
    compilers: &[String],
    source_dir: &str,
    cmake_dir: &str,
    ignore_prefix_list: Option<&[&str]>,
    exists: impl Fn(&str) -> bool,
) -> Result<Vec<BuildInfoEntry>, String> {
    const FAKE_COMPILER: &str = "%COMPILER%";
    let mut source = Vec::new();
    for line in makelog {
        let args_orig: Vec<&str> = line.split_whitespace().collect();
        let args: Vec<String> = args_orig
            .iter()
            .map(|a| {
                if compilers.iter().any(|c| c == a) {
                    FAKE_COMPILER.to_string()
                } else {
                    a.to_string()
                }
            })
            .collect();
        if args.iter().map(|s| s.as_str()).collect::<Vec<_>>() == args_orig {
            continue;
        }
        let args_str = args
            .join(" ")
            .replace(" -isystem", " -I")
            .replace(" -D ", " -D")
            .replace(" -I ", " -I");
        let mut args = shlex_split(&args_str);
        if let Some(pos) = args.iter().position(|a| a == FAKE_COMPILER) {
            args.drain(..=pos);
        }
        let c_files: Vec<String> = args.iter().filter(|f| is_c(f)).cloned().collect();
        let mut inc_dirs: Vec<String> = args
            .iter()
            .filter_map(|f| f.strip_prefix("-I").map(|s| s.trim().to_string()))
            .collect();
        let defs: Vec<String> = args
            .iter()
            .filter_map(|f| f.strip_prefix("-D").map(|s| s.trim().to_string()))
            .collect();
        let mut sorted_files = c_files.clone();
        sorted_files.sort();
        for c in sorted_files {
            if do_ignore(&c, source_dir, ignore_prefix_list) {
                continue;
            }
            source.push((c, inc_dirs.clone(), defs.clone()));
        }
        for inc in inc_dirs.iter_mut() {
            if !inc.starts_with('/') {
                *inc = format!("{cmake_dir}/{inc}");
            }
        }
        // Note: upstream absolutises after appending; entries keep the
        // pre-absolutised dirs. The existence check uses absolute form.
        for inc in &inc_dirs {
            if !exists(inc) {
                return Err(format!("{inc} missing"));
            }
        }
    }
    Ok(source)
}

/// Command that dumps the compiler's predefined macros.
pub fn build_defines_command(c_compiler: &str) -> Vec<String> {
    vec![c_compiler.into(), "-dM".into(), "-E".into(), "-".into()]
}

/// Convert `#define A B` dump text into `-DA=B` arguments.
pub fn build_defines_as_args(defines_source: &str) -> Vec<String> {
    defines_source
        .lines()
        .filter(|l| l.starts_with("#define"))
        .map(|l| {
            let rest: Vec<&str> = l.splitn(3, char::is_whitespace).collect();
            // splitn with whitespace predicate keeps empties; rebuild
            // from whitespace-split parts like upstream maxsplit=2.
            let mut parts = l.split_whitespace();
            let _ = parts.next();
            let name = parts.next().unwrap_or("");
            let value: Vec<&str> = parts.collect();
            let _ = rest;
            if value.is_empty() {
                format!("-D{name}")
            } else {
                format!("-D{name}={}", value.join(" "))
            }
        })
        .collect()
}

/// Process-queue scheduling decision, modelled without real processes:
/// run at most `job_total` at once (`-1` means CPU count, supplied by
/// the caller), polling every `sleep` seconds. The caller executes
/// the returned waves; finalisation order is completion order.
#[derive(Debug, Clone, PartialEq)]
pub struct QueuePlan {
    pub job_total: usize,
    pub sleep: f64,
    pub waves: Vec<Vec<usize>>,
}

pub fn queue_plan(job_count: usize, job_total: i64, cpu_count: usize, sleep: f64) -> QueuePlan {
    let job_total = if job_total == -1 { cpu_count.max(1) } else { job_total.max(1) as usize };
    let mut waves = Vec::new();
    let mut queue: VecDeque<usize> = (0..job_count).collect();
    while !queue.is_empty() {
        let wave: Vec<usize> = queue.drain(..job_total.min(queue.len())).collect();
        waves.push(wave);
    }
    QueuePlan { job_total, sleep, waves }
}

/// Whether `main` may proceed: a CMakeCache.txt must be present.
pub fn main_guard(cache_exists: bool) -> Result<(), &'static str> {
    if cache_exists {
        Ok(())
    } else {
        Err("This script must run from the cmake build dir")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_and_log() {
        let cache = "CMAKE_C_COMPILER:FILEPATH=/usr/bin/cc\nCMAKE_MAKE_PROGRAM:FILEPATH=/usr/bin/ninja\n# comment\n";
        assert_eq!(cmake_cache_var(cache, "CMAKE_C_COMPILER").unwrap(), "/usr/bin/cc");
        assert!(cmake_cache_var_or_exit(cache, "NOPE").is_err());
        match makefile_log_plan("/usr/bin/ninja", "build") {
            MakefileLogPlan::Command(cmd) => assert_eq!(cmd[2], "commands"),
            _ => panic!("expected command"),
        }
        assert!(matches!(makefile_log_plan("/usr/bin/waf", "."), MakefileLogPlan::UnknownMakeProgram(_)));
    }
    #[test]
    fn build_info_parsing() {
        let log = vec![
            "/usr/bin/cc -I /inc -isystem /sys -D FOO=1 -c /src/a.c -o a.o".to_string(),
            "echo hello".to_string(),
        ];
        let info = build_info(&log, &["/usr/bin/cc".into()], "/src", "/build", None, |_| true).unwrap();
        assert_eq!(info.len(), 1);
        assert_eq!(info[0].0, "/src/a.c");
        assert!(info[0].1.contains(&"/inc".to_string()));
        assert_eq!(info[0].2, vec!["FOO=1"]);
        assert_eq!(build_defines_as_args("#define A 1\n#define B\n"), vec!["-DA=1", "-DB"]);
        assert_eq!(queue_plan(5, 2, 8, 0.1).waves.len(), 3);
        assert_eq!(shlex_split("cc '-DMSG=a b' x.c"), vec!["cc", "-DMSG=a b", "x.c"]);
    }
}
