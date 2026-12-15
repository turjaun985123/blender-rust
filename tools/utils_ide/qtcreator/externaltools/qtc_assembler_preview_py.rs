//! Rust conversion of upstream Blender tool `tools/utils_ide/qtcreator/externaltools/qtc_assembler_preview.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_ide/qtcreator/externaltools/qtc_assembler_preview.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 195;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: ninja/make subprocess, compiler subprocess and filesystem existence checks recorded as actions, not executed";

pub const COMPILER_ID: &str = "GCC";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    RunCapture { argv: Vec<String>, cwd: String },
    RunCompiler { argv: Vec<String>, cwd: String, quiet: bool },
    Stderr(String),
    Print(String),
}

/// Minimal POSIX shell-word splitter (quotes and backslash escapes),
/// standing in for `shlex.split`.
pub fn shlex_split(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut chars = line.chars();
    let mut started = false;
    while let Some(c) = chars.next() {
        match quote {
            Some(q) => {
                if c == q { quote = None; }
                else if c == '\\' && q == '"' {
                    if let Some(n) = chars.next() { cur.push(n); }
                } else { cur.push(c); }
            }
            None => match c {
                '\'' | '"' => { quote = Some(c); started = true; }
                '\\' => { if let Some(n) = chars.next() { cur.push(n); started = true; } }
                c if c.is_whitespace() => {
                    if started || !cur.is_empty() { out.push(std::mem::take(&mut cur)); started = false; }
                }
                _ => { cur.push(c); started = true; }
            },
        }
    }
    if started || !cur.is_empty() { out.push(cur); }
    out
}

fn norm_components(path: &str) -> Vec<&str> {
    path.split('/').filter(|s| !s.is_empty() && *s != ".").collect()
}

/// Find the build command line that compiles `source`, matching by
/// trailing path components (absolute same-file check is a caller effect).
pub fn find_arg<'a>(source: &str, data: &'a [String]) -> Option<&'a String> {
    let source_base = source.rsplit('/').next().unwrap_or(source);
    for line in data {
        if !line.contains(source_base) { continue; }
        for word in shlex_split(line) {
            if word.ends_with(source_base) {
                let w = norm_components(&word);
                let s = norm_components(source);
                let m = w.len().min(s.len());
                if m > 0 && w[w.len() - m..] == s[s.len() - m..] { return Some(line); }
            }
        }
    }
    None
}

pub fn ninja_command() -> Vec<String> { vec!["ninja".into(), "-t".into(), "commands".into()] }
pub fn make_command() -> Vec<String> {
    ["make", "--always-make", "--dry-run", "--keep-going", "VERBOSE=1"]
        .iter().map(|s| s.to_string()).collect()
}

fn is_debug_flag(arg: &str) -> bool {
    // -g, -g3, -ggdb, -ggdb2, -fsanitize=...
    let digits = |s: &str| s.chars().all(|c| c.is_ascii_digit());
    (arg.starts_with("-ggdb") && digits(&arg[5..]))
        || (arg.starts_with("-g") && digits(&arg[2..]))
        || arg.starts_with("-fsanitize=")
}

/// Rewrite a GCC compile command into an optimized assembly dump:
/// drop output/dependency/debug flags, add -O3 etc. and `-S -o <asm>`.
pub fn assembler_command(arg_line: &str, source_asm: &str) -> Vec<String> {
    let mut args = shlex_split(arg_line);
    if let Some(i) = args.iter().position(|a| a == "&&") { args.drain(..=i); }
    let drop_pairs = ["-o", "-MF", "-MT"];
    let drop_singles = ["-MMD", "-O0", "-fno-inline", "-fno-builtin",
        "-fno-nonansi-builtins", "-fno-common", "-DDEBUG", "-D_DEBUG"];
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if drop_pairs.contains(&a.as_str()) { i += 2; continue; }
        if drop_singles.contains(&a.as_str()) || is_debug_flag(a) { i += 1; continue; }
        out.push(a.clone());
        i += 1;
    }
    for extra in ["-O3", "-fomit-frame-pointer", "-DNDEBUG", "-Wno-error",
                  "-ftree-vectorizer-verbose=1", "-S"] {
        out.push(extra.to_string());
    }
    out.push("-o".to_string());
    out.push(source_asm.to_string());
    out
}

/// First free `<source>.asm`, `<source>.asm.1`, ... name.
pub fn free_asm_name(source: &str, exists: impl Fn(&str) -> bool) -> String {
    let mut name = format!("{source}.asm");
    let mut i = 1;
    while exists(&name) { name = format!("{source}.asm.{i}"); i += 1; }
    name
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildSystem { Ninja, Make }

pub fn plan(build_dir: &str, source: &str, has_ninja: bool, has_make: bool,
            build_output: &[String], verbose: bool) -> Vec<Action> {
    let system = if has_ninja { BuildSystem::Ninja }
        else if has_make { BuildSystem::Make }
        else {
            return vec![Action::Stderr(format!(
                "Can't find Ninja or Makefile ({build_dir}/build.ninja or {build_dir}/Makefile), aborting"))];
        };
    let mut actions = Vec::new();
    if verbose {
        actions.push(Action::Print(match system {
            BuildSystem::Ninja => "Using Ninja".into(), BuildSystem::Make => "Using Make".into(),
        }));
    }
    actions.push(Action::RunCapture {
        argv: match system { BuildSystem::Ninja => ninja_command(), BuildSystem::Make => make_command() },
        cwd: build_dir.to_string(),
    });
    match find_arg(source, build_output) {
        None => actions.push(Action::Stderr(format!(
            "Can't find file {source:?} in build command output of {build_dir:?}, aborting"))),
        Some(line) => {
            let asm = format!("{source}.asm");
            actions.push(Action::RunCompiler {
                argv: assembler_command(line, &asm),
                cwd: build_dir.to_string(),
                quiet: !verbose,
            });
            actions.push(Action::Print(format!("Created: {asm:?}")));
        }
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rewrites() {
        let cmd = assembler_command(
            "cd /b && cc -O0 -g3 -DDEBUG -c /src/foo.c -o foo.o -MMD -MF foo.d", "/src/foo.c.asm");
        assert_eq!(cmd, vec!["cc", "-c", "/src/foo.c", "-O3", "-fomit-frame-pointer",
            "-DNDEBUG", "-Wno-error", "-ftree-vectorizer-verbose=1", "-S", "-o", "/src/foo.c.asm"]);
    }
    #[test] fn finds() {
        let data = vec!["cc -c source/foo.c".to_string(), "cc -c bar.c".to_string()];
        assert_eq!(find_arg("/repo/source/foo.c", &data).map(|s| s.as_str()),
                   Some("cc -c source/foo.c"));
    }
}
