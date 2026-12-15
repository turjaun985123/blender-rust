//! Text syntax-format types and constants.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_text/text_format.hh";
pub const ORIGINAL_LINES: u32 = 150;
pub const STATUS: &str = "written";

/// Continuation flags stored after a format string terminator.
pub const FMT_CONT_NOP: u8 = 0;
pub const FMT_CONT_QUOTESINGLE: u8 = 1 << 0;
pub const FMT_CONT_QUOTEDOUBLE: u8 = 1 << 1;
pub const FMT_CONT_TRIPLE: u8 = 1 << 2;
pub const FMT_CONT_QUOTESINGLE_TRIPLE: u8 = FMT_CONT_TRIPLE | FMT_CONT_QUOTESINGLE;
pub const FMT_CONT_QUOTEDOUBLE_TRIPLE: u8 = FMT_CONT_TRIPLE | FMT_CONT_QUOTEDOUBLE;
pub const FMT_CONT_COMMENT_C: u8 = 1 << 3;
pub const FMT_CONT_ALL: u8 =
    FMT_CONT_QUOTESINGLE | FMT_CONT_QUOTEDOUBLE | FMT_CONT_TRIPLE | FMT_CONT_COMMENT_C;

/// Format type bytes.
pub const FMT_TYPE_WHITESPACE: u8 = b'_';
pub const FMT_TYPE_COMMENT: u8 = b'#';
pub const FMT_TYPE_SYMBOL: u8 = b'!';
pub const FMT_TYPE_NUMERAL: u8 = b'n';
pub const FMT_TYPE_STRING: u8 = b'l';
pub const FMT_TYPE_DIRECTIVE: u8 = b'd';
pub const FMT_TYPE_SPECIAL: u8 = b'v';
pub const FMT_TYPE_RESERVED: u8 = b'r';
pub const FMT_TYPE_KEYWORD: u8 = b'b';
pub const FMT_TYPE_DEFAULT: u8 = b'q';

/// Flattened line: tabs expanded to spaces, with a per-byte map back to
/// original column positions (accum).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlattenString {
    pub buf: String,
    pub accum: Vec<i32>,
    pub pos: usize,
}
impl FlattenString {
    pub fn len(&self) -> usize { self.buf.len() }
    pub fn is_empty(&self) -> bool { self.buf.is_empty() }
}

/// A text line with its format bytes and continuation flag.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextLine {
    pub line: String,
    pub format: Vec<u8>,
    pub continuation: u8,
}

/// Formatter registration record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextFormatType {
    pub format_identifier: &'static str,
    pub format_line: &'static str,
    pub extensions: &'static [&'static str],
    pub comment_line: &'static str,
}

/// Registered formatters (registration entry points in the original).
pub const FORMATTERS: &[TextFormatType] = &[
    TextFormatType {
        format_identifier: "txtfmt_py_format_identifier",
        format_line: "txtfmt_py_format_line",
        extensions: &["py"], comment_line: "#",
    },
    TextFormatType {
        format_identifier: "txtfmt_glsl_format_identifier",
        format_line: "txtfmt_glsl_format_line",
        extensions: &["glsl"], comment_line: "//",
    },
    TextFormatType {
        format_identifier: "txtfmt_osl_format_identifier",
        format_line: "txtfmt_osl_format_line",
        extensions: &["osl"], comment_line: "//",
    },
    TextFormatType {
        format_identifier: "txtfmt_pov_format_identifier",
        format_line: "txtfmt_pov_format_line",
        extensions: &["pov"], comment_line: "//",
    },
    TextFormatType {
        format_identifier: "txtfmt_pov_ini_format_identifier",
        format_line: "txtfmt_pov_ini_format_line",
        extensions: &["ini"], comment_line: ";",
    },
];

/// Look up a formatter by file extension (without dot, case-insensitive).
pub fn formatter_for_extension(ext: &str) -> Option<&'static TextFormatType> {
    let lower = ext.to_ascii_lowercase();
    FORMATTERS.iter().find(|f| f.extensions.contains(&lower.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constants() {
        assert_eq!(FMT_CONT_QUOTEDOUBLE_TRIPLE, 0b110);
        assert_eq!(FMT_TYPE_KEYWORD, b'b');
        assert_eq!(formatter_for_extension("GLSL").unwrap().comment_line, "//");
        assert_eq!(formatter_for_extension("py").unwrap().comment_line, "#");
        assert!(formatter_for_extension("rs").is_none());
    }
}
