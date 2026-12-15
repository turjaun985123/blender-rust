//! Conversion of upstream Blender file `source/blender/python/BPY_extern_run.hh` (commit 7d892b4e).
//! Python bridge logic over stand-ins; the CPython C-API runtime itself
//! is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/BPY_extern_run.hh";
pub const ORIGINAL_LINES: u32 = 252;
pub const STATUS: &str =
    "written-partial: CPython C-API runtime (PyRun_File/Py_CompileStringObject/PyEval_EvalCode execution, imports, exception reporting)";

use std::collections::BTreeMap;

/// Stand-ins for the forward-declared upstream types.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BContext {
    pub id: u64,
}

/// A Blender text block (`Text`): name plus source lines and cursor.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Text {
    pub name: String,
    pub lines: Vec<String>,
    pub cursor_line: usize,
}
impl Text {
    pub fn source(&self) -> String {
        self.lines.join("\n")
    }
    /// `__file__` for a text block: blend file path joined with the
    /// text name, as upstream constructs it for error messages.
    pub fn dunder_file(&self, blend_filepath: &str) -> String {
        if blend_filepath.is_empty() {
            self.name.clone()
        } else {
            format!("{blend_filepath}/{}", self.name)
        }
    }
    /// `do_jump`: move the cursor to the error line (1-based upstream).
    pub fn jump_to_error(&mut self, line_1_based: usize) {
        if line_1_based > 0 && line_1_based <= self.lines.len() {
            self.cursor_line = line_1_based - 1;
        }
    }
}

/// `ReportList` stand-in: collected report messages.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReportList {
    pub messages: Vec<String>,
}
impl ReportList {
    pub fn report(&mut self, message: impl Into<String>) {
        self.messages.push(message.into());
    }
}

/// `IDProperty` stand-in, limited to the simple value kinds the
/// locals/result API supports (None, bool, int, float, string);
/// integers are limited to signed 32-bit upstream.
#[derive(Clone, Debug, PartialEq)]
pub enum IdProperty {
    None,
    Bool(bool),
    Int(i32),
    Float(f64),
    String(String),
    Group(BTreeMap<String, IdProperty>),
}
impl IdProperty {
    pub fn as_group(&self) -> Option<&BTreeMap<String, IdProperty>> {
        match self {
            IdProperty::Group(map) => Some(map),
            _ => None,
        }
    }
    /// Validate a result value against the documented limits.
    pub fn is_simple_result(&self) -> bool {
        !matches!(self, IdProperty::Group(_))
    }
}

/// How a snippet is compiled: `eval` for single expressions, `exec`
/// for full scripts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunMode {
    Eval,
    Exec,
}
impl RunMode {
    pub fn compile_mode_name(&self) -> &'static str {
        match self {
            RunMode::Eval => "eval",
            RunMode::Exec => "exec",
        }
    }
}

/// A prepared run request: the common arguments shared by the
/// `BPY_run_*` family. `imports` are module names imported first;
/// failure to import any of them prevents further execution.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RunRequest {
    pub context: Option<BContext>,
    pub imports: Vec<String>,
    pub source: String,
    pub filename: String,
    pub mode: Option<RunMode>,
}
impl RunRequest {
    pub fn new(source: &str, mode: RunMode) -> Self {
        Self {
            source: source.to_string(),
            filename: "<string>".to_string(),
            mode: Some(mode),
            ..Self::default()
        }
    }
    pub fn with_imports(mut self, imports: &[&str]) -> Self {
        self.imports = imports.iter().map(|s| s.to_string()).collect();
        self
    }
    /// Import prelude prepended upstream for convenience, so small
    /// expressions need not become multi-line blocks.
    pub fn import_prelude(&self) -> String {
        self.imports
            .iter()
            .map(|name| format!("import {name}\n"))
            .collect()
    }
    pub fn full_source(&self) -> String {
        format!("{}{}", self.import_prelude(), self.source)
    }
}

