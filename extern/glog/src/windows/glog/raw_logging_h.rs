//! Rust port of upstream `extern/glog/src/windows/glog/raw_logging.h` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., glog; see extern/glog/COPYING)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/glog/src/windows/glog/raw_logging.h";
pub const ORIGINAL_LINES: u32 = 184;
pub const STATUS: &str = "written-partial: unported C body: RAW_LOG/RAW_CHECK macro expansion and abort on fatal";

pub type LogSeverity = i32;
pub const RAW_INFO: LogSeverity = 0;
pub const RAW_WARNING: LogSeverity = 1;
pub const RAW_ERROR: LogSeverity = 2;
pub const RAW_FATAL: LogSeverity = 3;
pub fn raw_log_stub(severity: LogSeverity, file: &str, line: i32, message: &str) -> String {
    // RawLogStub__: used when raw logging compiled out; still formats.
    let c = match severity { 0 => 'I', 1 => 'W', 2 => 'E', 3 => 'F', _ => '?' };
    format!("{c} {file}:{line}] {message}\n")
}
pub fn raw_log(severity: LogSeverity, file: &str, line: i32, message: &str) -> String {
    raw_log_stub(severity, file, line, message)
}
pub fn raw_check(condition: bool, file: &str, line: i32, expr: &str) -> Option<String> {
    if condition { None }
    else { Some(raw_log(RAW_FATAL, file, line, &format!("Check failed: {expr}"))) }
}
pub fn raw_dcheck(condition: bool, file: &str, line: i32, expr: &str) -> Option<String> {
    if cfg!(debug_assertions) { raw_check(condition, file, line, expr) } else { None }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn raw() {
        assert_eq!(raw_log(RAW_WARNING, "f", 2, "w"), "W f:2] w\n");
        assert!(raw_check(true, "f", 1, "x").is_none());
        assert!(raw_check(false, "f", 1, "x").unwrap().contains("Check failed"));
    }
}
