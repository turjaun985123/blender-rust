//! OSL syntax formatter: keyword tables and line formatting.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_text/text_format_osl.cc";
pub const ORIGINAL_LINES: u32 = 399;
pub const STATUS: &str = "written";

pub const BUILTIN_FUNC: &[&str] = &[
    "break",
    "closure",
    "color",
    "continue",
    "do",
    "else",
    "emit",
    "float",
    "for",
    "if",
    "illuminance",
    "illuminate",
    "int",
    "matrix",
    "normal",
    "output",
    "point",
    "public",
    "return",
    "string",
    "struct",
    "vector",
    "void",
    "while",
];
pub const RESERVED: &[&str] = &[
    "bool",
    "case",
    "catch",
    "char",
    "const",
    "default",
    "delete",
    "double",
    "enum",
    "extern",
    "false",
    "friend",
    "goto",
    "inline",
    "long",
    "new",
    "operator",
    "private",
    "protected",
    "short",
    "signed",
    "sizeof",
    "static",
    "switch",
    "template",
    "this",
    "throw",
    "true",
    "try",
    "typedef",
    "uniform",
    "union",
    "unsigned",
    "varying",
    "virtual",
    "volatile",
];
pub const SPECIAL_VAR: &[&str] = &[
    "displacement",
    "shader",
    "surface",
    "volume",
];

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
pub const FMT_CONT_NOP: u8 = 0;
pub const FMT_CONT_QUOTESINGLE: u8 = 1 << 0;
pub const FMT_CONT_QUOTEDOUBLE: u8 = 1 << 1;
pub const FMT_CONT_COMMENT_C: u8 = 1 << 3;

/// Binary-search style literal lookup: length of the literal starting
/// `text`, requiring a non-identifier boundary after it, else -1.
pub fn literal_find(literals: &[&str], text: &str) -> i32 {
    let mut best: i32 = -1;
    for lit in literals {
        if text.starts_with(lit) {
            let boundary = text[lit.len()..].chars().next()
                .map(|c| !(c.is_alphanumeric() || c == '_')).unwrap_or(true);
            if boundary {
                best = best.max(lit.len() as i32);
            }
        }
    }
    best
}

pub fn check_sorted(literals: &[&str]) -> bool {
    literals.windows(2).all(|w| w[0] < w[1])
}

/// Preprocessor directives recognised after '#'.
pub const PREPROCESSOR: &[&str] = &[
    "define", "elif", "else", "endif", "error", "extension", "if", "ifdef",
    "ifndef", "include", "line", "pragma", "undef", "version",
];

/// Format one line. Returns (format bytes parallel to the line,
/// continuation flag for the next line). Handles line/block comments,
/// strings, numbers, directives and keyword classification, carrying
/// block-comment/string state across lines via `continuation_in`.
pub fn format_line(
    line: &str, continuation_in: u8,
    classify: &dyn Fn(&str) -> (u8, i32),
) -> (Vec<u8>, u8) {
    let bytes = line.as_bytes();
    let mut fmt = vec![FMT_TYPE_DEFAULT; bytes.len()];
    let mut cont = FMT_CONT_NOP;
    let mut i = 0usize;
    // Continuing a block comment from the previous line.
    if continuation_in & FMT_CONT_COMMENT_C != 0 {
        match line.find("*/") {
            Some(end) => {
                for slot in &mut fmt[..end + 2] { *slot = FMT_TYPE_COMMENT; }
                i = end + 2;
            }
            None => {
                for slot in &mut fmt { *slot = FMT_TYPE_COMMENT; }
                return (fmt, FMT_CONT_COMMENT_C);
            }
        }
    }
    let mut first_non_space = true;
    while i < bytes.len() {
        let ch = bytes[i] as char;
        let rest = &line[i..];
        if ch == ' ' || ch == '\t' {
            fmt[i] = FMT_TYPE_WHITESPACE;
            i += 1;
            continue;
        }
        // Comments.
        if rest.starts_with("//") {
            for slot in &mut fmt[i..] { *slot = FMT_TYPE_COMMENT; }
            break;
        }
        if rest.starts_with("/*") {
            match rest[2..].find("*/") {
                Some(end) => {
                    for slot in &mut fmt[i..i + 2 + end + 2] {
                        *slot = FMT_TYPE_COMMENT;
                    }
                    i += 2 + end + 2;
                    continue;
                }
                None => {
                    for slot in &mut fmt[i..] { *slot = FMT_TYPE_COMMENT; }
                    cont = FMT_CONT_COMMENT_C;
                    break;
                }
            }
        }
        // Preprocessor directive at line start.
        if ch == '#' && first_non_space {
            let after = rest[1..].trim_start();
            let skipped = rest.len() - after.len();
            let len = literal_find(PREPROCESSOR, after);
            let total = if len > 0 { skipped + len as usize } else { rest.len() };
            for slot in &mut fmt[i..(i + total).min(bytes.len())] {
                *slot = FMT_TYPE_DIRECTIVE;
            }
            i += total;
            first_non_space = false;
            continue;
        }
        first_non_space = false;
        // Strings / char literals.
        if ch == '"' || ch == '\'' {
            let quote = ch;
            let mut j = i + 1;
            let mut closed = false;
            while j < bytes.len() {
                if bytes[j] == b'\\' { j += 2; continue; }
                if bytes[j] as char == quote { closed = true; j += 1; break; }
                j += 1;
            }
            let end = j.min(bytes.len());
            for slot in &mut fmt[i..end] { *slot = FMT_TYPE_STRING; }
            if !closed {
                cont = if quote == '"' {
                    FMT_CONT_QUOTEDOUBLE
                } else {
                    FMT_CONT_QUOTESINGLE
                };
            }
            i = end;
            continue;
        }
        // Numbers.
        if ch.is_ascii_digit() || (ch == '.' && rest[1..].starts_with(|c: char| c.is_ascii_digit())) {
            let mut j = i;
            while j < bytes.len() {
                let c = bytes[j] as char;
                if c.is_alphanumeric() || c == '.' || c == '_' {
                    j += 1;
                } else if (c == '+' || c == '-')
                    && j > i && matches!(bytes[j - 1], b'e' | b'E' | b'p' | b'P')
                {
                    j += 1;
                } else {
                    break;
                }
            }
            for slot in &mut fmt[i..j] { *slot = FMT_TYPE_NUMERAL; }
            i = j;
            continue;
        }
        // Identifiers / keywords.
        if ch.is_alphabetic() || ch == '_' {
            let (fmt_type, len) = classify(rest);
            if len > 0 {
                let end = (i + len as usize).min(bytes.len());
                for slot in &mut fmt[i..end] { *slot = fmt_type; }
                i = end;
                continue;
            }
            let mut j = i;
            while j < bytes.len() {
                let c = bytes[j] as char;
                if c.is_alphanumeric() || c == '_' { j += 1; } else { break; }
            }
            for slot in &mut fmt[i..j] { *slot = FMT_TYPE_DEFAULT; }
            i = j;
            continue;
        }
        fmt[i] = FMT_TYPE_SYMBOL;
        i += 1;
    }
    (fmt, cont)
}

