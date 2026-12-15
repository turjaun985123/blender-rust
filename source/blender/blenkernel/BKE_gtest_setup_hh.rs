//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_gtest_setup.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Test-suite setup/teardown hooks for blenkernel gtest binaries.
//! Omissions: actual Blender global init/clear; this port tracks setup state idempotently.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_gtest_setup.hh";
pub const ORIGINAL_LINES: u32 = 16;
pub const STATUS: &str = "written-partial";

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static SETUP_DONE: AtomicBool = AtomicBool::new(false);
static SETUP_COUNT: AtomicUsize = AtomicUsize::new(0);

pub fn gtest_setup() {
    if !SETUP_DONE.swap(true, Ordering::SeqCst) {
        SETUP_COUNT.fetch_add(1, Ordering::SeqCst);
    }
}
pub fn gtest_teardown() {
    SETUP_DONE.store(false, Ordering::SeqCst);
}
pub fn gtest_is_setup() -> bool { SETUP_DONE.load(Ordering::SeqCst) }
pub fn gtest_setup_count() -> usize { SETUP_COUNT.load(Ordering::SeqCst) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn setup_idempotent() {
        gtest_setup(); gtest_setup();
        assert!(gtest_is_setup());
        gtest_teardown();
        assert!(!gtest_is_setup());
    }
}
