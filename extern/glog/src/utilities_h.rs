//! Rust port of upstream `extern/glog/src/utilities.h` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., glog; see extern/glog/COPYING)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/glog/src/utilities.h";
pub const ORIGINAL_LINES: u32 = 240;
pub const STATUS: &str = "written-partial: unported C body: platform CycleClock/GetTID declarations, atomic CAS intrinsics";

use std::sync::atomic::{AtomicI32, AtomicI64, Ordering};
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CrashReason { pub filename: String, pub line_number: i32, pub message: String }
pub const GLOG_INTERNAL_NAMESPACE: &str = "google::glog_internal_namespace_";
pub fn sync_val_compare_and_swap(cell: &AtomicI32, old: i32, new: i32) -> i32 {
    // Returns previous value, like __sync_val_compare_and_swap.
    match cell.compare_exchange(old, new, Ordering::SeqCst, Ordering::SeqCst) {
        Ok(prev) | Err(prev) => prev,
    }
}
pub fn sync_val_compare_and_swap_i64(cell: &AtomicI64, old: i64, new: i64) -> i64 {
    match cell.compare_exchange(old, new, Ordering::SeqCst, Ordering::SeqCst) {
        Ok(prev) | Err(prev) => prev,
    }
}
pub fn atomic_increment(cell: &AtomicI32, delta: i32) -> i32 {
    cell.fetch_add(delta, Ordering::SeqCst) + delta
}
pub trait Utilities {
    fn cycle_clock_now(&self) -> i64;
    fn wall_time_now(&self) -> f64;
    fn get_tid(&self) -> i64;
    fn get_main_thread_pid(&self) -> i64;
}
#[derive(Clone, Copy, Debug)]
pub struct FixedUtilities { pub cycles: i64, pub wall: f64, pub tid: i64, pub main_pid: i64 }
impl Utilities for FixedUtilities {
    fn cycle_clock_now(&self) -> i64 { self.cycles }
    fn wall_time_now(&self) -> f64 { self.wall }
    fn get_tid(&self) -> i64 { self.tid }
    fn get_main_thread_pid(&self) -> i64 { self.main_pid }
}
pub fn dump_stack_trace_to_string(frames: &[u64]) -> String {
    frames.iter().map(|pc| format!("    @ {pc:#x}\n")).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn cas_semantics() {
        let c = AtomicI32::new(5);
        assert_eq!(sync_val_compare_and_swap(&c, 5, 9), 5);
        assert_eq!(c.load(Ordering::SeqCst), 9);
        assert_eq!(sync_val_compare_and_swap(&c, 5, 1), 9); // fails, returns current
        assert_eq!(atomic_increment(&c, 1), 10);
    }
}
