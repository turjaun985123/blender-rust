//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_report.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Report lists: typed user-facing messages with print/store levels.
//! Omissions: console logging backend and timer; filtering is real.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_report.hh";
pub const ORIGINAL_LINES: u32 = 161;
pub const STATUS: &str = "written-partial";


use std::sync::atomic::{AtomicI32, Ordering};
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
    pub const ERROR_ALL: u16 = ERROR | ERROR_INVALID_INPUT
        | ERROR_INVALID_CONTEXT | ERROR_OUT_OF_MEMORY;
}
pub mod report_list_flags {
    pub const PRINT: i32 = 1 << 0;
    pub const STORE: i32 = 1 << 1;
    pub const FREE: i32 = 1 << 2;
    pub const OP_HOLD: i32 = 1 << 3;
    pub const PRINT_HANDLED_BY_OWNER: i32 = 1 << 4;
}
pub fn report_type_str(report_type: u16) -> &'static str {
    match report_type {
        report_type::DEBUG => "Debug",
        report_type::INFO => "Info",
        report_type::OPERATOR => "Operator",
        report_type::PROPERTY => "Property",
        report_type::WARNING => "Warning",
        t if t & report_type::ERROR_ALL != 0 => "Error",
        _ => "Report",
    }
}
static NEXT_SESSION_UID: AtomicI32 = AtomicI32::new(1);
#[derive(Clone, Debug)]
pub struct Report {
    pub report_type: u16,
    pub flag: i16,
    pub len: usize,
    pub typestr: &'static str,
    pub message: String,
    pub session_uid: i32,
}
#[derive(Clone, Debug)]
pub struct ReportList {
    pub list: Vec<Report>,
    pub print_level: u16,
    pub store_level: u16,
    pub flag: i32,
    pub printed: Vec<String>,
}
impl Default for ReportList {
    fn default() -> Self {
        Self { list: Vec::new(),
            print_level: report_type::WARNING | report_type::ERROR_ALL,
            store_level: report_type::INFO | report_type::OPERATOR
                | report_type::WARNING | report_type::ERROR_ALL,
            flag: report_list_flags::PRINT | report_list_flags::STORE,
            printed: Vec::new() }
    }
}
impl ReportList {
    pub fn init() -> Self { Self::default() }
    pub fn free(&mut self) { self.list.clear(); self.printed.clear(); }
    pub fn clear(&mut self) { self.list.clear(); }
    pub fn report(&mut self, report_type: u16, message: &str) {
        if self.flag & report_list_flags::PRINT != 0 && report_type & self.print_level != 0 {
            self.printed.push(format!("{}: {message}", report_type_str(report_type)));
        }
        if self.flag & report_list_flags::STORE != 0 && report_type & self.store_level != 0 {
            self.list.push(Report { report_type, flag: 0, len: message.len(),
                typestr: report_type_str(report_type), message: message.into(),
                session_uid: NEXT_SESSION_UID.fetch_add(1, Ordering::SeqCst) });
        }
    }
    pub fn prepend(&mut self, report_type: u16, message: &str) {
        let before = self.list.len();
        self.report(report_type, message);
        if self.list.len() > before {
            let report = self.list.pop().unwrap();
            self.list.insert(0, report);
        }
    }
    pub fn move_to_reports(&mut self, other: &mut ReportList) {
        other.list.append(&mut self.list);
    }
    pub fn print_level_set(&mut self, level: u16) { self.print_level = level; }
    pub fn store_level_set(&mut self, level: u16) { self.store_level = level; }
    pub fn print_test(&self, report_type: u16) -> bool {
        report_type & self.print_level != 0
    }
    /// Render stored reports as text (upstream print/log).
    pub fn print(&self) -> String {
        self.list.iter().map(|r| format!("{}: {}", r.typestr, r.message))
            .collect::<Vec<_>>().join("\n")
    }
    pub fn last_displayable(&self) -> Option<&Report> {
        self.list.iter().rev().find(|r|
            r.report_type & (report_type::INFO | report_type::WARNING
                | report_type::ERROR_ALL) != 0)
    }
    pub fn contain(&self, report_type: u16) -> bool {
        self.list.iter().any(|r| r.report_type & report_type != 0)
    }
    pub fn write_file(&self, path: &std::path::Path) -> std::io::Result<()> {
        std::fs::write(path, self.print())
    }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn reports_filter() {
    let mut reports = ReportList::init();
    reports.report(report_type::INFO, "hello");
    reports.report(report_type::ERROR, "boom");
    reports.report(report_type::DEBUG, "hidden");
    assert_eq!(reports.list.len(), 2);
    assert!(reports.contain(report_type::ERROR));
    assert_eq!(reports.last_displayable().unwrap().message, "boom");
    assert_eq!(reports.printed.len(), 1); // only error prints by default
} }
