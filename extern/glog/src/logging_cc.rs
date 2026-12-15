//! Rust port of upstream `extern/glog/src/logging.cc` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., glog; see extern/glog/COPYING)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/glog/src/logging.cc";
pub const ORIGINAL_LINES: u32 = 2177;
pub const STATUS: &str = "written-partial: unported C body: LogFileObject file creation/rotation/symlink, SendEmailInternal mailer exec, LogMessage fatal backtrace/abort, thread-local LogMessageData stream buffers, Windows console colour";

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicI64, Ordering};
use std::sync::Mutex;
pub type LogSeverity = i32;
pub const GLOG_INFO: LogSeverity = 0;
pub const GLOG_WARNING: LogSeverity = 1;
pub const GLOG_ERROR: LogSeverity = 2;
pub const GLOG_FATAL: LogSeverity = 3;
pub const NUM_SEVERITIES: usize = 4;
pub const LOG_SEVERITY_NAMES: [&str; NUM_SEVERITIES] = ["INFO", "WARNING", "ERROR", "FATAL"];
pub fn get_log_severity_name(s: LogSeverity) -> &'static str {
    LOG_SEVERITY_NAMES.get(s as usize).copied().unwrap_or("UNKNOWN")
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GLogColor { Default, Red, Green, Yellow }
pub fn severity_to_color(s: LogSeverity) -> GLogColor {
    match s { GLOG_WARNING => GLogColor::Yellow, GLOG_ERROR | GLOG_FATAL => GLogColor::Red, _ => GLogColor::Default }
}
pub fn get_ansi_color_code(c: GLogColor) -> &'static str {
    match c { GLogColor::Red => "\x1b[31m", GLogColor::Green => "\x1b[32m",
              GLogColor::Yellow => "\x1b[33m", GLogColor::Default => "\x1b[0m" }
}
pub fn get_color_attribute(c: GLogColor) -> u16 { // Windows console attrs
    match c { GLogColor::Red => 0x0C, GLogColor::Green => 0x0A, GLogColor::Yellow => 0x0E, GLogColor::Default => 0x07 }
}
pub fn terminal_supports_color(term: Option<&str>) -> bool {
    matches!(term, Some(t) if t.contains("xterm") || t.contains("screen") || t.contains("tmux")
        || t.contains("rxvt") || t.contains("linux") || t.contains("cygwin") || t.contains("ansi"))
}
pub fn bool_from_env_value(v: Option<&str>, defval: bool) -> bool {
    match v { None => defval, Some(s) => !(s.is_empty() || s == "0" || s.eq_ignore_ascii_case("false")) }
}
pub fn default_log_dir(env_tmp: Option<&str>) -> String {
    // Upstream prefers $TMPDIR, then /tmp ("." on Windows).
    match env_tmp { Some(d) if !d.is_empty() => d.to_string(), _ => "/tmp".to_string() }
}
#[derive(Clone, Debug)]
pub struct Flags {
    pub logtostderr: bool, pub alsologtostderr: bool, pub colorlogtostderr: bool,
    pub drop_log_memory: bool, pub stderrthreshold: i32, pub log_prefix: bool,
    pub minloglevel: i32, pub logbuflevel: i32, pub logbufsecs: i32,
    pub logemaillevel: i32, pub logmailer: String, pub logfile_mode: u32,
    pub log_dir: String, pub log_link: String, pub max_log_size: i32,
    pub stop_logging_if_full_disk: bool, pub log_backtrace_at: String,
}
impl Default for Flags {
    fn default() -> Self { Self { logtostderr: false, alsologtostderr: false,
        colorlogtostderr: false, drop_log_memory: true, stderrthreshold: GLOG_ERROR,
        log_prefix: true, minloglevel: 0, logbuflevel: 0, logbufsecs: 30,
        logemaillevel: 999, logmailer: "/bin/mail".into(), logfile_mode: 0o664,
        log_dir: default_log_dir(None), log_link: String::new(), max_log_size: 1800,
        stop_logging_if_full_disk: false, log_backtrace_at: String::new() } }
}
pub fn max_log_size_mb(flags: &Flags) -> i64 { // upstream: MB, min 1
    i64::from(flags.max_log_size.max(1)) * 1024 * 1024
}
pub const K_MAX_LOG_MESSAGE_LEN: usize = 30_000;
#[derive(Clone, Debug, Default)]
pub struct LogMessageData {
    pub severity: LogSeverity, pub line: i32, pub file: String,
    pub message: String, pub timestamp_secs: i64, pub thread_id: u64,
    pub prefix_len: usize,
}
impl LogMessageData {
    /// Prefix form: `Lmmdd hh:mm:ss.ffffff tid file:line] ` (L = severity initial).
    pub fn format_prefix(&self, month: u32, day: u32, h: u32, m: u32, sec: u32, usec: u32) -> String {
        let initial = get_log_severity_name(self.severity).chars().next().unwrap_or('?');
        format!("{initial}{month:02}{day:02} {h:02}:{m:02}:{sec:02}.{usec:06} {:>7} {}:{}] ",
                self.thread_id, self.file, self.line)
    }
    pub fn truncated_message(&self) -> &str {
        let mut end = self.message.len().min(K_MAX_LOG_MESSAGE_LEN);
        while end > 0 && !self.message.is_char_boundary(end) { end -= 1; }
        &self.message[..end]
    }
}
pub trait LogSink: Send {
    fn send(&mut self, severity: LogSeverity, full_filename: &str,
            base_filename: &str, line: i32, time_secs: i64, message: &str);
    fn wait_till_sent(&mut self) {}
}
pub trait Logger: Send {
    fn write(&mut self, severity: LogSeverity, message: &str);
    fn flush(&mut self) {}
    fn log_size(&self) -> u32 { 0 }
}
/// In-memory logger standing in for LogFileObject's buffering/rotation logic.
#[derive(Default)]
pub struct MemoryLogger { pub buf: String, pub bytes_since_flush: u32, pub dropped: bool }
impl Logger for MemoryLogger {
    fn write(&mut self, _s: LogSeverity, message: &str) {
        self.buf.push_str(message);
        if !message.ends_with('\n') { self.buf.push('\n'); }
        self.bytes_since_flush = self.bytes_since_flush.saturating_add(message.len() as u32);
    }
    fn flush(&mut self) { self.bytes_since_flush = 0; }
    fn log_size(&self) -> u32 { self.buf.len() as u32 }
}
impl MemoryLogger {
    pub fn should_rollover(&self, flags: &Flags) -> bool {
        i64::from(self.log_size()) >= max_log_size_mb(flags)
    }
}
pub struct LogDestination {
    pub severity: LogSeverity,
    pub base_filename: Option<String>,
    pub symlink_basename: Option<String>,
    pub filename_extension: String,
    pub logger: Option<Box<dyn Logger>>,
}
pub struct LogState {
    pub destinations: Vec<LogDestination>,
    pub sinks: Vec<Box<dyn LogSink>>,
    pub hostname: String,
    pub email_severity: LogSeverity,
    pub email_addresses: String,
    pub stderr_threshold: LogSeverity,
    pub terminal_supports_color: bool,
    pub num_messages: [i64; NUM_SEVERITIES],
    pub stop_writing: bool,
}
impl Default for LogState {
    fn default() -> Self { Self {
        destinations: (0..NUM_SEVERITIES as i32).map(|s| LogDestination {
            severity: s, base_filename: None, symlink_basename: None,
            filename_extension: String::new(), logger: None }).collect(),
        sinks: Vec::new(), hostname: String::new(), email_severity: 99999,
        email_addresses: String::new(), stderr_threshold: GLOG_ERROR,
        terminal_supports_color: false, num_messages: [0; NUM_SEVERITIES],
        stop_writing: false } }
}
impl LogState {
    pub fn set_log_destination(&mut self, sev: LogSeverity, base: Option<String>) {
        if let Some(d) = self.destinations.get_mut(sev as usize) { d.base_filename = base; }
    }
    pub fn set_log_symlink(&mut self, sev: LogSeverity, link: Option<String>) {
        if let Some(d) = self.destinations.get_mut(sev as usize) { d.symlink_basename = link; }
    }
    pub fn set_log_filename_extension(&mut self, ext: &str) {
        for d in &mut self.destinations { d.filename_extension = ext.to_string(); }
    }
    pub fn set_stderr_logging(&mut self, min_sev: LogSeverity) { self.stderr_threshold = min_sev; }
    pub fn log_to_stderr(&mut self) { self.stderr_threshold = GLOG_INFO; }
    pub fn set_email_logging(&mut self, min_sev: LogSeverity, addresses: &str) {
        self.email_severity = min_sev; self.email_addresses = addresses.to_string();
    }
    pub fn add_log_sink(&mut self, sink: Box<dyn LogSink>) { self.sinks.push(sink); }
    pub fn remove_log_sink(&mut self) -> Option<Box<dyn LogSink>> { self.sinks.pop() }
    pub fn flush_log_files(&mut self, min_severity: LogSeverity) {
        for d in &mut self.destinations {
            if d.severity >= min_severity {
                if let Some(l) = d.logger.as_mut() { l.flush(); }
            }
        }
    }
    /// Fan-out: a message goes to every destination at or below its severity
    /// (upstream LogDestination chain), plus sinks, stderr and email gates.
    pub fn dispatch(&mut self, data: &LogMessageData, formatted: &str) -> DispatchReport {
        let mut rep = DispatchReport::default();
        if self.stop_writing { return rep; }
        if let Some(n) = self.num_messages.get_mut(data.severity as usize) { *n += 1; }
        for d in &mut self.destinations {
            if d.severity <= data.severity {
                if let Some(l) = d.logger.as_mut() { l.write(data.severity, formatted); rep.files += 1; }
            }
        }
        for s in &mut self.sinks {
            s.send(data.severity, &data.file, &data.file, data.line, data.timestamp_secs, formatted);
            rep.sinks += 1;
        }
        rep.to_stderr = data.severity >= self.stderr_threshold;
        rep.to_email = data.severity >= self.email_severity && !self.email_addresses.is_empty();
        rep
    }
    pub fn hostname(&self) -> &str { &self.hostname }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DispatchReport { pub files: usize, pub sinks: usize, pub to_stderr: bool, pub to_email: bool }
pub fn log_filename(base: &str, host: &str, user: &str, severity: LogSeverity,
                    year: i32, month: u32, day: u32, h: u32, m: u32, sec: u32, pid: u64, ext: &str) -> String {
    // <base>.<host>.<user>.log.<SEVERITY>.<yyyymmdd-hhmmss>.<pid>[ext]
    format!("{base}.{host}.{user}.log.{}.{year:04}{month:02}{day:02}-{h:02}{m:02}{sec:02}.{pid}{ext}",
            get_log_severity_name(severity))
}
pub fn colored_stderr(severity: LogSeverity, message: &str, color: bool) -> String {
    if color { format!("{}{message}{}", get_ansi_color_code(severity_to_color(severity)),
                       get_ansi_color_code(GLogColor::Default)) }
    else { message.to_string() }
}
pub fn parse_log_backtrace_at(spec: &str) -> Option<(String, i32)> {
    let (file, line) = spec.rsplit_once(':')?;
    Some((file.to_string(), line.parse().ok()?))
}
pub static NUM_MESSAGES: [AtomicI64; NUM_SEVERITIES] =
    [AtomicI64::new(0), AtomicI64::new(0), AtomicI64::new(0), AtomicI64::new(0)];
pub static STOP_WRITING: AtomicBool = AtomicBool::new(false);
pub static MIN_LOG_LEVEL: AtomicI32 = AtomicI32::new(0);
pub fn should_log(severity: LogSeverity) -> bool {
    !STOP_WRITING.load(Ordering::Relaxed) && severity >= MIN_LOG_LEVEL.load(Ordering::Relaxed)
}
pub type SeverityMap<T> = BTreeMap<LogSeverity, T>;
pub static LOG_MUTEX: Mutex<()> = Mutex::new(());
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn severity_names_and_colors() {
        assert_eq!(get_log_severity_name(2), "ERROR");
        assert_eq!(get_log_severity_name(99), "UNKNOWN");
        assert_eq!(severity_to_color(GLOG_FATAL), GLogColor::Red);
        assert!(terminal_supports_color(Some("xterm-256color")));
        assert!(!terminal_supports_color(Some("dumb")));
        assert!(bool_from_env_value(Some("1"), false));
        assert!(!bool_from_env_value(Some("0"), true));
    }
    #[test] fn dispatch_fans_down() {
        let mut st = LogState::default();
        for d in &mut st.destinations { d.logger = Some(Box::new(MemoryLogger::default())); }
        let data = LogMessageData { severity: GLOG_ERROR, line: 7, file: "x.cc".into(),
            message: "boom".into(), ..Default::default() };
        let rep = st.dispatch(&data, "boom");
        assert_eq!(rep.files, 3); // INFO, WARNING, ERROR destinations
        assert!(rep.to_stderr);
        assert_eq!(st.num_messages[2], 1);
    }
    #[test] fn filename_shape() {
        let f = log_filename("prog", "host", "user", GLOG_INFO, 2026, 12, 15, 1, 2, 3, 42, "");
        assert_eq!(f, "prog.host.user.log.INFO.20261215-010203.42");
    }
}
