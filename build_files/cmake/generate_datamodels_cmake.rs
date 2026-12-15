//! Custom target regenerating datamodels via the tools script.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/cmake/generate_datamodels.cmake";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 13;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: add_custom_target/Python execution recorded as actions";


/// A recorded build-system action (execution is the caller's job).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    FindPackage { name: &'static str, required: bool },
    Include { path: &'static str },
    SetVariable { name: String, value: String },
    Message { level: &'static str, text: String },
    RunCommand { argv: Vec<String> },
    CreateTarget { name: String, kind: &'static str },
}
/// One function/macro declared by the original file.
#[derive(Clone, Copy, Debug)]
pub struct DeclaredCallable {
    pub kind: &'static str, // "function" or "macro"
    pub name: &'static str,
    pub args: &'static str,
}
pub const CALLABLES: &[DeclaredCallable] = &[

];
pub const FIND_PACKAGES: &[&str] = &[

];
pub const INCLUDES: &[&str] = &[

];
pub const SET_VARIABLES: &[&str] = &[
    "GENERATE_DATAMODELS_SCRIPT",
];

/// Whether the original declares a callable with this name.
pub fn declares(name: &str) -> bool { CALLABLES.iter().any(|c| c.name == name) }
/// Recorded actions for the file's top-level includes and package probes.
pub fn top_level_actions() -> Vec<Action> {
    let mut v: Vec<Action> = INCLUDES.iter().map(|p| Action::Include { path: p }).collect();
    v.extend(FIND_PACKAGES.iter().map(|n| Action::FindPackage { name: n, required: false }));
    v
}

pub const SCRIPT_RELATIVE: &str = "tools/utils/make_generate_datamodels.py";
pub const TARGET_NAME: &str = "generate_datamodels";
pub const COMMENT: &str = "Generating datamodels";
/// The recorded custom-target definition for given source/binary dirs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomTarget {
    pub name: &'static str,
    pub command: Vec<String>,
    pub depends: Vec<String>,
    pub working_directory: String,
    pub comment: &'static str,
    pub verbatim: bool,
}
pub fn custom_target(python: &str, source_dir: &str, binary_dir: &str) -> CustomTarget {
    let script = format!("{}/{}", source_dir, SCRIPT_RELATIVE);
    CustomTarget {
        name: TARGET_NAME,
        command: vec![python.into(), script.clone(), source_dir.into()],
        depends: vec![script],
        working_directory: binary_dir.into(),
        comment: COMMENT,
        verbatim: true,
    }
}
pub fn actions(python: &str, source_dir: &str, binary_dir: &str) -> Vec<Action> {
    let t = custom_target(python, source_dir, binary_dir);
    vec![Action::CreateTarget { name: t.name.into(), kind: "custom" },
         Action::RunCommand { argv: t.command }]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_consistent() {
        for c in CALLABLES { assert!(declares(c.name)); }
        assert_eq!(top_level_actions().len(), INCLUDES.len() + FIND_PACKAGES.len());
    }
}
