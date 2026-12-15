//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/preprocessor.hh`.
//!
//! Self-contained; not module-wired. Written, not run (write-only program).
//! This header declares one entry point; the implementation lives in the
//! sibling `preprocessor_cc.rs` mirror, so here the declaration is modelled
//! as a trait plus the documented contract and a local error-handler stand-in
//! for `parser::ErrorHandler` (from `utils.hh`).

use std::collections::HashMap;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/preprocessor.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 49;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: declaration, contract and error-handler stand-in mirrored; implementation is in preprocessor_cc.rs, parser::ErrorHandler is a local stand-in";

/// Features the upstream implementation explicitly does not support.
pub const UNSUPPORTED_FEATURES: &[&str] = &[
    "trigraphs",
    "backslash at end of a line does not continue a token",
    "error checking is incomplete",
    "stringify operator (#)",
    "#include and #line directives are left untouched",
];

/// One reported preprocessor error. `line` is 1-based in the input source;
/// errors from an invalid external definition are reported on line 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreprocessorError {
    pub line: u32,
    pub column: u32,
    pub message: String,
}

impl PreprocessorError {
    pub fn new(line: u32, column: u32, message: impl Into<String>) -> Self {
        Self { line, column, message: message.into() }
    }
}

/// Stand-in for `parser::ErrorHandler`: collects errors; the caller is
/// expected to check `err` before using the preprocessed result.
#[derive(Debug, Default, Clone)]
pub struct ErrorHandler {
    pub default_filename: String,
    pub errors: Vec<PreprocessorError>,
}

impl ErrorHandler {
    pub fn new(default_filename: impl Into<String>) -> Self {
        Self { default_filename: default_filename.into(), errors: Vec::new() }
    }
    pub fn report(&mut self, line: u32, column: u32, message: impl Into<String>) {
        self.errors.push(PreprocessorError::new(line, column, message));
    }
    /// First error, mirroring the upstream `error_handler.err` optional.
    pub fn err(&self) -> Option<&PreprocessorError> {
        self.errors.first()
    }
    pub fn has_error(&self) -> bool {
        !self.errors.is_empty()
    }
}

/// Macros defined outside the current source file: name -> raw definition
/// text following the macro name (including the parameter list of
/// function-like macros, empty for empty definitions). Macros still defined
/// at the end of a file are written back, `#undef` removes entries, so the
/// same map can be fed to the next source file.
pub type ExternalDefines = HashMap<String, String>;

/// The single declared entry point of the header.
///
/// `source` must have comments removed beforehand (the lexer does not handle
/// them). Implementations expand object- and function-like macros (including
/// variadic macros and `##` token pasting), evaluate the conditional
/// directives, honour and update `external_defines`, and leave unsupported
/// directives (`#include`, `#line`, `#pragma`, ...) untouched.
pub trait Preprocessor {
    fn preprocess(
        &mut self,
        source: &str,
        external_defines: &mut ExternalDefines,
        error_handler: &mut ErrorHandler,
    ) -> String;
}

/// Convenience adapter: any closure with the declared signature can serve as
/// the preprocessor once the files are module-wired.
pub struct ClosurePreprocessor<F>(pub F);

impl<F> Preprocessor for ClosurePreprocessor<F>
where
    F: FnMut(&str, &mut ExternalDefines, &mut ErrorHandler) -> String,
{
    fn preprocess(
        &mut self,
        source: &str,
        external_defines: &mut ExternalDefines,
        error_handler: &mut ErrorHandler,
    ) -> String {
        (self.0)(source, external_defines, error_handler)
    }
}

/// True when `source` still contains a comment opener, violating the
/// documented precondition of `preprocess`.
pub fn source_has_comments(source: &str) -> bool {
    source.contains("//") || source.contains("/*")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract_constants() {
        assert_eq!(ORIGINAL_LINES, 49);
        assert_eq!(UNSUPPORTED_FEATURES.len(), 5);
        assert!(UNSUPPORTED_FEATURES.iter().any(|f| f.contains("stringify")));
    }

    #[test]
    fn error_handler_collects() {
        let mut handler = ErrorHandler::new("a.bsl.hh");
        assert!(!handler.has_error());
        handler.report(1, 3, "Missing matching #endif.");
        assert!(handler.has_error());
        assert_eq!(handler.err().unwrap().line, 1);
    }

    #[test]
    fn closure_adapter_round_trips_defines() {
        let mut pp = ClosurePreprocessor(
            |src: &str, defines: &mut ExternalDefines, _err: &mut ErrorHandler| {
                defines.insert("X".to_string(), "1".to_string());
                src.to_string()
            },
        );
        let mut defines = ExternalDefines::new();
        let mut err = ErrorHandler::default();
        assert_eq!(pp.preprocess("int x;", &mut defines, &mut err), "int x;");
        assert_eq!(defines.get("X").map(String::as_str), Some("1"));
    }

    #[test]
    fn comment_precondition() {
        assert!(source_has_comments("int x; // c"));
        assert!(!source_has_comments("int x;"));
    }
}
