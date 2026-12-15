//! Conversion of upstream Blender file `source/blender/python/intern/bpy_capi_utils.hh` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_capi_utils.hh";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting) (declarations only, as in the header)";

/// Minimum Python: header errors below 3.13 (`PY_VERSION_HEX < 0x030d0000`).
pub const MIN_PY_VERSION_HEX: u32 = 0x030d_0000;
pub fn python_version_ok(version_hex: u32) -> bool { version_hex >= MIN_PY_VERSION_HEX }
pub const DECLARATIONS: &[&str] = &[
    "BPy_reports_to_error", "BPy_reports_write_stdout", "BPy_errors_to_report_ex",
    "BPy_errors_to_report", "BPY_context_get", "bpy_context_set",
    "bpy_context_set_allow_null", "bpy_context_clear",
];
/// Stand-in report record; `clear` frees the list after conversion.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReportList { pub messages: Vec<String>, pub print_level: i32 }
pub trait CapiUtilsApi {
    fn reports_to_error(&self, reports: &mut ReportList, clear: bool) -> i16;
    fn errors_to_report(&self, reports: &mut ReportList) -> bool;
    fn context_set(&self, has_context: bool, allow_null: bool) -> bool;
}
#[cfg(test)]
mod tests {
    #[test] fn version_gate() {
        assert!(super::python_version_ok(0x030d_0000));
        assert!(!super::python_version_ok(0x030c_0000));
        assert_eq!(super::DECLARATIONS.len(), 8);
    }
}
