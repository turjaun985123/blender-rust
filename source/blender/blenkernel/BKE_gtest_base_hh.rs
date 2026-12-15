//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_gtest_base.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Base class for blenkernel tests: suite setup/teardown around each test case.
//! Omissions: googletest fixture inheritance; modelled as a guard struct with suite hooks.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_gtest_base.hh";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written-partial";

use std::sync::atomic::{AtomicBool, Ordering};

static SUITE_SETUP: AtomicBool = AtomicBool::new(false);

pub fn gtest_setup() { SUITE_SETUP.store(true, Ordering::SeqCst); }
pub fn gtest_teardown() { SUITE_SETUP.store(false, Ordering::SeqCst); }

/// Analogue of `BlenderGTestBase : public testing::Test`.
pub struct BlenderGTestBase {
    pub test_name: String,
}
impl BlenderGTestBase {
    pub fn set_up_test_suite() { gtest_setup(); }
    pub fn tear_down_test_suite() { gtest_teardown(); }
    pub fn new(test_name: impl Into<String>) -> Self {
        Self { test_name: test_name.into() }
    }
    pub fn suite_is_setup(&self) -> bool { SUITE_SETUP.load(Ordering::SeqCst) }
    /// Run one case with suite hooks, mirroring the fixture lifecycle.
    pub fn run_case<R>(&self, case: impl FnOnce() -> R) -> R {
        Self::set_up_test_suite();
        let result = case();
        Self::tear_down_test_suite();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixture_lifecycle() {
        let base = BlenderGTestBase::new("case");
        let inside = base.run_case(|| base.suite_is_setup());
        assert!(inside);
        assert!(!base.suite_is_setup());
    }
}
