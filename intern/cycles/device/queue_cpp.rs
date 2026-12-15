//! Rust port of `intern/cycles/device/queue.cpp`: shared queue logic —
//! environment overrides, concurrent-state pool sizing from free memory,
//! and the debug timing hooks wrapped around kernel launches.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/queue.cpp";
pub const ORIGINAL_LINES: u32 = 171;
pub const STATUS: &str = "written";

use std::collections::HashMap;

/// Read an integer environment override, falling back when the variable
/// is absent or unparsable. `env` is injected so tests stay hermetic.
pub fn env_override(env: &HashMap<String, String>, name: &str, fallback: i64) -> i64 {
    match env.get(name) {
        Some(text) => text.trim().parse::<i64>().unwrap_or(fallback),
        None => fallback,
    }
}

/// Parameters for pool sizing (mirror of the header struct, kept local
/// so this file stands alone).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConcurrentStatesParams {
    pub baseline: i32,
    pub min: i32,
    pub max: i32,
    pub grow_percent: i32,
    pub reserve_percent: i32,
}

impl Default for ConcurrentStatesParams {
    fn default() -> Self {
        Self { baseline: 0, min: 65536, max: i32::MAX, grow_percent: 50, reserve_percent: 10 }
    }
}

/// Number of path states that fit concurrently: start from the baseline
/// (or the minimum), grow by `grow_percent` of what free memory affords
/// after reserving `reserve_percent`, then clamp to [min, max].
/// `state_size` is bytes per path state; zero size yields the minimum.
pub fn num_concurrent_states(
    params: &ConcurrentStatesParams,
    state_size: usize,
    free_memory: usize,
) -> i32 {
    if state_size == 0 {
        return params.min;
    }
    let reserve = free_memory * (params.reserve_percent.max(0) as usize) / 100;
    let usable = free_memory.saturating_sub(reserve);
    let affordable = usable / state_size;
    let grown = affordable * (params.grow_percent.max(0) as usize) / 100;
    let baseline = if params.baseline > 0 { params.baseline as usize } else { params.min as usize };
    let count = baseline.max(grown.min(affordable.max(baseline)));
    (count as i64).clamp(params.min as i64, params.max as i64) as i32
}

/// One timed kernel launch recorded by the debug hooks.
#[derive(Clone, Debug, PartialEq)]
pub struct KernelTiming {
    pub kernel: String,
    pub work_size: i32,
    pub elapsed_ms: f64,
}

/// Debug state machine: init resets, enqueue begin/end bracket a launch,
/// synchronise closes the frame. Times are supplied by the caller (the
/// original reads a wall clock) so behaviour is deterministic here.
#[derive(Clone, Debug, Default)]
pub struct QueueDebug {
    pub enabled: bool,
    pub active_kernel: Option<(String, i32, f64)>,
    pub timings: Vec<KernelTiming>,
    pub last_kernels_enqueued: Vec<String>,
    pub synchronisations: u64,
}

impl QueueDebug {
    pub fn new(enabled: bool) -> Self {
        Self { enabled, ..Self::default() }
    }
    pub fn debug_init_execution(&mut self) {
        self.timings.clear();
        self.last_kernels_enqueued.clear();
        self.active_kernel = None;
    }
    pub fn debug_enqueue_begin(&mut self, kernel: &str, work_size: i32, now_ms: f64) {
        if !self.last_kernels_enqueued.iter().any(|k| k == kernel) {
            self.last_kernels_enqueued.push(kernel.to_string());
        }
        if self.enabled {
            self.active_kernel = Some((kernel.to_string(), work_size, now_ms));
        }
    }
    pub fn debug_enqueue_end(&mut self, now_ms: f64) {
        if let Some((kernel, work_size, start)) = self.active_kernel.take() {
            self.timings.push(KernelTiming {
                kernel,
                work_size,
                elapsed_ms: (now_ms - start).max(0.0),
            });
        }
    }
    pub fn debug_synchronize(&mut self) {
        self.active_kernel = None;
        self.synchronisations += 1;
    }
    /// Kernels seen since init, for the "active kernels" debug print.
    pub fn debug_active_kernels(&self) -> &[String] {
        &self.last_kernels_enqueued
    }
    pub fn total_elapsed_ms(&self) -> f64 {
        self.timings.iter().map(|t| t.elapsed_ms).sum()
    }
    /// Slowest recorded launch, if any.
    pub fn slowest(&self) -> Option<&KernelTiming> {
        self.timings.iter().max_by(|a, b| a.elapsed_ms.total_cmp(&b.elapsed_ms))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn env_override_parsing() {
        let mut env = HashMap::new();
        env.insert("CYCLES_TEST".to_string(), " 42 ".to_string());
        env.insert("BAD".to_string(), "x".to_string());
        assert_eq!(env_override(&env, "CYCLES_TEST", 1), 42);
        assert_eq!(env_override(&env, "BAD", 7), 7);
        assert_eq!(env_override(&env, "MISSING", 9), 9);
    }
    #[test]
    fn pool_sizing_clamps() {
        let p = ConcurrentStatesParams::default();
        assert_eq!(num_concurrent_states(&p, 0, 1 << 30), p.min);
        assert_eq!(num_concurrent_states(&p, 1024, 0), p.min);
        let big = num_concurrent_states(&p, 64, 1 << 30);
        assert!(big > p.min);
        let capped = ConcurrentStatesParams { max: 100_000, ..p };
        assert_eq!(num_concurrent_states(&capped, 64, 1 << 30), 100_000);
    }
    #[test]
    fn debug_timing_flow() {
        let mut d = QueueDebug::new(true);
        d.debug_init_execution();
        d.debug_enqueue_begin("integrator_shade_surface", 1024, 10.0);
        d.debug_enqueue_end(25.0);
        d.debug_enqueue_begin("integrator_shade_surface", 512, 30.0);
        d.debug_enqueue_end(35.0);
        d.debug_synchronize();
        assert_eq!(d.timings.len(), 2);
        assert_eq!(d.total_elapsed_ms(), 20.0);
        assert_eq!(d.debug_active_kernels().len(), 1);
        assert_eq!(d.synchronisations, 1);
    }
}
