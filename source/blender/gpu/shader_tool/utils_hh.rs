//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/utils.hh`.
//!
//! Lite duplicates of general utility types, kept dependency-free on
//! purpose. Self-contained; not module-wired. Written, not run
//! (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/utils.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 140;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: ErrorHandler/IndexRange/MutableSpan/pad and line helpers mirrored; Token type is a local stand-in (full token lives in token_hh)";

/// Minimal token stand-in carrying just what error reporting needs:
/// position inside a source string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenRef<'a> {
    pub source: &'a str,
    pub start: usize,
    pub len: usize,
    pub valid: bool,
}

impl<'a> TokenRef<'a> {
    pub fn new(source: &'a str, start: usize, len: usize) -> Self {
        Self { source, start, len, valid: true }
    }
    pub fn invalid(source: &'a str) -> Self {
        Self { source, start: 0, len: 0, valid: false }
    }
    pub fn is_valid(&self) -> bool {
        self.valid
    }
    pub fn str(&self) -> &'a str {
        if !self.valid {
            return "";
        }
        let end = (self.start + self.len).min(self.source.len());
        &self.source[self.start.min(end)..end]
    }
    pub fn line_number(&self) -> usize {
        if !self.valid {
            0
        } else {
            line_number(self.source, self.start + self.len.saturating_sub(1))
        }
    }
    pub fn char_number(&self) -> usize {
        if !self.valid {
            0
        } else {
            char_number(self.source, self.start)
        }
    }
    pub fn filename(&self) -> String {
        if !self.valid {
            String::new()
        } else {
            filename(self.source, self.start)
        }
    }
    pub fn line_str(&self) -> String {
        line_str(self.source, self.start)
    }
}

/// Collects the first reported error only, like the original.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ErrorHandler {
    pub default_filename: String,
    pub err: Option<Error>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// Only the message passed to the report function.
    pub message: String,
    /// Filename, token location, source line and cursor.
    pub full_report: String,
}

impl ErrorHandler {
    pub fn new(default_filename: impl Into<String>) -> Self {
        Self { default_filename: default_filename.into(), err: None }
    }

    pub fn report(&mut self, tok: TokenRef<'_>, message: &str) {
        if self.err.is_some() {
            return;
        }
        let token_filename = tok.filename();
        let mut full_report = if token_filename.is_empty() {
            self.default_filename.clone()
        } else {
            token_filename
        };
        full_report += &format!(":{}:{}: {}", tok.line_number(), tok.char_number() + 1, message);
        if tok.is_valid() {
            full_report += "\n";
            full_report += &tok.line_str();
            full_report += "\n";
            if !tok.str().is_empty() {
                full_report += &" ".repeat(tok.char_number());
                full_report += "^";
                full_report += &"~".repeat(tok.str().len() - 1);
            }
        }
        self.err = Some(Error { message: message.to_string(), full_report });
    }

    pub fn report_at(&mut self, row: i32, column: i32, line: &str, message: &str) {
        if self.err.is_some() {
            return;
        }
        let mut full_report =
            format!("{}:{}:{}: {}", self.default_filename, row, column + 1, message);
        full_report += "\n";
        full_report += line;
        full_report += "\n";
        full_report += &" ".repeat(column.max(0) as usize);
        full_report += "^";
        self.err = Some(Error { message: message.to_string(), full_report });
    }

    /// Report a series of errors/notes but consider it as a single error.
    pub fn report_many(&mut self, reports: &[(TokenRef<'_>, String)]) {
        if self.err.is_some() || reports.is_empty() {
            return;
        }
        let message = reports[0].1.clone();
        let mut full_report = String::new();
        for (tok, msg) in reports {
            self.report(*tok, msg);
            if let Some(err) = self.err.take() {
                full_report += "\n";
                full_report += &err.full_report;
            }
        }
        self.err = Some(Error { message, full_report });
    }

    pub fn reset(&mut self) {
        self.err = None;
    }

    pub fn has_error(&self) -> bool {
        self.err.is_some()
    }
}

/// Poor man's index range: start plus size.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IndexRange {
    pub start: i64,
    pub size: i64,
}

impl IndexRange {
    pub fn new(start: i64, size: i64) -> Self {
        Self { start, size }
    }

    pub fn overlaps(&self, other: IndexRange) -> bool {
        if self.start == other.start && self.size == other.size {
            return true;
        }
        ((self.start < other.start) && (other.start < (self.start + self.size)))
            || ((other.start < self.start) && (self.start < (other.start + other.size)))
    }

    pub fn last(&self) -> i64 {
        self.start + self.size - 1
    }

    pub fn is_empty(&self) -> bool {
        self.size <= 0
    }

    pub fn contains(&self, index: i64) -> bool {
        index >= self.start && index < self.start + self.size
    }
}

/// Poor man's mutable span over a borrowed slice.
#[derive(Debug, PartialEq, Eq)]
pub struct MutableSpan<'a, T> {
    data: &'a mut [T],
}

impl<'a, T> MutableSpan<'a, T> {
    pub fn new(data: &'a mut [T]) -> Self {
        Self { data }
    }

