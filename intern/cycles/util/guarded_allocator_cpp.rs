//! Rust port of upstream Blender file `intern/cycles/util/guarded_allocator.cpp` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/guarded_allocator.cpp";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written";

//! Global allocation statistics backing the guarded allocator.
//! Upstream keeps a static Stats; here the counters are process-global
//! atomics with the same used/peak semantics.
use std::sync::atomic::{AtomicUsize, Ordering};
#[derive(Debug, Default)]
pub struct Stats { pub mem_used: AtomicUsize, pub mem_peak: AtomicUsize }
impl Stats {
    pub const fn new() -> Self {
        Self { mem_used: AtomicUsize::new(0), mem_peak: AtomicUsize::new(0) }
    }
    pub fn mem_alloc(&self, n: usize) {
        let used = self.mem_used.fetch_add(n, Ordering::Relaxed) + n;
        self.mem_peak.fetch_max(used, Ordering::Relaxed);
    }
    pub fn mem_free(&self, n: usize) {
        let _ = self.mem_used.fetch_update(Ordering::Relaxed, Ordering::Relaxed,
                                           |u| Some(u.saturating_sub(n)));
    }
}
static GLOBAL_STATS: Stats = Stats::new();
pub fn util_guarded_mem_alloc(n: usize) { GLOBAL_STATS.mem_alloc(n); }
pub fn util_guarded_mem_free(n: usize) { GLOBAL_STATS.mem_free(n); }
pub fn util_guarded_get_mem_used() -> usize { GLOBAL_STATS.mem_used.load(Ordering::Relaxed) }
pub fn util_guarded_get_mem_peak() -> usize { GLOBAL_STATS.mem_peak.load(Ordering::Relaxed) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn stats() {
        let s = Stats::new();
        s.mem_alloc(100); s.mem_alloc(50); s.mem_free(120);
        assert_eq!(s.mem_used.load(Ordering::Relaxed), 30);
        assert_eq!(s.mem_peak.load(Ordering::Relaxed), 150);
    }
}
