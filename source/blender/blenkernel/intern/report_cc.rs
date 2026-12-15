// Report list: typed user-facing messages with print/store levels.
//
// Rust port of the upstream report module. Messages are owned strings in a
// mutex-guarded vector (upstream used an intrusive list plus a heap mutex).
// Translation lookup and the C log backend are represented by a small sink
// callback so callers can route output without this file depending on them.

use std::io::Write;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Mutex;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/report.cc";
pub const ORIGINAL_LINES: u32 = 444;
pub const STATUS: &str = "written-partial: CLG log backend and BLT translation lookup are caller-supplied sinks; printf-style varargs formatting is replaced by pre-formatted strings";

/// Report severity bits (`eReportType` in BKE_report.hh). Values are ordered:
/// comparisons such as `type >= store_level` rely on the bit position.
pub mod report_type {
    pub const DEBUG: u16 = 1 << 0;
    pub const INFO: u16 = 1 << 1;
    pub const OPERATOR: u16 = 1 << 2;
    pub const PROPERTY: u16 = 1 << 3;
    pub const WARNING: u16 = 1 << 4;
    pub const ERROR: u16 = 1 << 5;
    pub const ERROR_INVALID_INPUT: u16 = 1 << 6;
    pub const ERROR_INVALID_CONTEXT: u16 = 1 << 7;
    pub const ERROR_OUT_OF_MEMORY: u16 = 1 << 8;
    pub const ERROR_ALL: u16 =
        ERROR | ERROR_INVALID_INPUT | ERROR_INVALID_CONTEXT | ERROR_OUT_OF_MEMORY;
}

/// `ReportList.flag` bits.
pub mod report_flag {
    pub const PRINT: i32 = 1 << 0;
    pub const STORE: i32 = 1 << 1;
    pub const FREE: i32 = 1 << 2;
    pub const OP_HOLD: i32 = 1 << 3;
    pub const PRINT_HANDLED_BY_OWNER: i32 = 1 << 4;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub report_type: u16,
    pub message: String,
    pub session_uid: i32,
}

impl Report {
    pub fn type_str(&self) -> &'static str {
        report_type_str(self.report_type)
    }
    pub fn len(&self) -> usize {
        self.message.len()
    }
    pub fn is_empty(&self) -> bool {
        self.message.is_empty()
    }
}

#[derive(Debug)]
struct Inner {
    list: Vec<Report>,
    print_level: u16,
    store_level: u16,
    flag: i32,
}

/// A report collection. Interior locking mirrors upstream, where most entry
/// points take the list mutex; `background` stands in for the global flag
/// that forces printing in headless runs.
#[derive(Debug)]
pub struct ReportList {
    inner: Mutex<Inner>,
    pub background: bool,
}

static SESSION_UID: AtomicI32 = AtomicI32::new(0);

fn next_session_uid() -> i32 {
    SESSION_UID.fetch_add(1, Ordering::Relaxed) + 1
}

/// Severity bucket a log backend should use for a report type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogSeverity {
    Debug,
    Info,
    Warning,
    Error,
    /// Combined/unknown types are not logged upstream (the switch has no
    /// default arm), so they map here.
    Ignored,
}

pub fn log_severity(report_type: u16) -> LogSeverity {
    use self::report_type as t;
    match report_type {
        t::DEBUG => LogSeverity::Debug,
        t::INFO | t::OPERATOR | t::PROPERTY => LogSeverity::Info,
        t::WARNING => LogSeverity::Warning,
        t::ERROR | t::ERROR_INVALID_INPUT | t::ERROR_INVALID_CONTEXT
        | t::ERROR_OUT_OF_MEMORY => LogSeverity::Error,
        _ => LogSeverity::Ignored,
    }
}

/// Route one message to a caller-provided log sink.
pub fn report_log<F: FnMut(LogSeverity, &str)>(report_type: u16, message: &str, sink: &mut F) {
    let severity = log_severity(report_type);
    if severity != LogSeverity::Ignored {
        sink(severity, message);
    }
}

pub fn report_type_str(report_type: u16) -> &'static str {
    use self::report_type as t;
    match report_type {
        t::DEBUG => "Debug",
        t::INFO => "Info",
        t::OPERATOR => "Operator",
        t::PROPERTY => "Property",
        t::WARNING => "Warning",
        t::ERROR => "Error",
        t::ERROR_INVALID_INPUT => "Invalid Input Error",
        t::ERROR_INVALID_CONTEXT => "Invalid Context Error",
        t::ERROR_OUT_OF_MEMORY => "Out Of Memory Error",
        _ => "Undefined Type",
    }
}

