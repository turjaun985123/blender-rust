//! Intellisense dispatcher: routes a line to module, namespace, or
//! call-tip completion and expands the common prefix. The completer
//! modules are callbacks (sibling files); dispatch/expand logic is ported.
pub const ORIGINAL_PATH: &str = "scripts/modules/_bl_console_utils/autocomplete/intellisense.py";
pub const ORIGINAL_LINES: u32 = 138;
pub const STATUS: &str = "written-partial: sibling completer modules + live namespace (callbacks)";
pub const RE_MODULE: &str = r"^import(\s|$)|from.+";
pub const RE_UNQUOTED_WORD: &str =
    r#"(?:^|[^"'a-zA-Z0-9_])((?:\w+(?:\w|[.]|\[.+?\])*)|)(?:\[[^\]]*$)?$"#;
pub fn is_module_line(line: &str) -> bool {
    // ^import(\s|$)|from.+  (search semantics: 'from.+' anywhere)
    if line == "import" || (line.starts_with("import")
        && line[6..].chars().next().is_some_and(|c| c.is_whitespace())) {
        return true;
    }
    if let Some(pos) = line.find("from") {
        return line[pos + 4..].chars().next().is_some();
    }
    false
}
/// RE_UNQUOTED_WORD group(1): trailing dotted/indexed word, allowing an
/// unfinished index. None when the line ends inside a string-ish context
/// the regex would not match (e.g. trailing quote with no word).
pub fn unquoted_word(text: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut i = chars.len();
    // Optional unfinished index at the end: \[[^\]]*$
    if let Some(open) = text.rfind('[') {
        let tail = &text[open + 1..];
        if !tail.contains(']') {
            i = text[..open].chars().count();
        }
    }
    let mut depth = 0i32;
    let mut j = i;
    while j > 0 {
        let c = chars[j - 1];
        if c == ']' { depth += 1; j -= 1; }
        else if c == '[' { if depth == 0 { break; } depth -= 1; j -= 1; }
        else if depth > 0 { j -= 1; }
        else if c.is_alphanumeric() || c == '_' || c == '.' { j -= 1; }
        else { break; }
    }
    if depth != 0 { return None; }
    // Guard: char before the word must not be a quote/word char. A quote
    // directly before means we are inside a string: no completion.
    if j > 0 && (chars[j - 1] == '"' || chars[j - 1] == '\'') && j == i {
        return None;
    }
    Some(chars[j..i].iter().collect())
}
pub struct Completers<'a> {
    pub import_complete: &'a dyn Fn(&str) -> Vec<String>,
    pub namespace_complete: &'a dyn Fn(&str, bool) -> Vec<String>,
    /// (matches, word, scrollback)
    pub calltip_complete: &'a dyn Fn(&str, usize) -> (Vec<String>, String, String),
}
pub fn complete(line: &str, cursor: usize, private: bool,
                completers: &Completers) -> (Vec<String>, String) {
    let upto: String = line.chars().take(cursor).collect();
    match unquoted_word(&upto) {
        Some(word) => {
            let mut matches;
            if is_module_line(line) {
                matches = (completers.import_complete)(line);
                if !private {
                    matches.retain(|m| !m.starts_with('_'));
                }
                matches.sort();
            } else {
                matches = (completers.namespace_complete)(&word, private);
            }
            (matches, word)
        }
        None => (Vec::new(), String::new()),
    }
}
pub fn common_prefix(matches: &[String]) -> String {
    if matches.is_empty() { return String::new(); }
    let mut prefix: Vec<char> = matches[0].chars().collect();
    for m in &matches[1..] {
        let mc: Vec<char> = m.chars().collect();
        let mut n = 0;
        while n < prefix.len() && n < mc.len() && prefix[n] == mc[n] { n += 1; }
        prefix.truncate(n);
        if prefix.is_empty() { break; }
    }
    prefix.iter().collect()
}
/// expand(): (expanded line, new cursor in bytes, scrollback).
pub fn expand(line: &str, cursor: usize, private: bool,
              completers: &Completers) -> (String, usize, String) {
    let upto: String = line.chars().take(cursor).collect();
    let (matches, word, mut scrollback, no_calltip);
    if upto.trim_end().ends_with('(') {
        let (m, w, sb) = (completers.calltip_complete)(line, cursor);
        matches = m; word = w; scrollback = sb; no_calltip = false;
    } else {
        let (m, w) = complete(line, cursor, private, completers);
        matches = m; word = w; no_calltip = true;
        scrollback = String::new();
        // prefix computed below; scrollback needs it, filled after.
    }
    let full_prefix = common_prefix(&matches);
    let prefix: String = full_prefix.chars().skip(word.chars().count()).collect();
    if no_calltip && matches.len() != 1 {
        let white_space = format!("    {}", " ".repeat(cursor + prefix.chars().count()));
        let word_prefix = format!("{word}{prefix}");
        scrollback = matches.iter().map(|m| {
            if !word_prefix.is_empty() && m.starts_with(&word_prefix) {
                format!("{white_space}{}", &m[word_prefix.len()..])
            } else {
                format!("{white_space}{}", m.rsplit('.').next().unwrap_or(m))
            }
        }).collect::<Vec<_>>().join("\n");
    }
    if !prefix.is_empty() {
        let byte_cursor = line.char_indices().nth(cursor).map(|(b, _)| b).unwrap_or(line.len());
        let new_line = format!("{}{}{}", &line[..byte_cursor], prefix, &line[byte_cursor..]);
        let new_cursor = cursor + prefix.len();
        if no_calltip && prefix.ends_with('(') {
            return expand(&new_line, new_cursor, private, completers);
        }
        return (new_line, new_cursor, scrollback);
    }
    (line.to_string(), cursor, scrollback)
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn dispatch_and_expand() {
        assert!(is_module_line("import os"));
        assert!(is_module_line("from os import path"));
        assert!(!is_module_line("os.path"));
        assert_eq!(unquoted_word("re.sr").as_deref(), Some("re.sr"));
        let completers = Completers {
            import_complete: &|_| vec!["os".into()],
            namespace_complete: &|w, _| vec![format!("{w}dir"), format!("{w}file")],
            calltip_complete: &|_, _| (Vec::new(), String::new(), "tip".into()),
        };
        let (line, cursor, _) = expand("os.path.is", 10, true, &completers);
        assert_eq!(line, "os.path.isdir");
        assert_eq!(cursor, 13);
        let (_, _, sb) = expand("abs(", 4, true, &completers);
        assert_eq!(sb, "tip");
    } }
