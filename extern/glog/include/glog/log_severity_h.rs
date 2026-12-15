//! glog severity levels and names.
//!
//! Third-party: BSD-3-Clause (Google Inc., see extern COPYING). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/glog/include/glog/log_severity.h";
pub const ORIGINAL_LINES: u32 = 92;
pub const STATUS: &str = "written";

pub type LogSeverity = i32;
pub const GLOG_INFO: LogSeverity = 0;
pub const GLOG_WARNING: LogSeverity = 1;
pub const GLOG_ERROR: LogSeverity = 2;
pub const GLOG_FATAL: LogSeverity = 3;
pub const NUM_SEVERITIES: usize = 4;
// Abbreviated names (absent upstream under GLOG_NO_ABBREVIATED_SEVERITIES).
pub const INFO: LogSeverity = GLOG_INFO;
pub const WARNING: LogSeverity = GLOG_WARNING;
pub const ERROR: LogSeverity = GLOG_ERROR;
pub const FATAL: LogSeverity = GLOG_FATAL;
/// DFATAL is FATAL in debug, ERROR in release (NDEBUG).
pub const DFATAL_LEVEL: LogSeverity = if cfg!(debug_assertions) { FATAL } else { ERROR };
pub const DEBUG_MODE: i32 = if cfg!(debug_assertions) { 1 } else { 0 };
pub const LOG_SEVERITY_NAMES: [&str; NUM_SEVERITIES] = ["INFO", "WARNING", "ERROR", "FATAL"];

pub fn severity_name(severity: LogSeverity) -> Option<&'static str> {
    LOG_SEVERITY_NAMES.get(severity as usize).copied()
}
pub fn is_valid_severity(severity: LogSeverity) -> bool {
    (0..NUM_SEVERITIES as LogSeverity).contains(&severity)
}
/// Clamp into [0, NUM_SEVERITIES-1] as callers widely assume.
pub fn normalize_severity(severity: LogSeverity) -> LogSeverity {
    severity.clamp(GLOG_INFO, GLOG_FATAL)
}
pub fn severity_from_name(name: &str) -> Option<LogSeverity> {
    match name.to_ascii_uppercase().as_str() {
        "INFO" => Some(INFO), "WARNING" => Some(WARNING),
        "ERROR" => Some(ERROR), "FATAL" => Some(FATAL),
        "DFATAL" => Some(DFATAL_LEVEL),
        _ => None,
    }
}
/// Single-letter prefix used in log line headers (I/W/E/F).
pub fn severity_char(severity: LogSeverity) -> char {
    match normalize_severity(severity) {
        GLOG_INFO => 'I', GLOG_WARNING => 'W', GLOG_ERROR => 'E', _ => 'F',
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_round_trip() {
        for s in 0..NUM_SEVERITIES as i32 {
            assert_eq!(severity_from_name(severity_name(s).unwrap()), Some(s));
        }
        assert_eq!(severity_name(9), None);
        assert_eq!(normalize_severity(-3), INFO);
        assert_eq!(normalize_severity(99), FATAL);
        assert_eq!(severity_char(WARNING), 'W');
    }
}