impl ReportList {
    pub fn new(flag: i32) -> Self {
        Self {
            inner: Mutex::new(Inner {
                list: Vec::new(),
                print_level: report_type::ERROR,
                store_level: report_type::INFO,
                flag,
            }),
            background: false,
        }
    }

    /// Re-initialise in place, dropping stored reports.
    pub fn init(&self, flag: i32) {
        let mut inner = self.inner.lock().unwrap();
        inner.list.clear();
        inner.print_level = report_type::ERROR;
        inner.store_level = report_type::INFO;
        inner.flag = flag;
    }

    pub fn clear(&self) {
        self.inner.lock().unwrap().list.clear();
    }

    pub fn flag(&self) -> i32 {
        self.inner.lock().unwrap().flag
    }

    pub fn len(&self) -> usize {
        self.inner.lock().unwrap().list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn reports(&self) -> Vec<Report> {
        self.inner.lock().unwrap().list.clone()
    }

    /// Move all reports from `src` onto the end of this list.
    pub fn move_from(&self, src: &ReportList) {
        if std::ptr::eq(self, src) {
            return;
        }
        // Lock in address order to avoid deadlock if called both ways.
        let (mut dst, mut src_inner) = if (self as *const Self) < (src as *const Self) {
            let a = self.inner.lock().unwrap();
            let b = src.inner.lock().unwrap();
            (a, b)
        } else {
            let b = src.inner.lock().unwrap();
            let a = self.inner.lock().unwrap();
            (a, b)
        };
        dst.list.append(&mut src_inner.list);
    }

    /// Whether a report of this type would be printed right now.
    pub fn print_test(&self, report_type: u16) -> bool {
        let inner = self.inner.lock().unwrap();
        if inner.flag & report_flag::PRINT_HANDLED_BY_OWNER != 0 {
            return false;
        }
        if self.background {
            return true;
        }
        inner.flag & report_flag::PRINT != 0 && report_type >= inner.print_level
    }

    /// Add a report, printing through `sink` when the print test passes and
    /// storing when the store flag/level allow it. Returns true if stored.
    pub fn report<F: FnMut(LogSeverity, &str)>(
        &self,
        report_type: u16,
        message: &str,
        sink: &mut F,
    ) -> bool {
        if self.print_test(report_type) {
            report_log(report_type, message, sink);
        }
        let mut inner = self.inner.lock().unwrap();
        if inner.flag & report_flag::STORE != 0 && report_type >= inner.store_level {
            inner.list.push(Report {
                report_type,
                message: message.to_owned(),
                session_uid: next_session_uid(),
            });
            true
        } else {
            false
        }
    }

    /// Prepend a prefix to every stored message (no-op when empty).
    pub fn prepend(&self, prefix: &str) {
        let mut inner = self.inner.lock().unwrap();
        for report in &mut inner.list {
            report.message = format!("{prefix}{}", report.message);
        }
    }

    pub fn print_level(&self) -> u16 {
        self.inner.lock().unwrap().print_level
    }
    pub fn set_print_level(&self, level: u16) {
        self.inner.lock().unwrap().print_level = level;
    }
    pub fn store_level(&self) -> u16 {
        self.inner.lock().unwrap().store_level
    }
    pub fn set_store_level(&self, level: u16) {
        self.inner.lock().unwrap().store_level = level;
    }

    /// `"Type: message\n"` lines for reports at or above `level`;
    /// `None` when the list is empty or nothing qualifies.
    pub fn to_string_at_level(&self, level: u16) -> Option<String> {
        let inner = self.inner.lock().unwrap();
        if inner.list.is_empty() {
            return None;
        }
        let mut out = String::new();
        for report in &inner.list {
            if report.report_type >= level {
                out.push_str(report.type_str());
                out.push_str(": ");
                out.push_str(&report.message);
                out.push('\n');
            }
        }
        if out.is_empty() {
            None
        } else {
            Some(out)
        }
    }

    pub fn log_all<F: FnMut(LogSeverity, &str)>(&self, level: u16, sink: &mut F) {
        for report in self.reports() {
            if report.report_type >= level {
                report_log(report.report_type, &report.message, sink);
            }
        }
    }

    pub fn print(&self, level: u16) {
        if let Some(text) = self.to_string_at_level(level) {
            print!("{text}");
            let _ = std::io::stdout().flush();
        }
    }

    /// Most recent report a UI would show (error, warning or info only).
    pub fn last_displayable(&self) -> Option<Report> {
        self.inner
            .lock()
            .unwrap()
            .list
            .iter()
            .rev()
            .find(|r| {
                matches!(
                    r.report_type,
                    report_type::ERROR | report_type::WARNING | report_type::INFO
                )
            })
            .cloned()
    }

    pub fn contains(&self, level: u16) -> bool {
        self.inner
            .lock()
            .unwrap()
            .list
            .iter()
            .any(|r| r.report_type >= level)
    }

    /// Write `"message  # Type\n"` lines, preceded by an optional header.
    pub fn write_to<W: Write>(&self, out: &mut W, header: Option<&str>) -> std::io::Result<()> {
        if let Some(header) = header {
            out.write_all(header.as_bytes())?;
        }
        for report in self.reports() {
            writeln!(out, "{}  # {}", report.message, report.type_str())?;
        }
        Ok(())
    }

    pub fn write_file(&self, path: &std::path::Path, header: Option<&str>) -> bool {
        match std::fs::File::create(path) {
            Ok(mut file) => self.write_to(&mut file, header).is_ok(),
            Err(err) => {
                eprintln!("Unable to save '{}': {err}", path.display());
                false
            }
        }
    }
}

impl Default for ReportList {
    fn default() -> Self {
        Self::new(0)
    }
}

/// Print test for a missing list: upstream always prints then.
pub fn print_test_opt(reports: Option<&ReportList>, report_type: u16) -> bool {
    reports.map_or(true, |r| r.print_test(report_type))
}

pub fn print_level_opt(reports: Option<&ReportList>) -> u16 {
    reports.map_or(report_type::ERROR, |r| r.print_level())
}

pub fn store_level_opt(reports: Option<&ReportList>) -> u16 {
    reports.map_or(report_type::ERROR, |r| r.store_level())
}

#[cfg(test)]
mod tests {
    use super::report_flag as f;
    use super::report_type as t;
    use super::*;

