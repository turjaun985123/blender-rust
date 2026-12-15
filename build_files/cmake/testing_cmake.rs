//! GTest/CTest registration: suite libs, executables, env vars, single-binary mode.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/cmake/testing.cmake";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 410;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: add_test/gtest_add_tests/target creation recorded as actions";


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
    DeclaredCallable { kind: "function", name: "get_blender_test_install_dir", args: "VARIABLE_NAME" },
    DeclaredCallable { kind: "function", name: "blender_test_set_envvars", args: "testname envvar_list" },
    DeclaredCallable { kind: "function", name: "blender_src_gtest_ex", args: "" },
    DeclaredCallable { kind: "function", name: "blender_add_ctests", args: "" },
    DeclaredCallable { kind: "function", name: "blender_add_test_suite_lib", args: "name sources includes includes_sys library_deps" },
    DeclaredCallable { kind: "function", name: "blender_add_test_executable_impl", args: "name sources includes includes_sys library_deps" },
    DeclaredCallable { kind: "function", name: "blender_add_test_suite_executable", args: "name sources includes includes_sys library_deps" },
    DeclaredCallable { kind: "function", name: "blender_add_test_executable", args: "name sources includes includes_sys library_deps" },
    DeclaredCallable { kind: "function", name: "blender_add_test_performance_executable", args: "name sources includes includes_sys library_deps" },
];
pub const FIND_PACKAGES: &[&str] = &[

];
pub const INCLUDES: &[&str] = &[
    "GTest",
];
pub const SET_VARIABLES: &[&str] = &[
    "_lsan_options",
    "_asan_options",
    "options",
    "oneValueArgs",
    "multiValueArgs",
    "TARGET_NAME",
    "TEST_INC",
    "TEST_INC_SYS",
    "MANIFEST",
    "_test_release_dir",
    "common_sources",
    "_test_name",
];

/// Whether the original declares a callable with this name.
pub fn declares(name: &str) -> bool { CALLABLES.iter().any(|c| c.name == name) }
/// Recorded actions for the file's top-level includes and package probes.
pub fn top_level_actions() -> Vec<Action> {
    let mut v: Vec<Action> = INCLUDES.iter().map(|p| Action::Include { path: p }).collect();
    v.extend(FIND_PACKAGES.iter().map(|n| Action::FindPackage { name: n, required: false }));
    v
}

/// Test executable target name for a suite.
pub fn test_target_name(name: &str) -> String { format!("{}_test", name) }
/// Suite library name in single-binary mode.
pub fn suite_lib_name(name: &str) -> String { format!("{}_tests", name) }
/// Per-source test name: prefix with the suite name when missing, then
/// strip a trailing `_test`/`_tests` (the target adds `_test` back).
pub fn per_source_test_name(suite: &str, source_file: &str) -> String {
    let stem = source_file.rsplit('/').next().unwrap_or(source_file);
    let stem = stem.rsplit_once('.').map(|(s, _)| s).unwrap_or(stem);
    let mut name = if stem.starts_with(&format!("{}_", suite)) {
        stem.to_string()
    } else {
        format!("{}_{}", suite, stem)
    };
    for suffix in ["_tests", "_test"] {
        if let Some(s) = name.strip_suffix(suffix) { name = s.to_string(); break; }
    }
    name
}
/// Release-data dir passed as `--test-release-dir`.
pub fn test_release_dir(install_dir: &str, version: &str, apple: bool,
                        install_portable: bool) -> String {
    if apple {
        format!("{}/Blender.app/Contents/Resources/{}", install_dir, version)
    } else if install_portable {
        format!("{}/{}", install_dir, version)
    } else {
        format!("{}/share/blender/{}", install_dir, version)
    }
}
/// Sanitizer/coverage environment entries for a test.
pub fn test_envvars(with_asan: bool, with_coverage_clang: bool) -> Vec<String> {
    let mut env = Vec::new();
    if with_asan {
        env.push("ASAN_OPTIONS=detect_leaks=0".into());
        env.push("LSAN_OPTIONS=suppressions=lsan.supp".into());
    }
    if with_coverage_clang {
        env.push("LLVM_PROFILE_FILE=default.profraw".into());
    }
    env
}
/// How a suite is registered, by WITH_TESTS_SINGLE_BINARY / WITH_GTESTS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Registration { Skipped, SingleBinary, PerSuite, PerSource }
pub fn registration(with_gtests: bool, single_binary: bool,
                    suite_lib: bool) -> Registration {
    if !with_gtests {
        Registration::Skipped
    } else if single_binary {
        Registration::SingleBinary
    } else if suite_lib {
        Registration::PerSuite
    } else {
        Registration::PerSource
    }
}
/// Extra link items in `blender_src_gtest_ex`.
pub fn gtest_link_items(with_tbb: bool, with_openimagedenoise: bool) -> Vec<&'static str> {
    let mut v = vec!["bf_testing_main", "extern_gtest"];
    if with_tbb { v.push("bf::dependencies::optional::tbb"); }
    if with_openimagedenoise { v.push("bf::dependencies::optional::openimagedenoise"); }
    v
}
/// `blender_add_ctests` with no arguments is a fatal error.
pub fn ctests_args_ok(arg_count: usize) -> Result<(), &'static str> {
    if arg_count == 0 {
        Err("No arguments supplied to blender_add_ctests()")
    } else {
        Ok(())
    }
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
