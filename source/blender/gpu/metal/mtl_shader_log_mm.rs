//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_shader_log.mm` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_shader_log.mm";
pub const ORIGINAL_LINES: u32 = 98;
pub const STATUS: &str = "written";

//! Parsing of Metal shader compiler diagnostics. Each line is consumed
//! left to right: source name, line/column numbers, severity keyword,
//! then the message. Returns the unconsumed remainder offset so callers
//! can iterate a whole log buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuLogSeverity { Note, Warning, Error }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GpuLogItem { pub line: i32, pub column: i32,
    pub severity: Option<GpuLogSeverity>, pub message: String }

#[derive(Clone, Debug, Default)]
pub struct MtlLogParser { pub wrapper_error: bool, pub parsed_error: bool }
impl MtlLogParser {
    pub fn new() -> Self { Self::default() }
    /// Skip a `name:` prefix (a file path with no spaces before the colon).
    pub fn skip_name<'a>(&self, line: &'a str) -> &'a str {
        match line.find(':') {
            Some(i) if !line[..i].contains(char::is_whitespace) => &line[i + 1..],
            _ => line,
        }
    }
    /// Consume `error:` / `warning:` / `note:` (also `fatal error:`),
    /// recording severity; unrecognised text is left untouched.
    pub fn skip_severity_keyword<'a>(&mut self, line: &'a str, item: &mut GpuLogItem)
        -> &'a str {
        let trimmed = line.trim_start();
        for (kw, sev) in [("fatal error:", GpuLogSeverity::Error),
                          ("error:", GpuLogSeverity::Error),
                          ("warning:", GpuLogSeverity::Warning),
                          ("note:", GpuLogSeverity::Note)] {
            if let Some(rest) = trimmed.strip_prefix(kw) {
                item.severity = Some(sev);
                if sev == GpuLogSeverity::Error { self.parsed_error = true; }
                return rest.trim_start();
            }
        }
        line
    }
    pub fn skip_line<'a>(&self, cursor: &'a str) -> &'a str {
        match cursor.find('\n') { Some(i) => &cursor[i + 1..], None => "" }
    }
    fn take_number(s: &str) -> (Option<i32>, &str) {
        let s = s.trim_start();
        let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
        if end == 0 { return (None, s); }
        (s[..end].parse().ok(), s[end..].strip_prefix(':').unwrap_or(&s[end..]))
    }
    /// Parse one log line into `item`; returns the remainder of the log.
    /// Lines that do not look like diagnostics yield a default item with
    /// the whole line as message.
    pub fn parse_line<'a>(&mut self, _source_combined: &str, log_line: &'a str,
                          item: &mut GpuLogItem) -> &'a str {
        *item = GpuLogItem::default();
        let (line_text, rest) = match log_line.find('\n') {
            Some(i) => (&log_line[..i], &log_line[i + 1..]), None => (log_line, "") };
        let mut cursor = self.skip_name(line_text);
        if let (Some(line_no), after) = Self::take_number(cursor) {
            item.line = line_no; cursor = after;
            if let (Some(col), after_col) = Self::take_number(cursor) {
                item.column = col; cursor = after_col;
            }
        }
        cursor = self.skip_severity_keyword(cursor, item);
        item.message = cursor.trim().to_string();
        if item.message.contains("wrapper") { self.wrapper_error = true; }
        rest
    }
    /// Convenience: parse a whole log into items.
    pub fn parse_log(&mut self, source: &str, log: &str) -> Vec<GpuLogItem> {
        let mut items = Vec::new(); let mut cursor = log;
        while !cursor.trim().is_empty() {
            let mut item = GpuLogItem::default();
            cursor = self.parse_line(source, cursor, &mut item);
            if !item.message.is_empty() || item.severity.is_some() { items.push(item); }
        }
        items
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn parses_diagnostic() {
        let mut p = MtlLogParser::new(); let mut item = GpuLogItem::default();
        let rest = p.parse_line("", "shader.metal:42:7: error: undeclared identifier\nnext",
            &mut item);
        assert_eq!(item.line, 42); assert_eq!(item.column, 7);
        assert_eq!(item.severity, Some(GpuLogSeverity::Error));
        assert_eq!(item.message, "undeclared identifier");
        assert_eq!(rest, "next"); assert!(p.parsed_error);
    }
    #[test] fn warning_and_plain_lines() {
        let mut p = MtlLogParser::new();
        let items = p.parse_log("", "a.metal:3: warning: unused variable\nplain text\n");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].severity, Some(GpuLogSeverity::Warning));
        assert_eq!(items[1].message, "plain text");
        assert!(!p.parsed_error);
        assert_eq!(p.skip_line("one\ntwo"), "two");
    }
}