/// Outcome of a run: success, or failure with the exception text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunOutcome {
    Success,
    Failure { error: String, line: Option<usize> },
}
impl RunOutcome {
    pub fn is_success(&self) -> bool {
        matches!(self, RunOutcome::Success)
    }
    /// Forward a failure to `reports` when present; upstream prints to
    /// stdout and clears the error when reports is null.
    pub fn report_to(&self, reports: Option<&mut ReportList>, prefix: Option<&str>) -> Option<String> {
        match self {
            RunOutcome::Success => None,
            RunOutcome::Failure { error, .. } => {
                let text = match prefix {
                    Some(prefix) => format!("{prefix}{error}"),
                    None => error.clone(),
                };
                match reports {
                    Some(reports) => {
                        reports.report(text);
                        None
                    }
                    None => Some(text),
                }
            }
        }
    }
}

/// `BPy_RunErrInfo`: how errors from the `BPY_run_string_as_*` family
/// are forwarded. When absent upstream, errors print to stdout.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RunErrInfo {
    /// Brief single-line text (e.g. for the status bar).
    pub use_single_line_error: bool,
    pub report_prefix: Option<String>,
    /// Allocated exception text is assigned here when requested.
    pub r_string: Option<String>,
}
impl RunErrInfo {
    pub fn new(use_single_line_error: bool, report_prefix: Option<&str>) -> Self {
        Self {
            use_single_line_error,
            report_prefix: report_prefix.map(|s| s.to_string()),
            r_string: None,
        }
    }
    /// Format an exception for this sink: single-line keeps only the
    /// last line (the exception summary), prefix is prepended.
    pub fn format_error(&self, error: &str) -> String {
        let body = if self.use_single_line_error {
            error.lines().last().unwrap_or(error)
        } else {
            error
        };
        match &self.report_prefix {
            Some(prefix) => format!("{prefix}{body}"),
            None => body.to_string(),
        }
    }
    /// Record a failure: fills `r_string` and/or reports, mirroring the
    /// upstream field semantics.
    pub fn record_failure(&mut self, error: &str, reports: Option<&mut ReportList>) {
        let text = self.format_error(error);
        self.r_string = Some(text.clone());
        if let Some(reports) = reports {
            reports.report(text);
        }
    }
}

/// Typed result coercions for `BPY_run_string_as_number/intptr/string*`:
/// the evaluated value stand-in plus the conversion rules.
#[derive(Clone, Debug, PartialEq)]
pub enum EvaluatedValue {
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
}
impl EvaluatedValue {
    /// `BPY_run_string_as_number`.
    pub fn as_number(&self) -> Option<f64> {
        match self {
            EvaluatedValue::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            EvaluatedValue::Int(i) => Some(*i as f64),
            EvaluatedValue::Float(f) => Some(*f),
            _ => None,
        }
    }
    /// `BPY_run_string_as_intptr` (ints and pointers).
    pub fn as_intptr(&self) -> Option<i64> {
        match self {
            EvaluatedValue::Bool(b) => Some(i64::from(*b)),
            EvaluatedValue::Int(i) => Some(*i),
            _ => None,
        }
    }
    /// `BPY_run_string_as_string_and_len`: value plus byte length.
    pub fn as_string_and_len(&self) -> Option<(String, usize)> {
        match self {
            EvaluatedValue::Str(s) => Some((s.clone(), s.len())),
            _ => None,
        }
    }
    /// `..._or_none` variants: outer `None` = failure, inner `None` =
    /// the value was Python `None`.
    pub fn as_string_or_none(&self) -> Option<Option<String>> {
        match self {
            EvaluatedValue::None => Some(None),
            EvaluatedValue::Str(s) => Some(Some(s.clone())),
            _ => None,
        }
    }
    pub fn as_string_and_len_or_none(&self) -> Option<Option<(String, usize)>> {
        match self {
            EvaluatedValue::None => Some(None),
            EvaluatedValue::Str(s) => Some(Some((s.clone(), s.len()))),
            _ => None,
        }
    }
    /// Convert to the `IDProperty` result of
    /// `BPY_run_string_exec_with_locals_return_idprop`; `None` value
    /// maps to a null property, ints clamp to the i32 limit check.
    pub fn to_id_property(&self) -> Option<Option<IdProperty>> {
        match self {
            EvaluatedValue::None => Some(None),
            EvaluatedValue::Bool(b) => Some(Some(IdProperty::Bool(*b))),
            EvaluatedValue::Int(i) => {
                i32::try_from(*i).ok().map(|v| Some(IdProperty::Int(v)))
            }
            EvaluatedValue::Float(f) => Some(Some(IdProperty::Float(*f))),
            EvaluatedValue::Str(s) => Some(Some(IdProperty::String(s.clone()))),
        }
    }
}

