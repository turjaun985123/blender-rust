//! Rust mirror of `source/blender/draw/engines/eevee/eevee_lightcache.cc` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_lightcache.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 367;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: depsgraph evaluation, GPU context handling and threaded bake execution omitted; job state machine, progress/cancel and result-merge logic mirrored";

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BakePhase { Idle, Setup, Baking, Updating, Finished, Cancelled, Failed }

/// Bake result for one probe, merged into the scene light cache on
/// update steps (the original writes into DNA lightcache data).
#[derive(Debug, Clone, PartialEq)]
pub struct ProbeBakeResult {
    pub probe_name: String,
    pub irradiance_samples: Vec<[f32; 4]>,
    pub valid: bool,
}

/// Mirror of the internal `LightBake` job object.
#[derive(Debug)]
pub struct LightBake {
    pub phase: BakePhase,
    pub frame: i32,
    pub delay_ms: i32,
    pub total_steps: u32,
    pub done_steps: u32,
    pub results: Mutex<Vec<ProbeBakeResult>>,
    pub stop_requested: AtomicBool,
    pub context_enabled: bool,
    pub report: String,
}
impl LightBake {
    pub fn new(frame: i32, delay_ms: i32, total_steps: u32) -> Self {
        Self { phase: BakePhase::Idle, frame, delay_ms: delay_ms.max(0),
               total_steps: total_steps.max(1), done_steps: 0,
               results: Mutex::new(Vec::new()),
               stop_requested: AtomicBool::new(false),
               context_enabled: false, report: String::new() }
    }
    pub fn context_enable(&mut self) { self.context_enabled = true; }
    pub fn context_disable(&mut self) { self.context_enabled = false; }
    pub fn request_stop(&self) { self.stop_requested.store(true, Ordering::Relaxed); }
    pub fn should_break(&self) -> bool { self.stop_requested.load(Ordering::Relaxed) }
    pub fn progress(&self) -> f32 {
        self.done_steps as f32 / self.total_steps as f32
    }
    /// Record a finished probe result under the result mutex.
    pub fn push_result(&self, result: ProbeBakeResult) {
        if let Ok(mut guard) = self.results.lock() { guard.push(result); }
    }
    /// One bake step. Returns false when the job should stop.
    pub fn step(&mut self, result: Option<ProbeBakeResult>) -> bool {
        if self.should_break() {
            self.phase = BakePhase::Cancelled;
            return false;
        }
        self.phase = BakePhase::Baking;
        if let Some(r) = result { self.push_result(r); }
        self.done_steps += 1;
        if self.done_steps >= self.total_steps {
            self.phase = BakePhase::Finished;
            return false;
        }
        true
    }
    /// `run`: setup, steps until done/cancelled, final update.
    pub fn run(&mut self, mut step_fn: impl FnMut(u32) -> Option<ProbeBakeResult>) {
        self.phase = BakePhase::Setup;
        self.context_enable();
        loop {
            let next = self.done_steps;
            if !self.step(step_fn(next)) { break; }
        }
        self.phase = if self.should_break() { BakePhase::Cancelled } else { BakePhase::Finished };
        self.context_disable();
        self.update_report();
    }
    fn update_report(&mut self) {
        let n = self.results.lock().map(|g| g.len()).unwrap_or(0);
        self.report = format!("Baked {} probe(s), {}/{} steps, phase {:?}",
                              n, self.done_steps, self.total_steps, self.phase);
    }
    /// Merge results into a name -> samples cache (update callback).
    pub fn merge_into_cache(&self, cache: &mut Vec<ProbeBakeResult>) -> usize {
        let Ok(guard) = self.results.lock() else { return 0 };
        let mut merged = 0;
        for r in guard.iter().filter(|r| r.valid) {
            if let Some(existing) = cache.iter_mut().find(|c| c.probe_name == r.probe_name) {
                *existing = r.clone();
            } else {
                cache.push(r.clone());
            }
            merged += 1;
        }
        merged
    }
    pub fn delete_resources(&mut self) {
        if let Ok(mut guard) = self.results.lock() { guard.clear(); }
        self.phase = BakePhase::Idle;
        self.done_steps = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn run_to_finish_and_merge() {
        let mut bake = LightBake::new(1, 0, 2);
        bake.run(|i| Some(ProbeBakeResult {
            probe_name: format!("P{}", i),
            irradiance_samples: vec![[1.0, 1.0, 1.0, 1.0]], valid: true }));
        assert_eq!(bake.phase, BakePhase::Finished);
        assert_eq!(bake.progress(), 1.0);
        let mut cache = Vec::new();
        assert_eq!(bake.merge_into_cache(&mut cache), 2);
        assert_eq!(cache.len(), 2);
    }
    #[test]
    fn cancel_stops() {
        let mut bake = LightBake::new(1, 0, 10);
        bake.request_stop();
        bake.run(|_| None);
        assert_eq!(bake.phase, BakePhase::Cancelled);
        assert_eq!(bake.done_steps, 0);
    }
}