pub fn txtfmt_osl_find_builtinfunc(text: &str) -> i32 {
    literal_find(BUILTIN_FUNC, text)
}
pub fn txtfmt_osl_find_reserved(text: &str) -> i32 {
    literal_find(RESERVED, text)
}
pub fn txtfmt_osl_find_specialvar(text: &str) -> i32 {
    literal_find(SPECIAL_VAR, text)
}
pub fn txtfmt_osl_find_preprocessor(text: &str) -> i32 {
    literal_find(PREPROCESSOR, text)
}

/// Classify an identifier: special var, builtin, reserved, directive,
/// else default. Returns (format byte, matched length or -1).
pub fn txtfmt_osl_format_identifier(text: &str) -> (u8, i32) {
    let i = txtfmt_osl_find_specialvar(text);
    if i != -1 { return (FMT_TYPE_SPECIAL, i); }
    let i = txtfmt_osl_find_builtinfunc(text);
    if i != -1 { return (FMT_TYPE_KEYWORD, i); }
    let i = txtfmt_osl_find_reserved(text);
    if i != -1 { return (FMT_TYPE_RESERVED, i); }
    let i = txtfmt_osl_find_preprocessor(text);
    if i != -1 { return (FMT_TYPE_DIRECTIVE, i); }
    (FMT_TYPE_DEFAULT, -1)
}

/// Format a line with the OSL classifier.
pub fn txtfmt_osl_format_line(
    line: &str, continuation_in: u8,
) -> (Vec<u8>, u8) {
    format_line(line, continuation_in, &txtfmt_osl_format_identifier)
}

/// Registration record for the OSL formatter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextFormatType {
    pub format_identifier: &'static str,
    pub format_line: &'static str,
    pub extensions: &'static [&'static str],
    pub comment_line: &'static str,
}
pub fn ed_text_format_register_osl() -> TextFormatType {
    debug_assert!(check_sorted(BUILTIN_FUNC));
    debug_assert!(check_sorted(RESERVED));
    debug_assert!(check_sorted(SPECIAL_VAR));
    TextFormatType {
        format_identifier: "txtfmt_osl_format_identifier",
        format_line: "txtfmt_osl_format_line",
        extensions: &["osl"],
        comment_line: "//",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_sorted_and_nonempty() {
        assert!(check_sorted(BUILTIN_FUNC));
        assert!(check_sorted(RESERVED));
        assert!(check_sorted(SPECIAL_VAR));
        assert!(!BUILTIN_FUNC.is_empty());
    }
    #[test]
    fn identifier_classification() {
        let first_builtin = BUILTIN_FUNC[0];
        let (fmt, len) = txtfmt_osl_format_identifier(first_builtin);
        assert_eq!(len as usize, first_builtin.len());
        assert!(fmt == FMT_TYPE_KEYWORD || fmt == FMT_TYPE_SPECIAL);
        assert_eq!(txtfmt_osl_format_identifier("my_variable_xyz").1, -1);
    }
    #[test]
    fn line_formatting() {
        let (fmt, cont) = txtfmt_osl_format_line("float x = 1.5; // note", 0);
        assert_eq!(cont, FMT_CONT_NOP);
        assert_eq!(fmt[0], FMT_TYPE_KEYWORD);
        let comment_at = "float x = 1.5; ".len();
        assert_eq!(fmt[comment_at], FMT_TYPE_COMMENT);
        let (fmt2, cont2) = txtfmt_osl_format_line("/* open", 0);
        assert_eq!(cont2, FMT_CONT_COMMENT_C);
        assert!(fmt2.iter().all(|f| *f == FMT_TYPE_COMMENT));
        let (_, cont3) = txtfmt_osl_format_line("still comment */ x", cont2);
        assert_eq!(cont3, FMT_CONT_NOP);
        let (fmt4, _) = txtfmt_osl_format_line("#version 330", 0);
        assert_eq!(fmt4[0], FMT_TYPE_DIRECTIVE);
        assert_eq!(ed_text_format_register_osl().extensions, &["osl"]);
    }
}
