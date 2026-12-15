//! Conversion of upstream Blender file `source/blender/python/intern/bpy_interface_run.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_interface_run.cc";
pub const ORIGINAL_LINES: u32 = 645;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); script compile/execute, IDProperty conversion";

pub const STRING_NAMESPACE_FILE: &str = "<blender string>";
pub const LOCALS_NAMESPACE_FILE: &str = "<BPY_run_string_exec_with_locals>";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunMode { Eval, File }
impl RunMode {
    pub fn name(self) -> &'static str {
        match self { Self::Eval => "Py_eval_input", Self::File => "Py_file_input" }
    }
}
/// Text-block filepath: blend path + separator + text name (id.name + 2).
pub fn text_filepath(blend_path: &str, text_name: &str, sep: char) -> String {
    format!("{}{}{}", blend_path, sep, text_name)
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScriptSource {
    Filepath(String),
    Text { name: String, compiled: bool },
}
/// `python_script_exec` pre-checks and error messages.
pub fn script_exec_plan(
    source: Option<&ScriptSource>, file_exists: bool, is_directory: bool,
) -> Result<RunMode, String> {
    match source {
        None => Err("filepath or text required".to_string()),
        Some(ScriptSource::Text { .. }) => Ok(RunMode::File),
        Some(ScriptSource::Filepath(path)) => {
            if is_directory {
                Err(format!("Python file \"{}\" is a directory", path))
            } else if !file_exists {
                Err(format!("Python file \"{}\" could not be opened", path))
            } else { Ok(RunMode::File) }
        }
    }
}
pub fn run_filepath(path: &str) -> ScriptSource { ScriptSource::Filepath(path.to_string()) }
pub fn run_text(name: &str, compiled: bool) -> ScriptSource {
    ScriptSource::Text { name: name.to_string(), compiled }
}
/// `BPY_string_compile_check`: compile errors are cleared, result is bool.
pub fn string_compile_check(compiles: bool) -> bool { compiles }
/// Error handling: reports and/or captured string, else printed/cleared.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunErrInfo {
    pub has_reports: bool,
    pub capture_string: bool,
    pub use_single_line_error: bool,
}
pub fn handle_error(info: RunErrInfo, full: &str, simple: &str) -> Option<String> {
    if !(info.has_reports || info.capture_string) { return None; }
    let text = if info.use_single_line_error { simple } else { full };
    if info.capture_string { Some(text.to_string()) } else { None }
}
/// IDProperty conversion supports bool/int/float/string/None only.
#[derive(Clone, Debug, PartialEq)]
pub enum IdPropValue { Bool(bool), Int(i64), Float(f64), Str(String), None, Unsupported }
pub fn pyobject_to_idprop(name: &str, value: IdPropValue) -> Option<(String, IdPropValue)> {
    match value {
        IdPropValue::Unsupported => None,
        other => Some((name.to_string(), other)),
    }
}
/// Typed run-string results and their namespace labels.
pub const RESULT_LABELS: &[(&str, &str)] = &[
    ("number", "<expr as number>"), ("string", "<expr as string>"),
    ("intptr", "<expr as intptr>"),
];
pub fn run_as_number(result: Option<f64>) -> Option<f64> { result }
pub fn run_as_string(result: Option<String>) -> Option<String> { result }
pub fn run_as_string_or_none(result: Option<Option<String>>) -> Option<Option<String>> { result }
pub fn run_as_intptr(result: Option<i64>) -> Option<i64> { result }
/// Context restore rule in `bpy_run_with_context_or_null`.
pub fn should_restore_context(context_set: bool, same_context: bool) -> bool {
    context_set && !same_context
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn plans() {
        assert_eq!(text_filepath("/a/b.blend", "script.py", '/'), "/a/b.blend/script.py");
        assert!(script_exec_plan(None, false, false).is_err());
        assert!(script_exec_plan(Some(&run_filepath("/x")), false, true).is_err());
        assert!(script_exec_plan(Some(&run_text("t", false)), false, false).is_ok());
        assert_eq!(handle_error(RunErrInfo::default(), "full", "simple"), None);
        assert!(pyobject_to_idprop("x", IdPropValue::Unsupported).is_none());
        assert!(should_restore_context(true, false));
    }
}
