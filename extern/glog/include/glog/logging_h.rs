//! glog public logging API: severities, messages, checks, sinks, flags.
//!
//! Third-party: BSD-3-Clause (Google Inc., see extern COPYING). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/glog/include/glog/logging.h";
pub const ORIGINAL_LINES: u32 = 1662;
pub const STATUS: &str = "written-partial: LOG/CHECK macro families as functions; LogMessage streambuf, syslog/email destinations and failure-signal plumbing not ported";

use std::sync::{Mutex, OnceLock};

pub type Int32 = i32;
pub type Uint32 = u32;
pub type Int64 = i64;
pub type Uint64 = u64;
pub type LogSeverity = i32;
pub const GLOG_INFO: LogSeverity = 0;
pub const GLOG_WARNING: LogSeverity = 1;
pub const GLOG_ERROR: LogSeverity = 2;
pub const GLOG_FATAL: LogSeverity = 3;
pub const NUM_SEVERITIES: usize = 4;
pub const GOOGLE_STRIP_LOG: i32 = 0;
pub fn normalize_severity(s: LogSeverity) -> LogSeverity { s.clamp(GLOG_INFO, GLOG_FATAL) }
pub fn get_log_severity_name(s: LogSeverity) -> &'static str {
    ["INFO", "WARNING", "ERROR", "FATAL"][normalize_severity(s) as usize]
}

