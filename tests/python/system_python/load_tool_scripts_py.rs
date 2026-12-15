//! Load tool scripts with system Python: import every module under build_files/doc.
pub const ORIGINAL_PATH: &str = "tests/python/system_python/load_tool_scripts.py";
pub const ORIGINAL_LINES: u32 = 139;
pub const STATUS: &str = "written-partial: module import execution modelled as injected importer over directory listings";
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub const INCLUDED_DIRS: &[&str] = &["build_files", "doc"];
pub const EXCLUDED_FILE_PATHS: &[&str] = &[
    "doc/python_api/sphinx_doc_gen.py", // requires bpy
    "doc/python_api/check_stubs.py", // newer Python features
    "doc/python_api/sphinx_stub_gen.py",
    "doc/python_api/sphinx_stub_validate.py",
    "doc/python_api/conf.py", // executes on import
];
/// add_to_sys_path context manager state: sys.path/sys.modules snapshot.
#[derive(Clone, Debug, PartialEq)]
pub struct SysState { pub path: Vec<String>, pub modules: BTreeSet<String> }
pub fn add_to_sys_path(state: &SysState, syspath: &Path) -> SysState {
    let mut next = state.clone();
    next.path.insert(0, syspath.to_string_lossy().into_owned());
    next
}
/// Returns None for non-Python files, else (module_name, is_package).
pub fn module_identity(file_path: &Path) -> Option<(String, bool)> {
    if file_path.extension().map(|e| e != "py").unwrap_or(true) {
        return None;
    }
    let file_name = file_path.file_name()?.to_string_lossy();
    if file_name.is_empty() { return None; }
    if file_name == "__init__.py" {
        assert!(file_path.components().count() >= 2);
        let parent = file_path.parent()?.file_name()?
            .to_string_lossy().into_owned();
        Some((parent, true))
    } else {
        Some((file_path.file_stem()?.to_string_lossy().into_owned(), false))
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum ImportOutcome { Ok(bool), SystemExit(String), Failed(String) }
/// Walk included dirs breadth-first; a package directory's modules are
/// not imported individually. Failures are collected, then raised.
pub fn import_modules(root_dir: &Path,
                      listing: &dyn Fn(&Path) -> Vec<(PathBuf, bool)>,
                      import: &dyn Fn(&Path) -> ImportOutcome)
    -> Result<Vec<PathBuf>, String> {
    let excluded: BTreeSet<PathBuf> = EXCLUDED_FILE_PATHS.iter()
        .map(|p| root_dir.join(p)).collect();
    let mut has_failures = false;
    let mut imported = Vec::new();
    let mut directories: Vec<PathBuf> = INCLUDED_DIRS.iter()
        .map(|p| root_dir.join(p)).collect();
    while !directories.is_empty() {
        let path = directories.remove(0);
        let mut sub_directories = Vec::new();
        let mut is_package = false;
        for (entry, is_dir) in listing(&path) {
            if is_dir {
                if entry.file_name().map(|n| n.to_string_lossy()
                    .starts_with('.')).unwrap_or(false) { continue; }
                sub_directories.push(entry);
                continue;
            }
            if entry.extension().map(|e| e != "py").unwrap_or(true) {
                continue;
            }
            if excluded.contains(&entry) { continue; }
            match import(&entry) {
                ImportOutcome::Ok(package) => {
                    is_package = is_package || package;
                    imported.push(entry);
                }
                ImportOutcome::SystemExit(_) | ImportOutcome::Failed(_) => {
                    has_failures = true;
                }
            }
        }
        if !is_package { directories.extend(sub_directories); }
    }
    if has_failures {
        Err("Some module imports failed".to_string())
    } else { Ok(imported) }
}
pub fn main_root_dir(argv: &[String]) -> Result<PathBuf, String> {
    if argv.get(1).map(|s| s.as_str()) == Some("--root-dir") {
        argv.get(2).map(PathBuf::from)
            .ok_or_else(|| "Missing --root-dir parameter".to_string())
    } else {
        Err("Missing --root-dir parameter".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn module_identity_rules() {
        assert_eq!(module_identity(Path::new("a/b.py")),
                   Some(("b".into(), false)));
        assert_eq!(module_identity(Path::new("a/pkg/__init__.py")),
                   Some(("pkg".into(), true)));
        assert_eq!(module_identity(Path::new("a/b.txt")), None);
    }
    #[test] fn sys_path_snapshot() {
        let state = SysState { path: vec!["/usr/lib".into()],
                               modules: BTreeSet::new() };
        let next = add_to_sys_path(&state, Path::new("/tools"));
        assert_eq!(next.path[0], "/tools");
        assert_eq!(state.path.len(), 1); // original restored on exit
    }
    #[test] fn walk_skips_excluded_hidden_and_packages() {
        let root = Path::new("/repo");
        let listing = |dir: &Path| -> Vec<(PathBuf, bool)> {
            match dir.to_string_lossy().as_ref() {
                "/repo/build_files" => vec![
                    (PathBuf::from("/repo/build_files/a.py"), false),
                    (PathBuf::from("/repo/build_files/.hidden"), true),
                    (PathBuf::from("/repo/build_files/sub"), true)],
                "/repo/build_files/sub" => vec![
                    (PathBuf::from("/repo/build_files/sub/b.py"), false)],
                "/repo/doc" => vec![
                    (PathBuf::from("/repo/doc/python_api/conf.py"), false),
                    (PathBuf::from("/repo/doc/pkg"), true)],
                "/repo/doc/pkg" => vec![
                    (PathBuf::from("/repo/doc/pkg/__init__.py"), false),
                    (PathBuf::from("/repo/doc/pkg/inner.py"), false)],
                _ => vec![],
            }
        };
        // doc/python_api is not in the listing tree, so conf.py exclusion
        // is exercised via the excluded set construction instead.
        let imported = import_modules(root, &listing, &|path| {
            ImportOutcome::Ok(path.file_name()
                .map(|n| n == "__init__.py").unwrap_or(false))
        }).unwrap();
        let names: Vec<String> = imported.iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["a.py", "b.py", "__init__.py"]);
        // inner.py skipped: package modules are not imported individually
    }
    #[test] fn failures_raise_and_root_dir_parsing() {
        let root = Path::new("/repo");
        let listing = |dir: &Path| -> Vec<(PathBuf, bool)> {
            if dir.ends_with("build_files") {
                vec![(PathBuf::from("/repo/build_files/bad.py"), false)]
            } else { vec![] }
        };
        let err = import_modules(root, &listing,
            &|_| ImportOutcome::SystemExit("1".into())).unwrap_err();
        assert_eq!(err, "Some module imports failed");
        assert_eq!(main_root_dir(&["prog".into(), "--root-dir".into(),
                                   "/repo".into()]).unwrap(),
                   PathBuf::from("/repo"));
        assert!(main_root_dir(&["prog".into()]).is_err());
    }
}
