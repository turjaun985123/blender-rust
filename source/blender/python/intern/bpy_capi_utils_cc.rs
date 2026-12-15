//! Conversion of upstream Blender file `source/blender/python/intern/bpy_capi_utils.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_capi_utils.cc";
pub const ORIGINAL_LINES: u32 = 141;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); BKE report list internals and exception-buffer formatting";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report { pub type_level: i32, pub type_str: String, pub message: String }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReportList {
    pub reports: Vec<Report>,
    pub print_level: i32,
    pub store_level: i32,
    pub flag: u32,
}
pub const RPT_ERROR: i32 = 1 << 5;
pub const RPT_PRINT_HANDLED_BY_OWNER: u32 = 1 << 4;
/// `BPy_reports_to_error`: -1 when an error string was set as the Python
/// exception, 0 otherwise; `clear` frees the reports either way.
pub fn reports_to_error(
    reports: &mut ReportList, error_string: Option<String>, clear: bool,
) -> (i16, Option<String>) {
    if clear { reports.reports.clear(); }
    match error_string {
        Some(s) => (-1, Some(s)),
        None => (0, None),
    }
}
/// `BPy_reports_write_stdout`: header (when given) then `type: message`
/// lines for reports at/above print level; nothing when none qualify.
pub fn reports_write_stdout(reports: &ReportList, header: Option<&str>) -> Vec<String> {
    let visible: Vec<&Report> = reports.reports.iter()
        .filter(|r| r.type_level >= reports.print_level).collect();
    if visible.is_empty() { return Vec::new(); }
    let mut lines = Vec::new();
    if let Some(h) = header { lines.push(h.to_string()); }
    for r in visible { lines.push(format!("{}: {}", r.type_str, r.message)); }
    lines
}
/// `BPy_errors_to_report_ex` message assembly: trailing newlines stripped,
/// default prefix "Python", optional `Location: file:line` suffix.
/// Returns None when no Python error occurred (upstream returns true).
pub fn errors_to_report_message(
    error_text: Option<&str>, error_prefix: Option<&str>,
    location: Option<(&str, i32)>,
) -> Option<String> {
    let text = error_text?;
    let text = text.trim_end_matches('\n');
    let prefix = error_prefix.unwrap_or("Python");
    Some(match location {
        Some((file, line)) => format!("{}: {}\nLocation: {}:{}", prefix, text, file, line),
        None => format!("{}: {}", prefix, text),
    })
}
/// Whether a temporary owner-handled list buffers the report first.
pub fn needs_temp_list(flag: u32) -> bool { flag & RPT_PRINT_HANDLED_BY_OWNER == 0 }
/// `BPy_errors_to_report` is the ex-form with (null, full, location).
pub const ERRORS_TO_REPORT_DEFAULTS: (bool, bool) = (true, true);
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn reports() {
        let mut list = ReportList { print_level: 2, ..Default::default() };
        list.reports = vec![
            Report { type_level: 1, type_str: "Info".into(), message: "a".into() },
            Report { type_level: 3, type_str: "Error".into(), message: "b".into() },
        ];
        assert_eq!(reports_write_stdout(&list, Some("H")), vec!["H", "Error: b"]);
        let (code, err) = reports_to_error(&mut list, Some("boom".into()), true);
        assert_eq!((code, err.as_deref()), (-1, Some("boom")));
        assert!(list.reports.is_empty());
        assert_eq!(errors_to_report_message(Some("x\n\n"), None, Some(("f.py", 4))).unwrap(),
                   "Python: x\nLocation: f.py:4");
        assert!(errors_to_report_message(None, None, None).is_none());
    }
}
