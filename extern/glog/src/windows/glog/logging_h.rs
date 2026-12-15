//! Rust port of upstream `extern/glog/src/windows/glog/logging.h` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., glog; see extern/glog/COPYING)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/glog/src/windows/glog/logging.h";
pub const ORIGINAL_LINES: u32 = 1666;
pub const STATUS: &str = "written-partial: unported C body: LOG/CHECK macro machinery, stream operator overloads, LogMessageFatal abort, CheckOpString template instantiations, DLL import/export";

use std::fmt::Debug;
pub type LogSeverity = i32;
pub const GLOG_INFO: LogSeverity = 0;
pub const GLOG_WARNING: LogSeverity = 1;
pub const GLOG_ERROR: LogSeverity = 2;
pub const GLOG_FATAL: LogSeverity = 3;
pub const NUM_SEVERITIES: usize = 4;
#[derive(Clone, Debug, Default)]
pub struct CrashReason { pub filename: String, pub line_number: i32, pub message: String }
pub trait LogSink: Send {
    fn send(&mut self, severity: LogSeverity, full_filename: &str,
            base_filename: &str, line: i32, time_secs: i64, message: &str);
    fn wait_till_sent(&mut self) {}
}
#[derive(Clone, Debug, Default)]
pub struct LogMessageData {
    pub severity: LogSeverity, pub line: i32, pub file: String,
    pub message: String, pub timestamp_secs: i64, pub thread_id: u64,
}
#[derive(Clone, Debug)]
pub struct LogMessage { pub data: LogMessageData, pub flushed: bool }
impl LogMessage {
    pub const K_MAX_LOG_MESSAGE_LEN: usize = 30_000;
    pub fn new(file: &str, line: i32, severity: LogSeverity) -> Self {
        Self { data: LogMessageData { severity, line, file: file.into(), ..Default::default() },
               flushed: false }
    }
    pub fn stream(&mut self, text: &str) -> &mut Self {
        if self.data.message.len() < Self::K_MAX_LOG_MESSAGE_LEN {
            self.data.message.push_str(text);
        }
        self
    }
    pub fn severity(&self) -> LogSeverity { self.data.severity }
    pub fn flush(&mut self) -> String { self.flushed = true; self.data.message.clone() }
}
/// CHECK_OP value stringification: " (v1 vs. v2)" appended on failure.
pub fn make_check_op_value_string<T: Debug>(v: &T) -> String { format!("{v:?}") }
pub fn make_check_op_string<T: Debug, U: Debug>(v1: &T, v2: &U, names: &str) -> String {
    format!("Check failed: {names} ({} vs. {})",
            make_check_op_value_string(v1), make_check_op_value_string(v2))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckOp { Eq, Ne, Le, Lt, Ge, Gt }
impl CheckOp {
    pub fn symbol(&self) -> &'static str {
        match self { Self::Eq => "==", Self::Ne => "!=", Self::Le => "<=",
                     Self::Lt => "<", Self::Ge => ">=", Self::Gt => ">" }
    }
    pub fn eval<T: PartialOrd>(&self, a: &T, b: &T) -> bool {
        match self { Self::Eq => a == b, Self::Ne => a != b, Self::Le => a <= b,
                     Self::Lt => a < b, Self::Ge => a >= b, Self::Gt => a > b }
    }
}
pub fn check_op<T: PartialOrd + Debug>(op: CheckOp, a: &T, b: &T,
                                       a_name: &str, b_name: &str) -> Option<String> {
    if op.eval(a, b) { None }
    else { Some(make_check_op_string(a, b, &format!("{a_name} {} {b_name}", op.symbol()))) }
}
pub fn check_not_null<T>(value: Option<T>, expr: &str) -> Result<T, String> {
    value.ok_or_else(|| format!("Check failed: {expr} != NULL"))
}
pub fn get_referenceable_value<T: Copy>(v: &T) -> T { *v }
/// DummyClassToDefineOperator: enables `cond ? (void)0 : LogMessageVoidify() & stream`.
#[derive(Default)]
pub struct LogMessageVoidify;
impl LogMessageVoidify {
    pub fn voidify(&self, _msg: &LogMessage) {}
}
pub fn log_at_level(severity: LogSeverity, min_level: LogSeverity) -> bool { severity >= min_level }
#[derive(Clone, Copy, Debug, Default)]
pub struct Counter { pub value: i64 }
impl Counter {
    pub fn increment(&mut self) -> i64 { self.value += 1; self.value }
}
pub fn compile_assert<const COND: bool>() -> bool { COND }
pub const FLAGS: &[&str] = &["logtostderr", "alsologtostderr", "colorlogtostderr",
    "stderrthreshold", "minloglevel", "logbuflevel", "logbufsecs", "log_dir",
    "max_log_size", "v", "vmodule"];
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn check_ops() {
        assert!(check_op(CheckOp::Eq, &2, &2, "a", "b").is_none());
        let msg = check_op(CheckOp::Lt, &5, &3, "a", "b").unwrap();
        assert!(msg.contains("a < b") && msg.contains("5 vs. 3"), "{msg}");
        assert!(check_not_null::<i32>(None, "p").is_err());
        let mut m = LogMessage::new("f.cc", 1, GLOG_INFO);
        m.stream("hi"); assert_eq!(m.flush(), "hi");
    }
}
