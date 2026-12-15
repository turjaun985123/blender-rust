//! Rust port of `source/blender/python/intern/bpy_traceback.hh`.
//!
//! Declaration of the helper that locates, inside the currently pending
//! Python exception, the source position belonging to a given script file
//! so the text editor can jump to the offending line.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_traceback.hh";
pub const ORIGINAL_LINES: u32 = 16;
pub const STATUS: &str = "written";

/// Source span recovered from a Python exception.
///
/// Line numbers are 1-based as reported by CPython; `-1` means "unknown".
/// Offsets are 0-based column positions, also `-1` when unknown (the
/// original initialises offsets to 0 and only syntax errors fill them).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScriptErrorJump {
    pub lineno: i32,
    pub offset: i32,
    pub lineno_end: i32,
    pub offset_end: i32,
}

impl Default for ScriptErrorJump {
    /// Matches the original out-parameter initialisation.
    fn default() -> Self {
        Self { lineno: -1, offset: 0, lineno_end: -1, offset_end: 0 }
    }
}

/// Signature of the ported entry point (implemented in the `.cc` port):
/// given the script `filepath`, find the innermost traceback frame (or the
/// syntax-error location) belonging to that file. Returns `None` when no
/// exception is pending or no frame matches.
pub type PythonScriptErrorJumpFn = fn(filepath: &str) -> Option<ScriptErrorJump>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_span_matches_original_initialisation() {
        let jump = ScriptErrorJump::default();
        assert_eq!((jump.lineno, jump.offset, jump.lineno_end, jump.offset_end), (-1, 0, -1, 0));
    }
}
