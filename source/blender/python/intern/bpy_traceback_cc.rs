//! Rust port of `source/blender/python/intern/bpy_traceback.cc`.
//!
//! Extracts, from the currently pending Python exception, the source
//! position inside a given script file so the editor can jump to it.
//! CPython objects are modelled as plain records; the decision logic
//! (syntax-error attribute parsing, path matching, innermost-frame search)
//! is ported faithfully. No CPython FFI is performed.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_traceback.cc";
pub const ORIGINAL_LINES: u32 = 280;
pub const STATUS: &str =
    "written-partial: CPython exception fetch/restore and attribute access modelled as records, no FFI";

/// Attribute names the original looks up on exception/traceback objects
/// via interned identifiers.
pub mod py_identifiers {
    pub const STRING: &str = "<string>";
    pub const MSG: &str = "msg";
    pub const FILENAME: &str = "filename";
    pub const LINENO: &str = "lineno";
    pub const OFFSET: &str = "offset";
    pub const END_LINENO: &str = "end_lineno";
    pub const END_OFFSET: &str = "end_offset";
    pub const TB_LINENO: &str = "tb_lineno";
    pub const TEXT: &str = "text";
}

/// A Python attribute value, reduced to the shapes this file inspects.
#[derive(Clone, Debug, PartialEq)]
pub enum PyValue {
    None,
    Int(i64),
    Str(String),
    /// Present but of some other type (attribute lookup succeeded).
    Other,
    /// Attribute lookup failed (exception set in CPython terms).
    Missing,
}

/// Stand-in for a `SyntaxError` instance (or subclass) with its attributes.
#[derive(Clone, Debug)]
pub struct SyntaxErrorObject {
    /// True only for the exact `SyntaxError` type, not subclasses; the
    /// original reads `end_lineno`/`end_offset` only in that case.
    pub is_exact_syntax_error: bool,
    pub msg: PyValue,
    pub filename: PyValue,
    pub lineno: PyValue,
    pub offset: PyValue,
    pub end_lineno: PyValue,
    pub end_offset: PyValue,
    pub text: PyValue,
}

/// Parsed syntax-error fields, mirroring the original out-parameters.
#[derive(Clone, Debug, PartialEq)]
pub struct ParsedSyntaxError {
    pub message: PyValue,
    pub filename: String,
    pub lineno: i32,
    pub offset: i32,
    pub end_lineno: i32,
    pub end_offset: i32,
    pub text: Option<PyValue>,
}

fn as_int(value: &PyValue) -> Option<i32> {
    match value {
        // Negative values are only an error when CPython also raised;
        // a legitimately stored negative passes through, as upstream.
        PyValue::Int(v) => i32::try_from(*v).ok(),
        _ => None,
    }
}

/// Port of the syntax-error attribute extraction. Returns `None` on any
/// missing/invalid required attribute, like the original's failure path.
pub fn parse_syntax_error(err: &SyntaxErrorObject) -> Option<ParsedSyntaxError> {
    if err.msg == PyValue::Missing {
        return None;
    }
    let filename = match &err.filename {
        PyValue::Missing => return None,
        PyValue::None => py_identifiers::STRING.to_string(),
        PyValue::Str(name) => name.clone(),
        _ => return None,
    };
    let lineno = as_int(&err.lineno)?;
    let offset = match &err.offset {
        PyValue::None => -1,
        other => as_int(other)?,
    };
    let (end_lineno, end_offset) = if err.is_exact_syntax_error {
        let end_lineno = match &err.end_lineno {
            // Missing (lookup error, cleared upstream) or None: fall back
            // to the start line.
            PyValue::Missing | PyValue::None => lineno,
            other => as_int(other)?,
        };
        let end_offset = match &err.end_offset {
            PyValue::Missing | PyValue::None => -1,
            other => as_int(other)?,
        };
        (end_lineno, end_offset)
    } else {
        // Subclasses get no end position.
        (lineno, -1)
    };
    let text = match &err.text {
        PyValue::Missing => return None,
        PyValue::None => None,
        other => Some(other.clone()),
    };
    Some(ParsedSyntaxError {
        message: err.msg.clone(),
        filename,
        lineno,
        offset,
        end_lineno,
        end_offset,
        text,
    })
}

/// One traceback frame: the code object's filename plus the frame's line.
/// `tb_lineno` is `-1` when CPython has not materialised it, in which case
/// the attribute fallback value is used.
#[derive(Clone, Debug)]
pub struct TracebackFrame {
    pub filename: String,
    pub tb_lineno: i32,
    /// Value of the `tb_lineno` attribute lookup, consulted only when the
    /// stored field is `-1`. `Missing` models the "should never happen"
    /// branch that prints the error upstream.
    pub tb_lineno_attr: PyValue,
}

/// Line number of a traceback frame, `-1` on failure.
pub fn traceback_line_number(frame: &TracebackFrame) -> i32 {
    if frame.tb_lineno != -1 {
        return frame.tb_lineno;
    }
    match &frame.tb_lineno_attr {
        PyValue::Int(v) => i32::try_from(*v).unwrap_or(-1),
        _ => -1,
    }
}

