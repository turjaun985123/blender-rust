//! Rust conversion of upstream Blender tool `tools/utils_ide/qtcreator/externaltools/qtc_project_update.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_ide/qtcreator/externaltools/qtc_project_update.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 40;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: CMakeCache read and generator subprocess recorded as actions, not executed";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action { ReadFile(String), Print(String), RunShell(String) }

/// Extract `CMAKE_HOME_DIRECTORY` from CMakeCache.txt contents.
pub fn cmake_find_source(cache_contents: &str) -> String {
    for line in cache_contents.lines() {
        if line.starts_with("CMAKE_HOME_DIRECTORY")
            && line[20..].starts_with(|c: char| !c.is_alphanumeric() && c != '_')
        {
            if let Some(eq) = line.find('=') { return line[eq + 1..].trim().to_string(); }
        }
    }
    String::new()
}

pub fn generator_command(source_dir: &str, project_dir: &str) -> Vec<String> {
    vec![
        "python".to_string(),
        format!("{source_dir}/tools/utils_ide/cmake_qtcreator_project.py"),
        "--build-dir".to_string(),
        project_dir.to_string(),
    ]
}

pub fn plan(project_dir: &str, cache_contents: &str) -> Vec<Action> {
    let source = cmake_find_source(cache_contents);
    let cmd = generator_command(&source, project_dir);
    vec![
        Action::ReadFile(format!("{project_dir}/CMakeCache.txt")),
        Action::Print(format!("{cmd:?}")),
        Action::RunShell(cmd.join(" ")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn parses_cache() {
        assert_eq!(cmake_find_source("CMAKE_HOME_DIRECTORY:INTERNAL=/src/blender\n"), "/src/blender");
        assert_eq!(cmake_find_source("OTHER=1\n"), "");
    }
}
