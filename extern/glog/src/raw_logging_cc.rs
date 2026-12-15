//! Rust port of upstream `extern/glog/src/raw_logging.cc` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., glog; see extern/glog/COPYING)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/glog/src/raw_logging.cc";
pub const ORIGINAL_LINES: u32 = 159;
pub const STATUS: &str = "written-partial: unported C body: async-signal-safe write(2) to STDERR_FILENO and abort on RAW_LOG(FATAL)";

// Raw logging: no allocation, no locks; safe inside signal handlers /
// before InitGoogleLogging. Severity is a single char prefix upstream.
pub type LogSeverity = i32;
pub const RAW_INFO: LogSeverity = 0;
pub const RAW_WARNING: LogSeverity = 1;
pub const RAW_ERROR: LogSeverity = 2;
pub const RAW_FATAL: LogSeverity = 3;
pub const K_RAW_LOG_BUF_SIZE: usize = 3000;
pub fn severity_char(s: LogSeverity) -> char {
    match s { 0 => 'I', 1 => 'W', 2 => 'E', 3 => 'F', _ => '?' }
}
/// Format into a fixed buffer (upstream vsnprintf into char[3000]),
/// returning bytes written. Truncates rather than overflowing.
pub fn format_raw_log(severity: LogSeverity, file: &str, line: i32,
                      message: &str, out: &mut [u8]) -> usize {
    let text = format!("{} {}:{}] {}", severity_char(severity), file, line, message);
    let n = text.len().min(out.len());
    out[..n].copy_from_slice(&text.as_bytes()[..n]);
    n
}
pub fn do_raw_log(severity: LogSeverity, file: &str, line: i32, message: &str) -> String {
    let mut buf = [0u8; K_RAW_LOG_BUF_SIZE];
    let n = format_raw_log(severity, file, line, message, &mut buf);
    let mut s = String::from_utf8_lossy(&buf[..n]).into_owned();
    if !s.ends_with('\n') { s.push('\n'); }
    s // caller writes to stderr; FATAL caller aborts (not done here)
}
pub fn va_do_raw_log(severity: LogSeverity, file: &str, line: i32,
                     fmt_args: std::fmt::Arguments<'_>) -> String {
    do_raw_log(severity, file, line, &fmt_args.to_string())
}
/// RAW_LOG / RAW_CHECK equivalents as values (macros live in raw_logging.h).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawLogRecord { pub severity: LogSeverity, pub file: String, pub line: i32, pub message: String }
impl RawLogRecord {
    pub fn new(severity: LogSeverity, file: &str, line: i32, message: &str) -> Self {
        Self { severity, file: file.into(), line, message: message.into() }
    }
    pub fn render(&self) -> String { do_raw_log(self.severity, &self.file, self.line, &self.message) }
    pub fn is_fatal(&self) -> bool { self.severity >= RAW_FATAL }
}
pub fn raw_check(condition: bool, file: &str, line: i32, expr: &str) -> Option<RawLogRecord> {
    if condition { None } else {
        Some(RawLogRecord::new(RAW_FATAL, file, line, &format!("Check failed: {expr}")))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn formats_and_truncates() {
        assert_eq!(do_raw_log(RAW_ERROR, "a.cc", 9, "bad"), "E a.cc:9] bad\n");
        let mut small = [0u8; 4];
        assert_eq!(format_raw_log(0, "f", 1, "hello", &mut small), 4);
        assert!(raw_check(true, "f", 1, "x").is_none());
        assert!(raw_check(false, "f", 1, "x>0").unwrap().is_fatal());
    }
}
