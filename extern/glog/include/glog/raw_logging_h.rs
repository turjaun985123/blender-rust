//! glog raw logging for low-level/signal contexts.
//!
//! Third-party: BSD-3-Clause (Google Inc., see extern COPYING). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/glog/include/glog/raw_logging.h";
pub const ORIGINAL_LINES: u32 = 180;
pub const STATUS: &str = "written-partial: async-signal-safe write(2) path modelled as formatting + sink callback; no raw fd writes";

pub type LogSeverity = i32;
pub const GLOG_INFO: LogSeverity = 0;
pub const GLOG_WARNING: LogSeverity = 1;
pub const GLOG_ERROR: LogSeverity = 2;
pub const GLOG_FATAL: LogSeverity = 3;

/// Format one raw log line: "RAW: file:line: message\n" shape used by
/// RawLog__ before writing to stderr.
pub fn format_raw(severity: LogSeverity, file: &str, line: i32, message: &str) -> String {
    let name = ["INFO", "WARNING", "ERROR", "FATAL"]
        [severity.clamp(GLOG_INFO, GLOG_FATAL) as usize];
    format!("RAW: {file}:{line}: {name}: {message}\n")
}
/// RawLog__ model: emit through `write` (stderr upstream), returning
/// bytes written. FATAL is reported so the caller can abort.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RawOutcome { Logged, Fatal }
pub fn raw_log<F: FnMut(&str)>(severity: LogSeverity, file: &str, line: i32,
                               message: &str, mut write: F) -> RawOutcome {
    write(&format_raw(severity, file, line, message));
    if severity >= GLOG_FATAL { RawOutcome::Fatal } else { RawOutcome::Logged }
}
/// RawLogStub__ (stripped builds): discards, never fatal.
pub fn raw_log_stub(_severity: LogSeverity, _file: &str, _line: i32, _message: &str) -> RawOutcome {
    RawOutcome::Logged
}
pub fn raw_log_info<F: FnMut(&str)>(file: &str, line: i32, message: &str, w: F) -> RawOutcome {
    raw_log(GLOG_INFO, file, line, message, w)
}
pub fn raw_log_warning<F: FnMut(&str)>(file: &str, line: i32, message: &str, w: F) -> RawOutcome {
    raw_log(GLOG_WARNING, file, line, message, w)
}
pub fn raw_log_error<F: FnMut(&str)>(file: &str, line: i32, message: &str, w: F) -> RawOutcome {
    raw_log(GLOG_ERROR, file, line, message, w)
}
pub fn raw_log_fatal<F: FnMut(&str)>(file: &str, line: i32, message: &str, w: F) -> RawOutcome {
    raw_log(GLOG_FATAL, file, line, message, w)
}
/// RAW_VLOG gate on the global verbose level.
pub fn raw_vlog<F: FnMut(&str)>(verbose_level: i32, flags_v: i32, file: &str,
                                line: i32, message: &str, w: F) -> Option<RawOutcome> {
    if flags_v >= verbose_level { Some(raw_log(GLOG_INFO, file, line, message, w)) } else { None }
}
/// RAW_CHECK: Ok, or fatal outcome plus the formatted line.
pub fn raw_check(condition: bool, message: &str, file: &str, line: i32) -> Result<(), String> {
    if condition { Ok(()) }
    else { Err(format_raw(GLOG_FATAL, file, line, &format!("Check failed: {message}"))) }
}
/// RAW_DCHECK is RAW_CHECK in debug, no-op in release.
pub fn raw_dcheck(condition: bool, message: &str, file: &str, line: i32) -> Result<(), String> {
    if cfg!(debug_assertions) { raw_check(condition, message, file, line) } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formats_and_fatal() {
        let mut out = String::new();
        let r = raw_log_warning("a.cc", 3, "careful", |s| out.push_str(s));
        assert_eq!(r, RawOutcome::Logged);
        assert_eq!(out, "RAW: a.cc:3: WARNING: careful\n");
        assert_eq!(raw_log_fatal("a.cc", 4, "die", |_| {}), RawOutcome::Fatal);
        assert_eq!(raw_log_stub(GLOG_FATAL, "a.cc", 4, "die"), RawOutcome::Logged);
    }
    #[test]
    fn vlog_and_check() {
        assert!(raw_vlog(2, 1, "f", 1, "m", |_| {}).is_none());
        assert!(raw_vlog(1, 1, "f", 1, "m", |_| {}).is_some());
        assert!(raw_check(false, "x > 0", "f", 9).is_err());
    }
}
