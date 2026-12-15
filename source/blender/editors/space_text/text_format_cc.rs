//! Syntax format registry, flatten-string and literal lookup helpers.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_text/text_format.cc";
pub const ORIGINAL_LINES: u32 = 273;
pub const STATUS: &str = "written-partial: global formatter list replaced by an owned registry value";

pub const FMT_TYPE_DEFAULT: u8 = b'q';

/// Flattened line with tab expansion and column accumulation map.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlattenString {
    pub buf: String,
    pub accum: Vec<i32>,
}
impl FlattenString {
    pub fn len(&self) -> usize { self.buf.len() }
    pub fn is_empty(&self) -> bool { self.buf.is_empty() }
}

/// Expand tabs to spaces (tab width from the space settings). The accum
/// map records, for each output byte, how many extra columns tab
/// expansion inserted before it.
pub fn flatten_string(input: &str, tab_width: usize) -> FlattenString {
    let tab_width = tab_width.max(1);
    let mut buf = String::new();
    let mut accum = Vec::new();
    let mut col = 0usize;
    let mut extra = 0i32;
    for ch in input.chars() {
        if ch == '\t' {
            let spaces = tab_width - (col % tab_width);
            for _ in 0..spaces {
                buf.push(' ');
                accum.push(extra);
            }
            extra += spaces as i32 - 1;
            col += spaces;
        } else {
            let start = buf.len();
            buf.push(ch);
            for _ in start..buf.len() {
                accum.push(extra);
            }
            col += 1;
        }
    }
    FlattenString { buf, accum }
}
pub fn flatten_string_free(fs: FlattenString) { drop(fs); }
/// Length of a substring starting at byte offset in the flattened buffer.
pub fn flatten_string_strlen(fs: &FlattenString, start: usize) -> usize {
    fs.buf.len().saturating_sub(start)
}

/// Ensure a line format buffer can hold `len` bytes plus terminator and
/// continuation byte; returns the new capacity.
pub fn text_check_format_len(format: &mut Vec<u8>, len: usize) -> usize {
    let needed = len + 2;
    if format.len() < needed {
        format.resize(needed, FMT_TYPE_DEFAULT);
    }
    format.len()
}

/// Fill `len` format bytes with a type, advancing both cursors.
/// Returns (new_text_pos, new_format_pos).
pub fn text_format_fill(
    text: &str, text_pos: usize, format: &mut [u8], format_pos: usize,
    fmt_type: u8, len: usize,
) -> (usize, usize) {
    let mut tp = text_pos;
    let mut fp = format_pos;
    let mut remaining = len;
    while remaining > 0 && tp < text.len() && fp < format.len() {
        let ch_len = text[tp..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        for _ in 0..ch_len {
            if fp < format.len() {
                format[fp] = fmt_type;
                fp += 1;
            }
        }
        tp += ch_len;
        remaining -= 1;
    }
    (tp, fp)
}
/// ASCII fast path of text_format_fill.
pub fn text_format_fill_ascii(
    text_pos: usize, format: &mut [u8], format_pos: usize, fmt_type: u8, len: usize,
) -> (usize, usize) {
    let end = (format_pos + len).min(format.len());
    for slot in &mut format[format_pos.min(end)..end] {
        *slot = fmt_type;
    }
    (text_pos + len, format_pos + len)
}

/// Formatter registration record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextFormatType {
    pub extensions: Vec<String>,
    pub comment_line: String,
    pub format_identifier: &'static str,
    pub format_line: &'static str,
}

