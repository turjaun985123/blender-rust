//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_debug.mm` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_debug.mm";
pub const ORIGINAL_LINES: u32 = 202;
pub const STATUS: &str = "written-partial: GPU capture manager and signpost/frame-timing native calls recorded as actions; timing aggregation is a CPU mirror";

//! Debug groups, frame timing and GPU capture scopes. Native capture and
//! signpost calls are recorded; group nesting and timing maths are real.
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub enum MtlDebugAction {
    PushGroup(String), PopGroup,
    BeginCapture { name: String }, EndCapture,
    CreateCaptureScope(String), BeginCaptureScope(String), EndCaptureScope(String),
    Signpost(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameTiming { pub cpu_ms: f64, pub gpu_ms: f64, pub frame_index: u64 }

#[derive(Clone, Debug, Default)]
pub struct TimingStats { pub frames: u64, pub cpu_total_ms: f64, pub gpu_total_ms: f64,
    pub cpu_max_ms: f64, pub gpu_max_ms: f64 }
impl TimingStats {
    pub fn record(&mut self, t: FrameTiming) {
        self.frames += 1; self.cpu_total_ms += t.cpu_ms; self.gpu_total_ms += t.gpu_ms;
        self.cpu_max_ms = self.cpu_max_ms.max(t.cpu_ms);
        self.gpu_max_ms = self.gpu_max_ms.max(t.gpu_ms);
    }
    pub fn cpu_average_ms(&self) -> f64 {
        if self.frames == 0 { 0.0 } else { self.cpu_total_ms / self.frames as f64 } }
    pub fn gpu_average_ms(&self) -> f64 {
        if self.frames == 0 { 0.0 } else { self.gpu_total_ms / self.frames as f64 } }
}

#[derive(Clone, Debug, Default)]
pub struct MtlDebugState {
    pub initialized: bool,
    pub group_stack: Vec<String>,
    pub capture_active: bool,
    pub capture_name: Option<String>,
    pub scopes: HashMap<String, bool>, // name -> currently capturing
    pub timings: Vec<FrameTiming>,
    pub stats: TimingStats,
    pub actions: Vec<MtlDebugAction>,
}
impl MtlDebugState {
    pub fn new() -> Self { Self::default() }
    pub fn mtl_debug_init(&mut self) { self.initialized = true; }
    pub fn debug_group_begin(&mut self, name: &str) {
        self.group_stack.push(name.to_string());
        self.actions.push(MtlDebugAction::PushGroup(name.to_string()));
        self.actions.push(MtlDebugAction::Signpost(name.to_string()));
    }
    /// Popping an empty stack is a no-op rather than a native imbalance.
    pub fn debug_group_end(&mut self) -> Option<String> {
        let name = self.group_stack.pop()?;
        self.actions.push(MtlDebugAction::PopGroup);
        Some(name)
    }
    pub fn group_depth(&self) -> usize { self.group_stack.len() }
    pub fn current_group(&self) -> Option<&str> { self.group_stack.last().map(String::as_str) }
    pub fn record_frame_timing(&mut self, t: FrameTiming) {
        self.timings.push(t); self.stats.record(t);
    }
    /// Consume accumulated timings, returning aggregate stats (upstream
    /// prints/reports them; here the caller owns presentation).
    pub fn process_frame_timings(&mut self) -> TimingStats {
        self.timings.clear();
        std::mem::take(&mut self.stats)
    }
    pub fn debug_capture_begin(&mut self, name: &str) -> bool {
        if self.capture_active { return false; }
        self.capture_active = true; self.capture_name = Some(name.to_string());
        self.actions.push(MtlDebugAction::BeginCapture { name: name.to_string() });
        true
    }
    pub fn debug_capture_end(&mut self) -> bool {
        if !self.capture_active { return false; }
        self.capture_active = false; self.capture_name = None;
        self.actions.push(MtlDebugAction::EndCapture);
        true
    }
    pub fn debug_capture_scope_create(&mut self, name: &str) {
        self.scopes.entry(name.to_string()).or_insert(false);
        self.actions.push(MtlDebugAction::CreateCaptureScope(name.to_string()));
    }
    pub fn debug_capture_scope_begin(&mut self, name: &str) -> bool {
        match self.scopes.get_mut(name) {
            Some(active) if !*active => { *active = true;
                self.actions.push(MtlDebugAction::BeginCaptureScope(name.to_string())); true }
            _ => false,
        }
    }
    pub fn debug_capture_scope_end(&mut self, name: &str) -> bool {
        match self.scopes.get_mut(name) {
            Some(active) if *active => { *active = false;
                self.actions.push(MtlDebugAction::EndCaptureScope(name.to_string())); true }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn groups_nest_and_pop() {
        let mut d = MtlDebugState::new(); d.mtl_debug_init();
        d.debug_group_begin("outer"); d.debug_group_begin("inner");
        assert_eq!(d.current_group(), Some("inner"));
        assert_eq!(d.debug_group_end().as_deref(), Some("inner"));
        assert_eq!(d.group_depth(), 1);
        d.debug_group_end(); assert_eq!(d.debug_group_end(), None);
    }
    #[test] fn capture_and_scopes_are_exclusive() {
        let mut d = MtlDebugState::new();
        assert!(d.debug_capture_begin("frame")); assert!(!d.debug_capture_begin("again"));
        assert!(d.debug_capture_end()); assert!(!d.debug_capture_end());
        d.debug_capture_scope_create("s");
        assert!(d.debug_capture_scope_begin("s")); assert!(!d.debug_capture_scope_begin("s"));
        assert!(d.debug_capture_scope_end("s")); assert!(!d.debug_capture_scope_begin("missing"));
    }
    #[test] fn timings_aggregate() {
        let mut d = MtlDebugState::new();
        d.record_frame_timing(FrameTiming { cpu_ms: 2.0, gpu_ms: 4.0, frame_index: 0 });
        d.record_frame_timing(FrameTiming { cpu_ms: 4.0, gpu_ms: 6.0, frame_index: 1 });
        let s = d.process_frame_timings();
        assert_eq!(s.frames, 2); assert_eq!(s.cpu_average_ms(), 3.0);
        assert_eq!(s.gpu_max_ms, 6.0); assert!(d.timings.is_empty());
    }
}
