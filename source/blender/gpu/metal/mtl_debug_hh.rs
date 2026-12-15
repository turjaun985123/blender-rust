//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_debug.hh` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_debug.hh";
pub const ORIGINAL_LINES: u32 = 53;
pub const STATUS: &str = "written";

//! Debug-logging surface: a named log reference plus severity macros in
//! the original become a level, a global enable flag and recorded entries.
use std::sync::atomic::{AtomicBool, Ordering};

pub const LOG_NAME: &str = "gpu.metal";
static DEBUG_GPU: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogSeverity { Debug, Warn, Error }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogEntry { pub severity: LogSeverity, pub message: String, pub backtrace: bool }

#[derive(Clone, Debug, Default)]
pub struct MtlDebugLog { pub entries: Vec<LogEntry> }
impl MtlDebugLog {
    pub fn new() -> Self { Self::default() }
    /// Mirrors the macro gate: nothing is emitted unless GPU debug is on.
    /// Errors additionally request a backtrace, as upstream does.
    pub fn emit(&mut self, severity: LogSeverity, message: impl Into<String>) -> bool {
        if !debug_gpu_enabled() { return false; }
        self.entries.push(LogEntry { severity, message: message.into(),
            backtrace: severity == LogSeverity::Error });
        true
    }
    pub fn error(&mut self, m: impl Into<String>) -> bool { self.emit(LogSeverity::Error, m) }
    pub fn warn(&mut self, m: impl Into<String>) -> bool { self.emit(LogSeverity::Warn, m) }
    pub fn debug(&mut self, m: impl Into<String>) -> bool { self.emit(LogSeverity::Debug, m) }
    pub fn count(&self, s: LogSeverity) -> usize {
        self.entries.iter().filter(|e| e.severity == s).count()
    }
}
pub fn set_debug_gpu(enabled: bool) { DEBUG_GPU.store(enabled, Ordering::Relaxed); }
pub fn debug_gpu_enabled() -> bool { DEBUG_GPU.load(Ordering::Relaxed) }
/// Declared here, defined in the .mm counterpart.
pub fn mtl_debug_init() -> MtlDebugLog { MtlDebugLog::new() }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn gated_by_flag() {
        set_debug_gpu(false);
        let mut log = mtl_debug_init();
        assert!(!log.error("boom")); assert!(log.entries.is_empty());
        set_debug_gpu(true);
        assert!(log.error("boom")); assert!(log.warn("careful"));
        assert!(log.entries[0].backtrace); assert!(!log.entries[1].backtrace);
        assert_eq!(log.count(LogSeverity::Error), 1);
        set_debug_gpu(false);
    }
}