/// Registry of syntax formatters (the original keeps a global list;
/// the default entry matches any text).
#[derive(Clone, Debug, Default)]
pub struct FormatRegistry {
    pub formatters: Vec<TextFormatType>,
}
impl FormatRegistry {
    pub fn new() -> Self {
        let mut reg = Self::default();
        reg.register(TextFormatType {
            extensions: vec!["default".into()],
            comment_line: String::new(),
            format_identifier: "default",
            format_line: "default",
        });
        reg
    }
    pub fn register(&mut self, formatter: TextFormatType) {
        self.formatters.push(formatter);
    }
    /// Formatter for a file name, by extension; falls back to default.
    pub fn get_for_filename(&self, filename: &str) -> Option<&TextFormatType> {
        let ext = filename.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        self.formatters.iter()
            .find(|f| f.extensions.iter().any(|e| e == &ext))
            .or_else(|| self.formatters.first())
    }
    pub fn comment_line_prefix(&self, filename: &str) -> &str {
        self.get_for_filename(filename)
            .map(|f| f.comment_line.as_str()).unwrap_or("")
    }
    pub fn is_syntax_highlight_supported(&self, filename: &str) -> bool {
        let ext = filename.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        self.formatters.iter().skip(1)
            .any(|f| f.extensions.iter().any(|e| e == &ext))
    }
}

/// Binary-search a sorted literal table for a literal starting `text`.
/// Returns the literal length, or 0 when no literal matches. A match
/// must not be followed by an identifier character.
pub fn text_format_string_literal_find(literals: &[&str], text: &str) -> usize {
    // Find candidate range by first byte via binary search on the table.
    let mut lo = 0usize;
    let mut hi = literals.len();
    while lo < hi {
        let mid = (lo + hi) / 2;
        if literals[mid] < text {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    // Check the few entries around the insertion point (prefix matches
    // sort just before the text itself).
    let start = lo.saturating_sub(2);
    let end = (lo + 2).min(literals.len());
    let mut best = 0usize;
    for lit in &literals[start..end] {
        if text.starts_with(lit) {
            let after = text[lit.len()..].chars().next();
            let boundary = after.map(|c| !(c.is_alphanumeric() || c == '_'))
                .unwrap_or(true);
            if boundary {
                best = best.max(lit.len());
            }
        }
    }
    best
}

/// Debug check: literal tables must be sorted for binary search.
pub fn text_format_string_literals_check_sorted_array(literals: &[&str]) -> bool {
    literals.windows(2).all(|w| w[0] < w[1])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flatten_expands_tabs() {
        let fs = flatten_string("a\tb", 4);
        assert_eq!(fs.buf, "a   b");
        assert_eq!(flatten_string_strlen(&fs, 1), 4);
        let plain = flatten_string("abc", 4);
        assert_eq!(plain.buf, "abc");
        assert_eq!(plain.accum, vec![0, 0, 0]);
    }
    #[test]
    fn format_fill_and_len() {
        let mut fmt = vec![b'q'; 4];
        assert!(text_check_format_len(&mut fmt, 10) >= 12);
        let (tp, fp) = text_format_fill("hello", 0, &mut fmt, 0, b'b', 3);
        assert_eq!((tp, fp), (3, 3));
        assert_eq!(&fmt[..3], b"bbb");
        let (tp2, fp2) = text_format_fill_ascii(3, &mut fmt, 3, b'n', 2);
        assert_eq!((tp2, fp2), (5, 5));
    }
    #[test]
    fn registry_lookup() {
        let mut reg = FormatRegistry::new();
        reg.register(TextFormatType {
            extensions: vec!["glsl".into()], comment_line: "//".into(),
            format_identifier: "glsl_id", format_line: "glsl_line",
        });
        assert_eq!(reg.comment_line_prefix("shader.glsl"), "//");
        assert!(reg.is_syntax_highlight_supported("shader.glsl"));
        assert!(!reg.is_syntax_highlight_supported("notes.unknownext"));
    }
    #[test]
    fn literal_find() {
        let lits = ["break", "case", "continue", "default", "do", "else"];
        assert!(text_format_string_literals_check_sorted_array(&lits));
        assert_eq!(text_format_string_literal_find(&lits, "break;"), 5);
        assert_eq!(text_format_string_literal_find(&lits, "breaker"), 0);
        assert_eq!(text_format_string_literal_find(&lits, "xyz"), 0);
    }
}
