//! Style checker driver: file discovery, BOM check, flake8/frosted/pylint, import/class checks.
pub const ORIGINAL_PATH: &str = "tests/python/pep8.py";
pub const ORIGINAL_LINES: u32 = 179;
pub const STATUS: &str = "written-partial: flake8/frosted/pylint subprocesses modelled as command construction";
use std::path::{Path, PathBuf};

pub const SKIP_PREFIX: &[&str] = &["./tools/", "./extern/", "./lib/"];
pub const SKIP_ADDONS: bool = true;
pub const FORCE_PEP8_ALL: bool = false;

/// Walk yielding .py/.cfg files, skipping dot-dirs and dot-files.
pub fn file_list_py(paths: &[PathBuf]) -> Vec<PathBuf> {
    paths.iter().filter(|p| {
        let s = p.to_string_lossy();
        if s.split('/').any(|part| part.starts_with('.') && part.len() > 1) {
            return false;
        }
        s.ends_with(".py") || s.ends_with(".cfg")
    }).cloned().collect()
}
/// Returns 1 (all scripts assumed pep8); BOM is reported, not fatal.
pub fn is_pep8(first_bytes: &[u8]) -> (i32, Option<String>) {
    let bom = first_bytes.starts_with(&[0xEF, 0xBB, 0xBF]);
    (1, bom.then(|| "file contains BOM, remove first 3 bytes".to_string()))
}
pub const FLAKE8_IGNORE: &[&str] = &[
    "E122", "E123", "E124", "E125", "E126", "E127", "E128",
    "E402", // imports not at top of file (lazy addon loading)
    "E721", // do not compare types, use isinstance()
];
pub fn flake8_command(file: &Path, pep8_type: i32) -> Vec<String> {
    let mut ignore: Vec<&str> = FLAKE8_IGNORE.to_vec();
    if pep8_type == 1 { ignore.push("E501"); } // 80-column line length
    vec!["flake8".into(), "--isolated".into(),
         format!("--ignore={}", ignore.join(",")),
         file.to_string_lossy().into_owned()]
}
pub fn frosted_command(file: &Path) -> Vec<String> {
    vec!["frosted".into(), file.to_string_lossy().into_owned()]
}
pub const PYLINT_DISABLE: &str = "C0111,C0103,C0209,C0302,C0413,C0415,W0613,\
    R0902,R0903,R0911,R0912,R0913,R0914,R0915,";
pub fn pylint_command(file: &Path) -> Vec<String> {
    vec!["pylint".into(), format!("--disable={PYLINT_DISABLE}"),
         "--output-format=parseable".into(), "--reports=n".into(),
         "--max-line-length=1000".into(),
         file.to_string_lossy().into_owned()]
}
/// `\s*from\s+[A-z\.]+\s+import \*\s*` — global import bad practice.
pub fn is_global_import(line: &str) -> bool {
    let t = line.trim();
    let Some(rest) = t.strip_prefix("from ") else { return false };
    let Some((module, imported)) = rest.split_once(" import ") else { return false };
    !module.is_empty()
        && module.chars().all(|c| c.is_ascii_alphabetic() || c == '.')
        && imported.trim() == "*"
}
/// `\s*class\s+.*\(\):.*` — empty class (), remove.
pub fn is_empty_class(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with("class ") && t.contains("():")
}
pub fn check_lines(path: &str, lines: &[&str]) -> Vec<String> {
    let mut problems = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if is_global_import(line) {
            problems.push(format!("{path}:{}:0: global import bad practice", i + 1));
        }
        if is_empty_class(line) {
            problems.push(format!("{path}:{}:0: empty class (), remove", i + 1));
        }
    }
    problems
}
/// main() file selection: skip prefixes, skip addons, batch by pep8 type.
pub fn select_files(paths: &[PathBuf]) -> (Vec<(PathBuf, i32)>, Vec<PathBuf>) {
    let mut files = Vec::new();
    let mut files_skip = Vec::new();
    for f in file_list_py(paths) {
        let s = f.to_string_lossy().replace('\\', "/");
        if SKIP_PREFIX.iter().any(|prefix| s.starts_with(prefix)) { continue; }
        if SKIP_ADDONS && s.contains("/addons") { continue; }
        let pep8_type = if FORCE_PEP8_ALL { 1 } else { 1 };
        if pep8_type != 0 { files.push((f, pep8_type)); }
        else { files_skip.push(f); }
    }
    (files, files_skip)
}
pub fn tool_skip_message(tool: &str, found: bool) -> Option<String> {
    (!found).then(|| format!("Skipping {tool} checks (command not found)"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn discovery_and_selection() {
        let paths = vec![PathBuf::from("./a.py"), PathBuf::from("./tools/b.py"),
            PathBuf::from("./x/addons/c.py"), PathBuf::from("./.hidden/d.py"),
            PathBuf::from("./e.cfg"), PathBuf::from("./f.txt")];
        let (files, skipped) = select_files(&paths);
        let names: Vec<String> = files.iter()
            .map(|(p, _)| p.to_string_lossy().into_owned()).collect();
        assert_eq!(names, vec!["./a.py", "./e.cfg"]);
        assert!(skipped.is_empty());
    }
    #[test] fn bom_and_commands() {
        assert_eq!(is_pep8(&[0xEF, 0xBB, 0xBF]).1.is_some(), true);
        assert_eq!(is_pep8(b"import os"), (1, None));
        let cmd = flake8_command(Path::new("a.py"), 1);
        assert!(cmd[2].contains("E501") && cmd[2].contains("E402"));
        assert!(!flake8_command(Path::new("a.py"), 0)[2].contains("E501"));
        assert!(pylint_command(Path::new("a.py"))[1].contains("R0915"));
        assert_eq!(frosted_command(Path::new("a.py"))[0], "frosted");
    }
    #[test] fn import_and_class_checks() {
        let problems = check_lines("a.py", &[
            "from foo.bar import *", "class Empty():", "from foo import bar",
            "class Real(object):"]);
        assert_eq!(problems.len(), 2);
        assert!(problems[0].contains("global import"));
        assert!(problems[1].contains("empty class"));
        assert!(tool_skip_message("flake8", false).is_some());
        assert!(tool_skip_message("flake8", true).is_none());
    }
}