/// Path comparison in the spirit of `BLI_path_cmp`: separators are
/// normalised (`\` vs `/` equivalent, repeated separators collapsed,
/// trailing separator ignored) and, on Windows, case is folded.
pub fn path_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    fn normalize(path: &str) -> String {
        let mut out = String::with_capacity(path.len());
        let mut last_sep = false;
        for ch in path.chars() {
            let ch = if ch == '\\' { '/' } else { ch };
            if ch == '/' {
                if last_sep {
                    continue;
                }
                last_sep = true;
            } else {
                last_sep = false;
            }
            out.push(ch);
        }
        while out.len() > 1 && out.ends_with('/') {
            out.pop();
        }
        if cfg!(windows) {
            out.make_ascii_lowercase();
        }
        out
    }
    normalize(a).cmp(&normalize(b))
}

/// The original match test: exact path match, or match after skipping a
/// single leading slash/backslash that Python may have prepended.
fn path_matches(candidate: &str, filepath: &str) -> bool {
    use std::cmp::Ordering::Equal;
    if path_cmp(candidate, filepath) == Equal {
        return true;
    }
    let first = candidate.as_bytes().first();
    if matches!(first, Some(b'\\') | Some(b'/')) {
        return path_cmp(&candidate[1..], filepath) == Equal;
    }
    false
}

/// Stand-in for the fetched pending exception state.
#[derive(Clone, Debug)]
pub enum PendingException {
    /// No exception pending (`PyErr_Fetch` returned nulls).
    None,
    Syntax(SyntaxErrorObject),
    /// Any other exception, with its traceback frames outermost-first.
    Other { traceback: Vec<TracebackFrame> },
}

/// Recovered source span (see the header port for field semantics).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScriptErrorJump {
    pub lineno: i32,
    pub offset: i32,
    pub lineno_end: i32,
    pub offset_end: i32,
}

impl Default for ScriptErrorJump {
    fn default() -> Self {
        Self { lineno: -1, offset: 0, lineno_end: -1, offset_end: 0 }
    }
}

/// Port of `python_script_error_jump`. The caller supplies the fetched
/// exception (which the original restores before returning, so it stays
/// pending); the result is `Some(span)` only when a position inside
/// `filepath` was found.
pub fn python_script_error_jump(
    filepath: &str,
    exception: &PendingException,
) -> Option<ScriptErrorJump> {
    match exception {
        PendingException::None => None,
        PendingException::Syntax(err) => {
            // Syntax errors carry no traceback; use their attributes.
            let parsed = parse_syntax_error(err)?;
            if path_matches(&parsed.filename, filepath) {
                Some(ScriptErrorJump {
                    lineno: parsed.lineno,
                    offset: parsed.offset,
                    lineno_end: parsed.end_lineno,
                    offset_end: parsed.end_offset,
                })
            } else {
                None
            }
        }
        PendingException::Other { traceback } => {
            // Keep scanning after a match so the innermost frame wins.
            let mut found: Option<ScriptErrorJump> = None;
            for frame in traceback {
                if path_matches(&frame.filename, filepath) {
                    let lineno = traceback_line_number(frame);
                    found = Some(ScriptErrorJump {
                        lineno,
                        offset: 0,
                        lineno_end: lineno,
                        offset_end: 0,
                    });
                }
            }
            found
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn syntax(filename: PyValue, exact: bool) -> SyntaxErrorObject {
        SyntaxErrorObject {
            is_exact_syntax_error: exact,
            msg: PyValue::Str("bad syntax".into()),
            filename,
            lineno: PyValue::Int(7),
            offset: PyValue::Int(3),
            end_lineno: PyValue::Int(7),
            end_offset: PyValue::Int(9),
            text: PyValue::Str("x = = 1".into()),
        }
    }

    #[test]
    fn syntax_error_match_with_leading_slash() {
        let exc = PendingException::Syntax(syntax(PyValue::Str("/home/u/a.py".into()), true));
        let jump = python_script_error_jump("home/u/a.py", &exc).unwrap();
        assert_eq!((jump.lineno, jump.offset, jump.offset_end), (7, 3, 9));
    }

    #[test]
    fn syntax_subclass_has_no_end_offset() {
        let parsed = parse_syntax_error(&syntax(PyValue::None, false)).unwrap();
        assert_eq!(parsed.filename, "<string>");
        assert_eq!((parsed.end_lineno, parsed.end_offset), (7, -1));
    }

    #[test]
    fn innermost_traceback_frame_wins() {
        let frame = |name: &str, line: i32| TracebackFrame {
            filename: name.into(),
            tb_lineno: line,
            tb_lineno_attr: PyValue::Missing,
        };
        let exc = PendingException::Other {
            traceback: vec![frame("a.py", 1), frame("b.py", 2), frame("a.py", 5)],
        };
        let jump = python_script_error_jump("a.py", &exc).unwrap();
        assert_eq!(jump.lineno, 5);
        assert_eq!(jump.lineno_end, 5);
    }

    #[test]
    fn no_exception_no_jump() {
        assert_eq!(python_script_error_jump("a.py", &PendingException::None), None);
    }

    #[test]
    fn tb_lineno_attribute_fallback() {
        let frame = TracebackFrame {
            filename: "a.py".into(),
            tb_lineno: -1,
            tb_lineno_attr: PyValue::Int(42),
        };
        assert_eq!(traceback_line_number(&frame), 42);
    }
}