/// Valid Python identifier check for `result_var_name`, which upstream
/// requires to be a valid identifier.
pub fn is_valid_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// `BPY_string_compile_check` stand-in: balanced brackets and no
/// unterminated string literal on any line. (Real compilation is the
/// CPython omission named in STATUS.)
pub fn string_compile_check(expr: &str) -> bool {
    let mut depth: i32 = 0;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for ch in expr.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        match quote {
            Some(q) => {
                if ch == '\\' {
                    escaped = true;
                } else if ch == q {
                    quote = None;
                } else if ch == '\n' {
                    return false;
                }
            }
            None => match ch {
                '\'' | '"' => quote = Some(ch),
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => {
                    depth -= 1;
                    if depth < 0 {
                        return false;
                    }
                }
                _ => {}
            },
        }
    }
    depth == 0 && quote.is_none()
}

/// Request builders mirroring each declared entry point, so callers
/// keep the documented argument shapes.
pub fn run_filepath_request(context: BContext, filepath: &str) -> RunRequest {
    RunRequest {
        context: Some(context),
        filename: filepath.to_string(),
        mode: Some(RunMode::Exec),
        ..RunRequest::default()
    }
}
pub fn run_text_request(context: BContext, text: &Text, blend_filepath: &str) -> RunRequest {
    RunRequest {
        context: Some(context),
        source: text.source(),
        filename: text.dunder_file(blend_filepath),
        mode: Some(RunMode::Exec),
        ..RunRequest::default()
    }
}
pub fn run_string_exec_request(context: Option<BContext>, imports: &[&str], expr: &str) -> RunRequest {
    let mut req = RunRequest::new(expr, RunMode::Exec).with_imports(imports);
    req.context = context;
    req
}
pub fn run_string_eval_request(context: Option<BContext>, imports: &[&str], expr: &str) -> RunRequest {
    let mut req = RunRequest::new(expr, RunMode::Eval).with_imports(imports);
    req.context = context;
    req
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_file_and_jump() {
        let mut text = Text {
            name: "script.py".into(),
            lines: vec!["a=1".into(), "b=2".into()],
            cursor_line: 0,
        };
        assert_eq!(text.dunder_file("/tmp/scene.blend"), "/tmp/scene.blend/script.py");
        assert_eq!(text.dunder_file(""), "script.py");
        text.jump_to_error(2);
        assert_eq!(text.cursor_line, 1);
        text.jump_to_error(99);
        assert_eq!(text.cursor_line, 1);
    }
    #[test]
    fn imports_prelude_and_modes() {
        let req = run_string_eval_request(None, &["bpy", "math"], "math.pi");
        assert_eq!(req.full_source(), "import bpy\nimport math\nmath.pi");
        assert_eq!(req.mode.unwrap().compile_mode_name(), "eval");
    }
    #[test]
    fn err_info_single_line_and_prefix() {
        let mut info = RunErrInfo::new(true, Some("Error: "));
        let mut reports = ReportList::default();
        info.record_failure("Traceback...\nValueError: bad", Some(&mut reports));
        assert_eq!(info.r_string.as_deref(), Some("Error: ValueError: bad"));
        assert_eq!(reports.messages.len(), 1);
    }
    #[test]
    fn value_coercions() {
        assert_eq!(EvaluatedValue::Int(3).as_number(), Some(3.0));
        assert_eq!(EvaluatedValue::Str("x".into()).as_number(), None);
        assert_eq!(EvaluatedValue::None.as_string_or_none(), Some(None));
        assert_eq!(
            EvaluatedValue::Str("ab".into()).as_string_and_len(),
            Some(("ab".to_string(), 2))
        );
        assert_eq!(EvaluatedValue::Int(i64::from(i32::MAX) + 1).to_id_property(), None);
        assert!(is_valid_identifier("result_1"));
        assert!(!is_valid_identifier("1result"));
    }
    #[test]
    fn compile_check() {
        assert!(string_compile_check("f(x, [1, 2])"));
        assert!(!string_compile_check("f(x"));
        assert!(!string_compile_check("'unterminated"));
        assert!(string_compile_check("a = 'it\\'s'"));
    }
}