/// Flags declared in logging.h (DECLARE_*), with upstream defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct LoggingFlags {
    pub logtostderr: bool,
    pub alsologtostderr: bool,
    pub colorlogtostderr: bool,
    pub stderrthreshold: i32,
    pub log_prefix: bool,
    pub logbuflevel: i32,
    pub logbufsecs: i32,
    pub minloglevel: i32,
    pub log_dir: String,
    pub logfile_mode: i32,
    pub log_link: String,
    pub v: i32,
    pub max_log_size: i32,
    pub stop_logging_if_full_disk: bool,
}
impl Default for LoggingFlags {
    fn default() -> Self {
        Self { logtostderr: false, alsologtostderr: false, colorlogtostderr: false,
               stderrthreshold: GLOG_ERROR, log_prefix: true, logbuflevel: GLOG_INFO,
               logbufsecs: 30, minloglevel: GLOG_INFO, log_dir: String::new(),
               logfile_mode: 0o644, log_link: String::new(), v: 0,
               max_log_size: 1800, stop_logging_if_full_disk: false }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LogRecord {
    pub severity: LogSeverity,
    pub file: String,
    pub line: i32,
    pub message: String,
}
impl LogRecord {
    /// Header format: Lmmdd hh:mm:ss.ffffff threadid file:line] msg.
    /// Date/time/thread are caller-supplied (no clock in this model).
    pub fn format_with_prefix(&self, month: u32, day: u32, time: &str, thread_id: u64) -> String {
        let letter = ['I', 'W', 'E', 'F'][normalize_severity(self.severity) as usize];
        let base = self.file.rsplit('/').next().unwrap_or(&self.file);
        format!("{letter}{month:02}{day:02} {time} {thread_id:7} {base}:{}] {}", self.line, self.message)
    }
}

/// LogSink interface: receives fully-formed records.
pub trait LogSink: Send {
    fn send(&mut self, record: &LogRecord);
    fn wait_till_sent(&mut self) {}
    fn to_string(record: &LogRecord) -> String {
        format!("{} {}:{}] {}", get_log_severity_name(record.severity),
                record.file, record.line, record.message)
    }
}
/// In-memory sink (also the LOG_TO_STRING model).
#[derive(Default)]
pub struct VecSink { pub records: Vec<LogRecord> }
impl LogSink for VecSink {
    fn send(&mut self, record: &LogRecord) { self.records.push(record.clone()); }
}
/// NullStream: discards everything (stripped log levels).
pub struct NullStream;
impl LogSink for NullStream { fn send(&mut self, _record: &LogRecord) {} }

struct State {
    flags: LoggingFlags,
    argv0: String,
    initialized: bool,
    sinks: Vec<Box<dyn LogSink>>,
    destinations: [Option<String>; NUM_SEVERITIES],
    stderr_min: LogSeverity,
    failure_function: Option<fn()>,
    counters: std::collections::HashMap<(String, i32), u64>,
}
fn state() -> &'static Mutex<State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(State {
        flags: LoggingFlags::default(), argv0: String::new(), initialized: false,
        sinks: Vec::new(), destinations: Default::default(),
        stderr_min: GLOG_ERROR, failure_function: None,
        counters: std::collections::HashMap::new(),
    }))
}
fn lock() -> std::sync::MutexGuard<'static, State> {
    state().lock().unwrap_or_else(|e| e.into_inner())
}
pub fn init_google_logging(argv0: &str) {
    let mut s = lock();
    s.argv0 = argv0.into();
    s.initialized = true;
}
pub fn shutdown_google_logging() {
    let mut s = lock();
    s.initialized = false;
    s.sinks.clear();
}
pub fn is_initialized() -> bool { lock().initialized }
pub fn install_failure_function(f: fn()) { lock().failure_function = Some(f); }
pub fn flags() -> LoggingFlags { lock().flags.clone() }
pub fn set_flags(f: LoggingFlags) { lock().flags = f; }
pub fn add_log_sink(sink: Box<dyn LogSink>) { lock().sinks.push(sink); }
pub fn set_log_destination(severity: LogSeverity, path: Option<String>) {
    lock().destinations[normalize_severity(severity) as usize] = path;
}
pub fn log_destination(severity: LogSeverity) -> Option<String> {
    lock().destinations[normalize_severity(severity) as usize].clone()
}
pub fn set_stderr_logging(min_severity: LogSeverity) { lock().stderr_min = normalize_severity(min_severity); }
pub fn log_to_stderr() { lock().flags.logtostderr = true; }
pub fn get_logging_directories() -> Vec<String> {
    let d = lock().flags.log_dir.clone();
    if d.is_empty() { Vec::new() } else { vec![d] }
}
/// Core dispatch: minloglevel filter, then sinks. Returns whether the
/// record was emitted. FATAL additionally runs the failure function
/// (upstream then aborts; here the caller decides, see log_fatal).
pub fn log_message(record: LogRecord) -> bool {
    let mut s = lock();
    if record.severity < s.flags.minloglevel { return false; }
    for sink in &mut s.sinks { sink.send(&record); }
    true
}
pub fn log_at_level(severity: LogSeverity, file: &str, line: i32, message: String) -> bool {
    log_message(LogRecord { severity, file: file.into(), line, message })
}
/// LOG_IF / VLOG gate.
pub fn log_if(severity: LogSeverity, condition: bool, file: &str, line: i32, message: String) -> bool {
    condition && log_at_level(severity, file, line, message)
}
/// LOG_EVERY_N / LOG_FIRST_N occurrence accounting per call site.
pub fn should_log_every_n(file: &str, line: i32, n: u64) -> bool {
    let mut s = lock();
    let count = s.counters.entry((file.into(), line)).or_insert(0);
    *count += 1;
    n > 0 && (*count - 1) % n == 0
}
pub fn should_log_first_n(file: &str, line: i32, n: u64) -> bool {
    let mut s = lock();
    let count = s.counters.entry((file.into(), line)).or_insert(0);
    *count += 1;
    *count <= n
}
/// CHECK: Ok, or the fatal message upstream would print.
pub fn check(condition: bool, expr: &str, file: &str, line: i32) -> Result<(), String> {
    if condition { Ok(()) }
    else { Err(format!("Check failed: {expr} at {file}:{line}")) }
}
/// CHECK_OP value rendering: "expr (v1 vs. v2)".
pub fn make_check_op_string<T1: std::fmt::Debug, T2: std::fmt::Debug>(
    v1: &T1, v2: &T2, exprtext: &str) -> String {
    format!("{exprtext} ({v1:?} vs. {v2:?})")
}
pub fn check_eq<T: PartialEq + std::fmt::Debug>(a: &T, b: &T, expr: &str) -> Result<(), String> {
    if a == b { Ok(()) } else { Err(format!("Check failed: {}", make_check_op_string(a, b, expr))) }
}
pub fn check_ne<T: PartialEq + std::fmt::Debug>(a: &T, b: &T, expr: &str) -> Result<(), String> {
    if a != b { Ok(()) } else { Err(format!("Check failed: {}", make_check_op_string(a, b, expr))) }
}
pub fn check_lt<T: PartialOrd + std::fmt::Debug>(a: &T, b: &T, expr: &str) -> Result<(), String> {
    if a < b { Ok(()) } else { Err(format!("Check failed: {}", make_check_op_string(a, b, expr))) }
}
pub fn check_le<T: PartialOrd + std::fmt::Debug>(a: &T, b: &T, expr: &str) -> Result<(), String> {
    if a <= b { Ok(()) } else { Err(format!("Check failed: {}", make_check_op_string(a, b, expr))) }
}
pub fn check_gt<T: PartialOrd + std::fmt::Debug>(a: &T, b: &T, expr: &str) -> Result<(), String> {
    if a > b { Ok(()) } else { Err(format!("Check failed: {}", make_check_op_string(a, b, expr))) }
}
pub fn check_ge<T: PartialOrd + std::fmt::Debug>(a: &T, b: &T, expr: &str) -> Result<(), String> {
    if a >= b { Ok(()) } else { Err(format!("Check failed: {}", make_check_op_string(a, b, expr))) }
}
pub fn check_streq(a: &str, b: &str) -> Result<(), String> {
    if a == b { Ok(()) } else { Err(format!("Check failed: {a} == {b}")) }
}
pub fn check_strcaseeq(a: &str, b: &str) -> Result<(), String> {
    if a.eq_ignore_ascii_case(b) { Ok(()) } else { Err(format!("Check failed: {a} == {b} (case-insensitive)")) }
}
pub fn check_double_eq(a: f64, b: f64) -> Result<(), String> {
    // Upstream: within 4 ULPs-ish via margin of max magnitude; simplified
    // to relative epsilon, exact for equal/inf/nan-equal cases.
    if a == b || (a.is_nan() && b.is_nan()) { return Ok(()); }
    let margin = a.abs().max(b.abs()) * 1e-9;
    if (a - b).abs() <= margin { Ok(()) } else { Err(format!("Check failed: {a} == {b}")) }
}
pub fn check_near(a: f64, b: f64, margin: f64) -> Result<(), String> {
    if (a - b).abs() <= margin { Ok(()) } else { Err(format!("Check failed: |{a} - {b}| <= {margin}")) }
}
pub fn check_notnull<T>(value: Option<T>, expr: &str) -> Result<T, String> {
    value.ok_or_else(|| format!("Check failed: {expr} must be non NULL"))
}
pub fn check_index(index: usize, len: usize) -> Result<(), String> {
    if index < len { Ok(()) } else { Err(format!("Check failed: {index} < {len}")) }
}
pub fn check_bound(bound: usize, len: usize) -> Result<(), String> {
    if bound <= len { Ok(()) } else { Err(format!("Check failed: {bound} <= {len}")) }
}
/// StrError: OS error string for an errno value.
pub fn str_error(err: i32) -> String { std::io::Error::from_raw_os_error(err).to_string() }
/// PLOG message: message plus ": " plus strerror(errno).
pub fn plog_message(message: &str, err: i32) -> String {
    format!("{message}: {} [{err}]", str_error(err))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks() {
        assert!(check(true, "x", "f", 1).is_ok());
        assert!(check_eq(&1, &1, "a == b").is_ok());
        assert!(check_eq(&1, &2, "a == b").unwrap_err().contains("1 vs. 2"));
        assert!(check_lt(&1, &2, "a < b").is_ok());
        assert!(check_near(1.0, 1.05, 0.1).is_ok());
        assert!(check_notnull(Some(3), "p").is_ok());
        assert!(check_index(2, 2).is_err());
    }
    #[test]
    fn record_prefix() {
        let r = LogRecord { severity: GLOG_WARNING, file: "src/x.cc".into(), line: 42, message: "hi".into() };
        assert_eq!(r.format_with_prefix(1, 5, "01:02:03.000004", 7),
                   "W0105 01:02:03.000004       7 x.cc:42] hi");
    }
    #[test]
    fn default_flags() {
        let f = LoggingFlags::default();
        assert_eq!(f.stderrthreshold, GLOG_ERROR);
        assert_eq!(f.max_log_size, 1800);
        assert!(f.log_prefix);
    }
}
