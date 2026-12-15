//! Rust mirror of `source/blender/gpu/opengl/gl_shader_log.cc`.
//! `GLLogParser::parse_line`: severity prefixes, `line:col` (and Mesa
//! 3-number / Nvidia / ATI source:row) cursor extraction, filename
//! resolution from `#line` markers in the combined source.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_shader_log.cc";
pub const ORIGINAL_LINES: u32 = 95;
pub const STATUS: &str =
    "written-partial: base GPULogParser helpers (skip_severity/line_start_get/filename_get) reimplemented as stand-ins; platform match supplied by caller";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Severity { #[default] Unknown, Error, Warning, Note }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogCursor {
    pub source: i32,
    pub row: i32,
    pub column: i32,
    pub file_name_and_error_line: String,
}
impl Default for LogCursor {
    fn default() -> Self {
        Self { source: -1, row: -1, column: -1, file_name_and_error_line: String::new() }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LogItem {
    pub severity: Severity,
    pub cursor: LogCursor,
}

/// Driver family whose `source:row` convention applies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Platform { #[default] Generic, NvidiaOfficial, AtiUnixOfficial }

fn skip_separators<'a>(mut s: &'a str, seps: &str) -> &'a str {
    while let Some(c) = s.chars().next() {
        if seps.contains(c) { s = &s[c.len_utf8()..]; } else { break; }
    }
    s
}
fn at_number(s: &str) -> bool { s.chars().next().is_some_and(|c| c.is_ascii_digit()) }
fn at_any(s: &str, chars: &str) -> bool {
    s.chars().next().is_some_and(|c| chars.contains(c))
}
fn parse_number(s: &str) -> (i32, &str) {
    let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    (s[..end].parse().unwrap_or(0), &s[end..])
}
/// Base-class `skip_severity` stand-in: match a leading keyword
/// (case as given), set severity, return the remainder.
fn skip_severity<'a>(s: &'a str, item: &mut LogItem,
                     error: &str, warning: &str, note: &str) -> &'a str {
    for (kw, sev) in [(error, Severity::Error), (warning, Severity::Warning),
                      (note, Severity::Note)] {
        if let Some(rest) = s.strip_prefix(kw) {
            item.severity = sev;
            return rest;
        }
    }
    s
}

/// Byte offset of the start of 1-based `row` in `source`, or `None`.
fn line_start_get(source: &str, row: i32) -> Option<usize> {
    if row <= 0 { return None; }
    let mut start = 0;
    for _ in 1..row {
        start = source[start..].find('\n').map(|i| start + i + 1)?;
    }
    Some(start)
}
/// Resolve `(filename, line)` for a source offset by scanning backwards
/// for the nearest `#line <n> "<file>"` directive (stand-in for the
/// base parser's filename tracking).
fn filename_and_line_get(source: &str, offset: usize) -> (String, usize) {
    let upto = &source[..offset.min(source.len())];
    let mut file = String::new();
    let mut base_line: i64 = 1;
    let mut lines_since = 0i64;
    for line in upto.lines() {
        lines_since += 1;
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("#line ") {
            let mut parts = rest.splitn(2, ' ');
            if let Some(n) = parts.next().and_then(|n| n.parse::<i64>().ok()) {
                base_line = n;
                lines_since = 0;
                if let Some(f) = parts.next() {
                    file = f.trim().trim_matches('"').to_string();
                }
            }
        }
    }
    (file, (base_line + lines_since).max(0) as usize)
}

/// `GLLogParser`.
#[derive(Clone, Copy, Debug, Default)]
pub struct GlLogParser {
    pub platform: Platform,
}
impl GlLogParser {
    pub fn skip_severity_prefix<'a>(&self, line: &'a str, item: &mut LogItem) -> &'a str {
        skip_severity(line, item, "ERROR", "WARNING", "NOTE")
    }
    pub fn skip_severity_keyword<'a>(&self, line: &'a str, item: &mut LogItem) -> &'a str {
        skip_severity(line, item, "error", "warning", "note")
    }

    /// `parse_line`: fills `item`, returns the message remainder.
    pub fn parse_line<'a>(&self, source_combined: &str, log_line: &'a str,
                          item: &mut LogItem) -> &'a str {
        let mut line = self.skip_severity_prefix(log_line, item);
        line = skip_separators(line, "(: ");

        if at_number(line) {
            let (row, rest) = parse_number(line);
            item.cursor.row = row;
            if at_any(rest, "(:") && at_number(&rest[1..]) {
                let (col, rest2) = parse_number(&rest[1..]);
                item.cursor.column = col;
                line = rest2;
            } else {
                line = rest;
            }
            // Possible third number (Mesa): source:row:col.
            if at_any(line, "(:") && at_number(&line[1..]) {
                let (col, rest) = parse_number(&line[1..]);
                item.cursor.source = item.cursor.row;
                item.cursor.row = item.cursor.column;
                item.cursor.column = col;
                line = rest;
            }
        }

        if item.cursor.row != -1 && item.cursor.column != -1
            && matches!(self.platform, Platform::NvidiaOfficial | Platform::AtiUnixOfficial) {
            // source:row convention.
            item.cursor.source = item.cursor.row;
            item.cursor.row = item.cursor.column;
            item.cursor.column = -1;
        }

        if item.cursor.row != -1 {
            if let Some(start) = line_start_get(source_combined, item.cursor.row) {
                let (filename, line_number) = filename_and_line_get(source_combined, start);
                item.cursor.file_name_and_error_line =
                    format!("{filename}:{line_number}");
                if item.cursor.column != -1 {
                    item.cursor.file_name_and_error_line +=
                        &format!(":{}", item.cursor.column + 1);
                }
            }
        }

        line = skip_separators(line, ":) ");
        line = self.skip_severity_keyword(line, item);
        skip_separators(line, ":) ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SRC: &str = "#line 10 \"shader.glsl\"\nvoid main() {}\nbroken();\n";
    #[test]
    fn generic_line_col() {
        let parser = GlLogParser::default();
        let mut item = LogItem::default();
        let msg = parser.parse_line(SRC, "ERROR: 3:5: error: undeclared", &mut item);
        assert_eq!(item.severity, Severity::Error);
        assert_eq!((item.cursor.row, item.cursor.column), (3, 5));
        assert_eq!(msg, "undeclared");
        assert!(item.cursor.file_name_and_error_line.starts_with("shader.glsl:"));
        assert!(item.cursor.file_name_and_error_line.ends_with(":6"));
    }
    #[test]
    fn nvidia_source_row() {
        let parser = GlLogParser { platform: Platform::NvidiaOfficial };
        let mut item = LogItem::default();
        let msg = parser.parse_line(SRC, "0(12) : error C1008: undefined", &mut item);
        assert_eq!((item.cursor.source, item.cursor.row, item.cursor.column), (0, 12, -1));
        assert_eq!(msg, "C1008: undefined");
    }
    #[test]
    fn mesa_three_numbers_and_no_numbers() {
        let parser = GlLogParser::default();
        let mut item = LogItem::default();
        parser.parse_line(SRC, "WARNING: 1:2:3: warning: x", &mut item);
        assert_eq!((item.cursor.source, item.cursor.row, item.cursor.column), (1, 2, 3));
        let mut item = LogItem::default();
        let msg = parser.parse_line(SRC, "NOTE: something", &mut item);
        assert_eq!(item.severity, Severity::Note);
        assert_eq!(msg, "something");
        assert_eq!(item.cursor.row, -1);
    }
}
