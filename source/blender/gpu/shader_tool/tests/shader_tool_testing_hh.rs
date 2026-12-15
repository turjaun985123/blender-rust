//! Rust mirror of upstream Blender file
//! `source/blender/gpu/shader_tool/tests/shader_tool_testing.hh`.
//!
//! Self-contained; not module-wired. Written, not run (write-only
//! program). The trimming logic is mirrored exactly; the actual
//! source processor is injected as a closure because the processor
//! itself lives in a sibling file outside this batch.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/tests/shader_tool_testing.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 64;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: Result/Language and test-string trimming mirrored; SourceProcessor injected as closure, metadata is a stand-in record";

/// Shader language selector, mirroring the upstream enum values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Unknown = 0,
    Cpp,
    Msl,
    Glsl,
    Bsl,
    Info,
    BlenderGlsl,
    Il,
}

impl Default for Language {
    fn default() -> Self {
        Language::BlenderGlsl
    }
}

/// Stand-in for parsed source metadata.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SourceMetadata {
    pub filename: String,
    pub language: Language,
}

/// Outcome of processing one test string.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Result {
    /// Resulting intermediate-language source.
    pub source: String,
    /// Parsed metadata.
    pub metadata: SourceMetadata,
    /// Error message, or empty string.
    pub error: String,
}

/// Raw processor output before test trimming: (source, metadata, error).
pub type ConvertOutput = (String, SourceMetadata, Option<String>);

/// Process a test string through `convert`, then strip the leading
/// line directive (and, for BSL, the language define and the trailing
/// undef) exactly like the upstream helper.
pub fn process_test_string_with<F>(input: &str, language: Language, convert: F) -> Result
where
    F: FnOnce(&str, &str, Language) -> ConvertOutput,
{
    let (result, metadata, error) = convert(input, "test.bsl", language);
    let mut start = result.find('\n').map(|i| i + 1).unwrap_or(result.len());
    let mut end = result.len();
    if language == Language::Bsl {
        // Skip the BSL_530 define line.
        start = result[start..]
            .find('\n')
            .map(|i| start + i + 1)
            .unwrap_or(result.len());
        end = result.rfind("#undef BSL_530").unwrap_or(result.len());
        if end < start {
            end = start;
        }
    }
    let mut trimmed = result[start..end].to_string();
    if language == Language::Bsl && trimmed.len() > 2 {
        // Avoid depending on trailing whitespace in expectations.
        if trimmed.ends_with("\n\n") {
            trimmed.truncate(trimmed.len() - 1);
        }
        if trimmed.ends_with('\n') && !input.ends_with('\n') {
            trimmed.truncate(trimmed.len() - 1);
        }
    }
    Result {
        source: trimmed,
        metadata,
        error: error.unwrap_or_default(),
    }
}

/// Identity-processor form, useful for exercising the trimming alone:
/// prepends a fake line directive (plus BSL define/undef) and runs the
/// same trimming path.
pub fn process_test_string(input: &str, language: Language) -> Result {
    process_test_string_with(input, language, |src, filename, lang| {
        let mut out = String::from("#line 1\n");
        if lang == Language::Bsl {
            out += "#define BSL_530\n";
        }
        out += src;
        if lang == Language::Bsl {
            out += "#undef BSL_530";
        }
        (
            out,
            SourceMetadata { filename: filename.to_string(), language: lang },
            None,
        )
    })
}

/// Process a test string inside a wrapper function, then unwrap it.
pub fn process_test_local_with<F>(input: &str, language: Language, convert: F) -> Result
where
    F: FnOnce(&str, &str, Language) -> ConvertOutput,
{
    let prefix = "void wrapper_func() {";
    let suffix = "\n}";
    let wrapped = format!("{prefix}{input}{suffix}");
    let mut result = process_test_string_with(&wrapped, language, convert);
    let body = result.source.clone();
    if body.len() >= prefix.len() + suffix.len() {
        result.source = body[prefix.len()..body.len() - suffix.len()].to_string();
    }
    if result.source.starts_with("\n\n") {
        // Compatibility with results recorded before the refactor.
        result.source.remove(0);
    }
    result
}

/// Identity-processor form of [`process_test_local_with`].
pub fn process_test_local(input: &str, language: Language) -> Result {
    process_test_local_with(input, language, |src, filename, lang| {
        let mut out = String::from("#line 1\n");
        if lang == Language::Bsl {
            out += "#define BSL_530\n";
        }
        out += src;
        if lang == Language::Bsl {
            out += "#undef BSL_530";
        }
        (
            out,
            SourceMetadata { filename: filename.to_string(), language: lang },
            None,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_line_directive() {
        let result = process_test_string("float a;", Language::BlenderGlsl);
        assert_eq!(result.source, "float a;");
        assert_eq!(result.error, "");
    }

    #[test]
    fn strips_bsl_wrapper() {
        let result = process_test_string("float a;", Language::Bsl);
        assert_eq!(result.source, "float a;");
    }

    #[test]
    fn local_unwraps() {
        let result = process_test_local("float a;", Language::BlenderGlsl);
        assert_eq!(result.source, "float a;");
    }

    #[test]
    fn error_passes_through() {
        let result = process_test_string_with("x", Language::Glsl, |_, _, lang| {
            (
                "#line 1\nx".to_string(),
                SourceMetadata { filename: "test.bsl".into(), language: lang },
                Some("boom".to_string()),
            )
        });
        assert_eq!(result.error, "boom");
    }
}
