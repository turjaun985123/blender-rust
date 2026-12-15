//! Aggregate release-check suite: loads every module/static-binary test case.
//!
//! Converted from upstream Blender `tools/check_blender_release/check_release.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_blender_release/check_release.py";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written";


/// Test-case groups loaded into the suite, in load order.
pub const SUITE_GROUPS: &[&str] = &[
    "check_module_enabled.UnitTesting",
    "check_module_numpy.UnitTesting",
    "check_module_requests.UnitTesting",
    "check_static_binaries.UnitTesting",
];

/// Individual probes across all groups (script names; the static-binary
/// group checks the directory instead of running a script).
pub const SUITE_PROBES: &[&str] = &[
    "modules_enabled",
    "numpy_import",
    "numpy_basic_operation",
    "requests_import",
    "requests_basic_access",
    "test_directoryIsStatic",
];

/// `load_tests` equivalent: append the groups to any standard tests the
/// loader already collected (the pattern argument is unused upstream).
pub fn load_tests(standard_tests: &[String]) -> Vec<String> {
    let mut suite = standard_tests.to_vec();
    suite.extend(SUITE_GROUPS.iter().map(|s| s.to_string()));
    suite
}

/// Entry point: slice argv at `--`; the head goes to the test runner,
/// the tail (e.g. `--directory ...`) is parsed by the checks.
pub fn main_plan(argv: &[String]) -> (Vec<String>, Vec<String>) {
    match argv.iter().position(|a| a == "--") {
        Some(i) => (argv[..i].to_vec(), argv[i + 1..].to_vec()),
        None => (argv.to_vec(), Vec::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn suite_loads_all_groups() {
        let suite = load_tests(&["preexisting".to_string()]);
        assert_eq!(suite.len(), 1 + SUITE_GROUPS.len());
        assert_eq!(suite[1], "check_module_enabled.UnitTesting");
        let (head, tail) = main_plan(&["check_release.py".into(), "--".into(), "--directory".into(), "rel".into()]);
        assert_eq!(head.len(), 1);
        assert_eq!(tail.len(), 2);
    }
}
