//! Call-tip completion: find the callable before '(' and show its
//! signature/doc. Python object inspection (inspect/eval) is a stand-in;
//! the text logic (regex-equivalent scanning, argspec extraction) is ported.
pub const ORIGINAL_PATH: &str = "scripts/modules/_bl_console_utils/autocomplete/complete_calltip.py";
pub const ORIGINAL_LINES: u32 = 174;
pub const STATUS: &str = "written-partial: Python inspect/eval of live objects (namespace stand-in)";
pub const DEF_DOC: &str = r"{:s}\s*(\(.*?\))";
pub const DEF_SOURCE: &str = r"def\s+{:s}\s*(\(.*?\)):";
pub const RE_EMPTY_LINE: &str = r"^\s*\n";
pub const RE_NEWLINE: &str = r"\n+";
pub const RE_SPACE: &str = r"\s+";
pub const RE_DEF_COMPLETE: &str = r#"(?:^|[^"'a-zA-Z0-9_])((\w+(?:\w|[.]|\[.+?\])*)|)(?:\(|\s)*$"#;
/// RE_FLAG = re.MULTILINE | re.DOTALL
pub const RE_FLAG: u32 = 8 | 16;
pub fn reduce_newlines(text: &str) -> String {
    let mut out = String::new();
    let mut prev_nl = false;
    for c in text.chars() {
        if c == '\n' { if !prev_nl { out.push(c); } prev_nl = true; }
        else { out.push(c); prev_nl = false; }
    }
    out
}
pub fn reduce_spaces(text: &str) -> String {
    let mut out = String::new();
    let mut prev_ws = false;
    for c in text.chars() {
        if c.is_whitespace() { if !prev_ws { out.push(' '); } prev_ws = true; }
        else { out.push(c); prev_ws = false; }
    }
    out
}
/// Stand-in for a Python callable in the console namespace.
#[derive(Clone, Debug, Default)]
pub struct CallableInfo {
    pub name: String,
    pub doc: Option<String>,
    pub comments: Option<String>,
    pub source: Option<String>,
    pub is_callable: bool,
    /// inspect.formatargspec fallback result, if available.
    pub format_argspec: Option<String>,
}
/// get_doc: docstring or comments, leading blank lines stripped, rstrip.
pub fn get_doc(obj: &CallableInfo) -> String {
    let result = obj.doc.clone().or_else(|| obj.comments.clone()).unwrap_or_default();
    let trimmed = result.trim_end();
    // RE_EMPTY_LINE.sub('', ...) with ^ anchor (no MULTILINE): one leading
    // run of whitespace ending in a newline at string start.
    let mut rest = trimmed;
    if let Some(pos) = rest.find('\n') {
        if rest[..pos].chars().all(|c| c.is_whitespace()) { rest = &rest[pos + 1..]; }
    }
    rest.to_string()
}
fn find_argspec_in(text: &str, func_name: &str, from_source: bool) -> Option<String> {
    // Search DEF_DOC / DEF_SOURCE: name (or `def name`) then `(.*?)` DOTALL,
    // with `\s*` between; source form requires a trailing ':'.
    let mut search_from = 0usize;
    while let Some(rel) = text[search_from..].find(func_name) {
        let name_start = search_from + rel;
        let name_end = name_start + func_name.len();
        if from_source {
            let before = &text[..name_start];
            let ok_def = before.trim_end().ends_with("def")
                && before[..before.trim_end().len() - 3].chars().last()
                    .is_none_or(|c| !c.is_alphanumeric() && c != '_');
            if !ok_def { search_from = name_end; continue; }
        }
        let mut i = name_end;
        while i < text.len() && text[i..].chars().next().is_some_and(|c| c.is_whitespace()) {
            i += text[i..].chars().next().unwrap().len_utf8();
        }
        if i < text.len() && text.as_bytes()[i] == b'(' {
            if let Some(close_rel) = text[i..].find(')') {
                let spec = &text[i..i + close_rel + 1];
                if from_source {
                    let after = &text[i + close_rel + 1..];
                    if !after.starts_with(':') { search_from = name_end; continue; }
                }
                return Some(spec.to_string());
            }
        }
        search_from = name_end;
    }
    None
}
pub fn get_argspec(func: &CallableInfo, strip_self: bool, doc: Option<&str>) -> String {
    if !func.is_callable || func.name.is_empty() { return String::new(); }
    let doc_owned;
    let doc = match doc { Some(d) => d, None => { doc_owned = get_doc(func); &doc_owned } };
    if let Some(spec) = find_argspec_in(doc, &func.name, false) {
        return reduce_spaces(&spec);
    }
    if let Some(source) = &func.source {
        if let Some(spec) = find_argspec_in(source, &func.name, true) {
            return reduce_spaces(&spec);
        }
    }
    let mut argspec = func.format_argspec.clone().unwrap_or_default();
    if strip_self { argspec = argspec.replace("self, ", ""); }
    argspec
}
/// RE_DEF_COMPLETE equivalent: returns (word, func_word) for text up to
/// cursor: a dotted/indexed name (possibly empty) followed by '(' / spaces.
pub fn match_def_complete(text: &str) -> Option<(String, String)> {
    let trimmed = text.trim_end_matches(|c: char| c == '(' || c.is_whitespace());
    // The name must not be preceded by a quote or word char (regex guard);
    // scan back over word chars, dots, and balanced [...] groups.
    let chars: Vec<char> = trimmed.chars().collect();
    let mut i = chars.len();
    let mut depth = 0i32;
    while i > 0 {
        let c = chars[i - 1];
        if c == ']' { depth += 1; i -= 1; }
        else if c == '[' { if depth == 0 { break; } depth -= 1; i -= 1; }
        else if depth > 0 { i -= 1; }
        else if c.is_alphanumeric() || c == '_' || c == '.' { i -= 1; }
        else { break; }
    }
    if depth != 0 { return None; }
    let word: String = chars[i..].iter().collect();
    // group(1) is the whole match incl. trailing '(' / spaces from word start;
    // group(2) is the name itself. The original uses word only as return.
    let full: String = {
        let byte_idx = trimmed.char_indices().nth(i).map(|(b, _)| b).unwrap_or(trimmed.len());
        text[byte_idx..].to_string()
    };
    Some((full, word))
}
/// complete(): (matches, word, scrollback); matches always empty here.
pub fn complete<F: Fn(&str) -> Option<CallableInfo>>(
    line: &str, cursor: usize, lookup: F,
) -> (Vec<String>, String, String) {
    let upto: String = line.chars().take(cursor).collect();
    let mut word = String::new();
    let mut scrollback = String::new();
    if let Some((full, func_word)) = match_def_complete(&upto) {
        word = full;
        if let Some(func) = lookup(&func_word) {
            let doc = get_doc(&func);
            let argspec = get_argspec(&func, true, Some(&doc));
            let short = func_word.rsplit('.').next().unwrap_or(&func_word);
            scrollback = format!("{}{}", short, if argspec.is_empty() { "()".into() } else { argspec });
            if doc.starts_with(&scrollback) {
                scrollback = doc;
            } else if !doc.is_empty() {
                scrollback = format!("{scrollback}\n{doc}");
            }
            scrollback = reduce_newlines(&scrollback);
        }
    }
    (Vec::new(), word, scrollback)
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn calltip() {
        assert_eq!(reduce_newlines("hello\n\nworld"), "hello\nworld");
        assert_eq!(reduce_spaces("hello    \nworld"), "hello world");
        let info = CallableInfo { name: "isdir".into(),
            doc: Some("isdir(s)\nReturn true if the pathname refers to an existing directory.".into()),
            is_callable: true, ..Default::default() };
        let (_, _, sb) = complete("os.path.isdir(", 14, |w| if w == "os.path.isdir" { Some(info.clone()) } else { None });
        assert_eq!(sb, "isdir(s)\nReturn true if the pathname refers to an existing directory.");
    } }
