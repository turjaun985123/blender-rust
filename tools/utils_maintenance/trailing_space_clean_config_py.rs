//! Rust conversion of upstream Blender tool `tools/utils_maintenance/trailing_space_clean_config.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_maintenance/trailing_space_clean_config.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 62;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: source-tree walk for CMake files recorded as an action, not executed";

/// Relative paths cleaned by default (directories, then loose files).
pub const PATHS_RELATIVE: &[&str] = &[
    "build_files/build_environment/cmake", "build_files/cmake",
    "doc/python_api", "intern/clog", "intern/cycles", "intern/ghost",
    "intern/guardedalloc", "intern/memutil", "scripts/modules",
    "scripts", "source", "tests",
    "GNUmakefile", "make.bat",
];

/// Absolute default paths under `source_dir`.
pub fn paths(source_dir: &str) -> Vec<String> {
    PATHS_RELATIVE.iter().map(|p| format!("{source_dir}/{p}")).collect()
}

/// Extra files appended by the original's tree walk: every
/// `CMakeLists.txt` and `*.cmake` outside hidden directories.
pub fn is_cmake_file(filename: &str) -> bool {
    filename == "CMakeLists.txt" || filename.ends_with(".cmake")
}

pub fn files_from_listing(entries: &[String]) -> Vec<String> {
    entries.iter().filter(|path| {
        let name = path.rsplit('/').next().unwrap_or(path);
        !path.split('/').any(|p| p.starts_with('.')) && is_cmake_file(name)
    }).cloned().collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action { WalkTree(String) }

pub fn plan(source_dir: &str) -> Vec<Action> { vec![Action::WalkTree(source_dir.to_string())] }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn config() {
        assert_eq!(paths("/src").len(), PATHS_RELATIVE.len());
        assert!(is_cmake_file("CMakeLists.txt") && is_cmake_file("x.cmake"));
        assert_eq!(files_from_listing(&["a/CMakeLists.txt".into(), ".git/x.cmake".into()]),
                   vec!["a/CMakeLists.txt"]);
    }
}
