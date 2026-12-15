//! Rust port of upstream `extern/glog/src/windows/glog/log_severity.h` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., glog; see extern/glog/COPYING)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/glog/src/windows/glog/log_severity.h";
pub const ORIGINAL_LINES: u32 = 96;
pub const STATUS: &str = "written";

pub type LogSeverity = i32;
pub const GLOG_INFO: LogSeverity = 0;
pub const GLOG_WARNING: LogSeverity = 1;
pub const GLOG_ERROR: LogSeverity = 2;
pub const GLOG_FATAL: LogSeverity = 3;
pub const NUM_SEVERITIES: usize = 4;
// Abbreviated names (suppressed upstream by GLOG_NO_ABBREVIATED_SEVERITIES).
pub const INFO: LogSeverity = GLOG_INFO;
pub const WARNING: LogSeverity = GLOG_WARNING;
pub const ERROR: LogSeverity = GLOG_ERROR;
pub const FATAL: LogSeverity = GLOG_FATAL;
pub const LOG_SEVERITY_NAMES: [&str; NUM_SEVERITIES] = ["INFO", "WARNING", "ERROR", "FATAL"];
pub const DFATAL_LEVEL: LogSeverity = if cfg!(debug_assertions) { FATAL } else { ERROR };
pub const DEBUG_MODE: i32 = if cfg!(debug_assertions) { 1 } else { 0 };
pub fn severity_name(s: LogSeverity) -> &'static str {
    LOG_SEVERITY_NAMES.get(s as usize).copied().unwrap_or("UNKNOWN")
}
pub fn is_valid_severity(s: LogSeverity) -> bool { (0..NUM_SEVERITIES as i32).contains(&s) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn severities() {
        assert_eq!((INFO, WARNING, ERROR, FATAL), (0, 1, 2, 3));
        assert_eq!(severity_name(FATAL), "FATAL");
        assert!(is_valid_severity(3) && !is_valid_severity(4));
    }
}
