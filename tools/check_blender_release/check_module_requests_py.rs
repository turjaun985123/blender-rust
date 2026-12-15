//! Release check: bundled requests imports and can reach the buildbot over HTTPS.
//!
//! Converted from upstream Blender `tools/check_blender_release/check_module_requests.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_blender_release/check_module_requests.py";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";


/// One probe: a test name and the script (under `scripts/`) it runs
/// inside Blender via the shared `check_utils` machinery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestCase {
    pub name: &'static str,
    pub script: &'static str,
}

pub const TEST_CASES: &[TestCase] = &[
    TestCase { name: "test_requestsImports", script: "requests_import" },
    TestCase { name: "test_requestsBasicHttpAccess", script: "requests_basic_access" },
];

/// Run every probe through the caller's runner; collect failures with
/// the same message shape as the original assertion.
pub fn run_all<F>(mut run: F) -> Vec<String>
where
    F: FnMut(&str) -> (bool, String),
{
    let mut failures = Vec::new();
    for case in TEST_CASES {
        let (ok, stderr) = run(case.script);
        if !ok {
            failures.push(format!(
                "{}: Failed to run script {} in Blender.\nError output:\n{}",
                case.name, case.script, stderr
            ));
        }
    }
    failures
}

/// Entry point decision: slice argv at `--`, hand the head to the test
/// runner; the tail is parsed by `check_utils` when a probe runs.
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
    fn cases_and_failures() {
        assert!(!TEST_CASES.is_empty());
        assert!(run_all(|_| (true, String::new())).is_empty());
        assert_eq!(run_all(|_| (false, "x".into())).len(), TEST_CASES.len());
    }
}