    pub fn size(&self) -> u64 {
        self.data.len() as u64
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn data(&mut self) -> &mut [T] {
        self.data
    }

    pub fn as_slice(&self) -> &[T] {
        self.data
    }
}

impl<T: Clone> MutableSpan<'_, T> {
    pub fn back(&self) -> T {
        self.data[self.data.len() - 1].clone()
    }
}

impl<T> std::ops::Index<i64> for MutableSpan<'_, T> {
    type Output = T;
    fn index(&self, index: i64) -> &T {
        &self.data[index as usize]
    }
}

impl<T> std::ops::IndexMut<i64> for MutableSpan<'_, T> {
    fn index_mut(&mut self, index: i64) -> &mut T {
        &mut self.data[index as usize]
    }
}

impl<'a, T> MutableSpan<'a, T> {
    /// Set span size to a smaller size. The original invokes undefined
    /// behavior for a negative or oversized `new_size`; here it panics
    /// instead, keeping the mirror safe.
    pub fn shrink(&mut self, new_size: i64) {
        assert!(new_size >= 0 && (new_size as usize) <= self.data.len());
        let data = std::mem::replace(&mut self.data, &mut []);
        self.data = &mut data[..new_size as usize];
    }
}

/// Line number at byte position `pos`, honoring `#line` directives.
pub fn line_number(s: &str, pos: usize) -> usize {
    let directive = "#line ";
    let sub = &s[..pos.min(s.len())];
    let mut line_count: i64 = 1;
    let mut rest = sub;
    if let Some(idx) = sub.rfind(directive) {
        rest = &sub[idx + directive.len()..];
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(n) = digits.parse::<i64>() {
            line_count = n - 1;
        }
    }
    (line_count + rest.matches('\n').count() as i64).max(0) as usize
}

/// Offset of `pos` from the start of its line.
pub fn char_number(s: &str, pos: usize) -> usize {
    let sub = &s[..pos.min(s.len())];
    match sub.rfind('\n') {
        None => sub.len(),
        Some(idx) => sub.len() - idx - 1,
    }
}

/// Filename from the nearest preceding `#line N "file"` directive,
/// searching further up past directives without a filename.
pub fn filename(s: &str, pos: usize) -> String {
    let directive = "#line ";
    let mut sub = &s[..pos.min(s.len())];
    while !sub.is_empty() {
        let Some(idx) = sub.rfind(directive) else { break };
        let line_end = sub[idx..].find('\n').map(|e| idx + e).unwrap_or(sub.len());
        let directive_line = &sub[idx..line_end];
        if let Some(first) = directive_line.find('"') {
            if let Some(second_rel) = directive_line[first + 1..].find('"') {
                return directive_line[first + 1..first + 1 + second_rel].to_string();
            }
        }
        if idx == 0 {
            break;
        }
        sub = &sub[..idx];
    }
    String::new()
}

/// The whole line containing byte position `pos`.
pub fn line_str(s: &str, pos: usize) -> String {
    let pos = pos.min(s.len());
    let start = s[..pos].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let end = s[pos..].find('\n').map(|i| pos + i).unwrap_or(s.len());
    s[start..end].to_string()
}

/// Size padded up to the given alignment.
pub fn pad(size: i32, align: i32) -> i32 {
    ((size + align - 1) / align) * align
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_range_basics() {
        let r = IndexRange::new(2, 3);
        assert_eq!(r.last(), 4);
        assert!(r.overlaps(IndexRange::new(4, 2)));
        assert!(!r.overlaps(IndexRange::new(5, 2)));
        assert!(r.contains(4) && !r.contains(5));
    }

    #[test]
    fn span_shrink_and_index() {
        let mut v = [1, 2, 3, 4];
        let mut span = MutableSpan::new(&mut v);
        assert_eq!(span[2], 3);
        span[0] = 9;
        span.shrink(2);
        assert_eq!(span.size(), 2);
        assert_eq!(span.back(), 2);
    }

    #[test]
    fn line_helpers_honor_directives() {
        let s = "#line 100 \"foo.bsl\"\nabc\ndef";
        let pos = s.find("def").unwrap();
        assert_eq!(line_number(s, pos), 101);
        assert_eq!(filename(s, pos), "foo.bsl");
        assert_eq!(char_number(s, pos), 0);
        assert_eq!(line_str(s, pos), "def");
        assert_eq!(line_number("a\nb", 2), 2);
    }

    #[test]
    fn error_handler_keeps_first() {
        let src = "float x;";
        let mut handler = ErrorHandler::new("test.bsl");
        handler.report(TokenRef::new(src, 6, 1), "bad");
        handler.report(TokenRef::new(src, 0, 5), "second");
        let err = handler.err.as_ref().unwrap();
        assert_eq!(err.message, "bad");
        assert!(err.full_report.contains("test.bsl:1:7: bad"));
        handler.reset();
        assert!(!handler.has_error());
    }

    #[test]
    fn pad_aligns() {
        assert_eq!(pad(13, 16), 16);
        assert_eq!(pad(16, 16), 16);
        assert_eq!(pad(0, 4), 0);
    }
}