    fn sink() -> impl FnMut(LogSeverity, &str) {
        |_, _| {}
    }

    #[test]
    fn defaults_and_store_level() {
        let reports = ReportList::new(f::STORE);
        assert_eq!(reports.print_level(), t::ERROR);
        assert_eq!(reports.store_level(), t::INFO);
        assert!(!reports.report(t::DEBUG, "too low", &mut sink()));
        assert!(reports.report(t::INFO, "kept", &mut sink()));
        assert_eq!(reports.len(), 1);
        assert_eq!(reports.reports()[0].type_str(), "Info");
    }

    #[test]
    fn session_uids_increase() {
        let reports = ReportList::new(f::STORE);
        reports.report(t::ERROR, "a", &mut sink());
        reports.report(t::ERROR, "b", &mut sink());
        let list = reports.reports();
        assert!(list[1].session_uid > list[0].session_uid);
    }

    #[test]
    fn print_test_rules() {
        let mut reports = ReportList::new(f::PRINT);
        assert!(!reports.print_test(t::WARNING));
        assert!(reports.print_test(t::ERROR));
        reports.background = true;
        assert!(reports.print_test(t::DEBUG));
        let owner = ReportList::new(f::PRINT | f::PRINT_HANDLED_BY_OWNER);
        assert!(!owner.print_test(t::ERROR));
        assert!(print_test_opt(None, t::DEBUG));
    }

    #[test]
    fn string_prepend_and_last_displayable() {
        let reports = ReportList::new(f::STORE);
        reports.report(t::OPERATOR, "op", &mut sink());
        reports.report(t::WARNING, "careful", &mut sink());
        reports.prepend("ctx: ");
        assert_eq!(
            reports.to_string_at_level(t::WARNING).unwrap(),
            "Warning: ctx: careful\n"
        );
        assert_eq!(reports.last_displayable().unwrap().message, "ctx: careful");
        assert!(reports.contains(t::WARNING));
        assert!(!reports.contains(t::ERROR));
    }

    #[test]
    fn move_and_write() {
        let src = ReportList::new(f::STORE);
        src.report(t::ERROR, "boom", &mut sink());
        let dst = ReportList::new(f::STORE);
        dst.move_from(&src);
        assert!(src.is_empty());
        let mut buf = Vec::new();
        dst.write_to(&mut buf, Some("head\n")).unwrap();
        assert_eq!(String::from_utf8(buf).unwrap(), "head\nboom  # Error\n");
    }

    #[test]
    fn type_names_and_severity() {
        assert_eq!(report_type_str(t::ERROR_INVALID_INPUT), "Invalid Input Error");
        assert_eq!(report_type_str(0), "Undefined Type");
        assert_eq!(log_severity(t::PROPERTY), LogSeverity::Info);
        assert_eq!(log_severity(t::ERROR_ALL), LogSeverity::Ignored);
    }
}
