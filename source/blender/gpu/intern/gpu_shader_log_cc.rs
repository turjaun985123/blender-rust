// Parsing compiler logs into located items and printing them with source context.
//
// Backend logic over stand-in handles. Native GPU work is recorded as
// action values for a future backend to replay; nothing here talks to a
// device. Shader text, where present, is an own-word descriptor string
// paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_shader_log.cc";
pub const ORIGINAL_LINES: u32 = 466;
pub const STATUS: &str = "written-partial: vendor-specific log dialects beyond the common line/column/severity shapes are not modelled";


pub const DEBUG_CONTEXT_LINES: i32 = 2;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity { Error, Warning, Note, Info }
impl Severity {
    pub fn label(&self) -> &'static str {
        match self { Self::Error => "Error", Self::Warning => "Warning",
            Self::Note => "Note", Self::Info => "Info" }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LogCursor {
    pub source: i32, pub row: i32, pub column: i32,
    pub file_name_and_error_line: String,
}
impl LogCursor {
    pub fn unknown() -> Self { Self { source: -1, row: -1, column: -1, ..Self::default() } }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogItem {
    pub cursor: LogCursor, pub severity: Severity, pub message: String,
}
pub fn skip_severity<'a>(line: &'a str, severity: &mut Severity) -> &'a str {
    let lower = line.to_ascii_lowercase();
    for (word, sev) in [("error", Severity::Error), ("warning", Severity::Warning),
                        ("note", Severity::Note), ("info", Severity::Info)] {
        if lower.starts_with(word) {
            *severity = sev;
            return line[word.len()..].trim_start_matches([':', ' ', '\t']);
        }
    }
    line
}
pub fn skip_separators(line: &str) -> &str {
    line.trim_start_matches([':', '(', ')', ',', ' ', '\t'])
}
pub fn at_number(line: &str) -> bool { line.chars().next().is_some_and(|c| c.is_ascii_digit()) }
pub fn parse_number(line: &str) -> (i32, &str) {
    let end = line.find(|c: char| !c.is_ascii_digit()).unwrap_or(line.len());
    if end == 0 { return (-1, line); }
    (line[..end].parse().unwrap_or(-1), &line[end..])
}
/// Parse one log line in the common shapes:
/// `source:row:column: severity: message`, `row:column: message`,
/// `file.glsl:row: message`, or a bare message.
pub fn parse_line(line: &str) -> LogItem {
    let mut cursor = LogCursor::unknown();
    let mut rest = line.trim();
    // Filename form: name.ext:row...
    if !at_number(rest) {
        if let Some(colon) = rest.find(':') {
            let head = &rest[..colon];
            if head.contains('.') && !head.contains(' ') {
                cursor.file_name_and_error_line = head.to_string();
                rest = &rest[colon + 1..];
            }
        }
    }
    let mut numbers = Vec::new();
    loop {
        rest = skip_separators(rest);
        if at_number(rest) && numbers.len() < 3 {
            let (value, tail) = parse_number(rest);
            numbers.push(value);
            rest = tail;
        } else { break; }
    }
    match numbers.len() {
        3 => { cursor.source = numbers[0]; cursor.row = numbers[1]; cursor.column = numbers[2]; }
        2 => { cursor.row = numbers[0]; cursor.column = numbers[1]; }
        1 => { cursor.row = numbers[0]; }
        _ => {}
    }
    rest = skip_separators(rest);
    let mut severity = Severity::Error;
    let message = skip_severity(rest, &mut severity).trim().to_string();
    if message.to_ascii_lowercase().contains("warning") && numbers.is_empty() {
        severity = Severity::Warning;
    }
    LogItem { cursor, severity, message }
}
pub fn is_noise_line(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.is_empty()
        || trimmed.ends_with("shader failed to compile with the following errors:")
        || trimmed.ends_with("No code generated")
}
/// Which concatenated source a global row belongs to, given each source's
/// cumulative end line. Returns (source index, row within that source).
pub fn locate_source(sources_end_line: &[i32], row: i32) -> Option<(usize, i32)> {
    let mut previous = 0;
    for (index, &end) in sources_end_line.iter().enumerate() {
        if row <= end { return Some((index, row - previous)); }
        previous = end;
    }
    None
}
pub fn source_line<'a>(sources: &[&'a str], row: i32) -> Option<&'a str> {
    if row < 1 { return None; }
    sources.iter().flat_map(|s| s.lines()).nth((row - 1) as usize)
}
/// Format a full log with included-file list and context lines per item.
pub fn print_log(shader_name: &str, stage: &str, sources: &[(&str, &str)],
                 log: &str, use_color: bool) -> String {
    let (info, err, warn, reset) = if use_color {
        ("\u{1b}[36m", "\u{1b}[31m", "\u{1b}[33m", "\u{1b}[0m")
    } else { ("", "", "", "") };
    let mut out = format!("\n{info}{shader_name} {stage}:{reset}\n");
    out.push_str(&format!("{info}Included files (in order):{reset}\n"));
    let mut end_lines: Vec<i32> = Vec::new();
    let mut total = 0i32;
    for (filename, source) in sources {
        total += source.lines().count() as i32;
        end_lines.push(total);
        if !filename.is_empty() {
            out.push_str(&format!("{info}  {filename}{reset}\n"));
        }
    }
    let combined: Vec<&str> = sources.iter().map(|(_, s)| *s).collect();
    let mut previous = LogCursor::unknown();
    for line in log.lines() {
        if is_noise_line(line) { continue; }
        let item = parse_line(line);
        if item.cursor.row >= 0 && item.cursor.row != previous.row {
            for row in (item.cursor.row - DEBUG_CONTEXT_LINES)
                ..=(item.cursor.row + DEBUG_CONTEXT_LINES) {
                if let Some(text) = source_line(&combined, row) {
                    out.push_str(&format!("{row:5} | {text}\n"));
                    if row == item.cursor.row && item.cursor.column > 0 {
                        out.push_str(&format!("      | {}^\n",
                            " ".repeat((item.cursor.column - 1).max(0) as usize)));
                    }
                }
            }
        }
        if let Some((index, _)) = locate_source(&end_lines, item.cursor.row) {
            let filename = sources.get(index).map(|(f, _)| *f).unwrap_or("");
            if !filename.is_empty() {
                out.push_str(&format!("{info}{filename}:{reset} "));
            }
        }
        let colour = match item.severity {
            Severity::Error => err, Severity::Warning | Severity::Note => warn,
            Severity::Info => info,
        };
        out.push_str(&format!("{colour}{}:{reset} {}\n",
            item.severity.label(), item.message));
        previous = item.cursor;
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn parse_shapes() {
        let item = parse_line("0:12:5: error: undeclared identifier");
        assert_eq!((item.cursor.source, item.cursor.row, item.cursor.column), (0, 12, 5));
        assert_eq!(item.severity, Severity::Error);
        assert_eq!(item.message, "undeclared identifier");
        let item = parse_line("demo.glsl:7: warning: unused");
        assert_eq!(item.cursor.row, 7);
        assert_eq!(item.severity, Severity::Warning);
        assert_eq!(item.cursor.file_name_and_error_line, "demo.glsl");
    }
    #[test] fn locate_and_context() {
        assert_eq!(locate_source(&[10, 25], 12), Some((1, 2)));
        let sources = [("a.glsl", "one\ntwo\nthree\n")];
        let printed = print_log("demo", "fragment", &sources,
            "0:2:1: error: boom", false);
        assert!(printed.contains("two"));
        assert!(printed.contains("Error: boom"));
    }
    #[test] fn noise_filtered() {
        assert!(is_noise_line(""));
        assert!(is_noise_line("x shader failed to compile with the following errors:"));
    }
}

