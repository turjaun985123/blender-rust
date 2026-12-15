//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/intermediate.cc`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/intermediate.cc";
pub const ORIGINAL_LINES: u32 = 511;
pub const STATUS: &str = "written-partial: parser/scope object wiring (token stand-ins)";

/// Line number at byte `pos`, honoring `#line N` directives.
pub fn line_number(s: &str, pos: usize) -> usize {
    let directive = "#line ";
    let mut sub = &s[..pos];
    let mut line_count = 1usize;
    if let Some(nearest) = sub.rfind(directive) {
        sub = &sub[nearest + directive.len()..];
        let n: i64 = sub.split_whitespace().next()
            .and_then(|w| w.parse().ok()).unwrap_or(1);
        line_count = (n - 1).max(0) as usize;
    }
    line_count + sub.matches('\n').count()
}

/// Column (0-based char offset in line) at byte `pos`.
pub fn char_number(s: &str, pos: usize) -> usize {
    let sub = &s[..pos];
    match sub.rfind('\n') {
        None => sub.len(),
        Some(nl) => sub.len() - nl - 1,
    }
}

/// Filename from the nearest preceding `#line N "file"` directive.
pub fn filename(s: &str, pos: usize) -> String {
    let directive = "#line ";
    let mut sub = &s[..pos];
    while !sub.is_empty() {
        let Some(nearest) = sub.rfind(directive) else { break };
        let line_end = sub[nearest..].find('\n')
            .map(|p| nearest + p).unwrap_or(sub.len());
        let line = &sub[nearest..line_end];
        if let Some(first) = line.find('"') {
            if let Some(second) = line[first + 1..].find('"') {
                return line[first + 1..first + 1 + second].to_string();
            }
        }
        if nearest == 0 { break; }
        sub = &sub[..nearest];
    }
    String::new()
}

/// Full text of the line containing byte `pos`.
pub fn line_str(s: &str, pos: usize) -> String {
    let start = s[..pos].rfind('\n').map(|p| p + 1).unwrap_or(0);
    let end = s[pos..].find('\n').map(|p| pos + p).unwrap_or(s.len());
    s[start..end].to_string()
}

/// Token stand-in with source position.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Token {
    pub index: i32,
    pub start: usize,
    pub end: usize,
    pub ty: u8,
    pub scope_index: i32,
}
impl Token {
    pub fn is_invalid(&self) -> bool { self.ty == 0 }
}

/// Scope index of a token; -1 when invalid.
pub fn token_scope(tok: Token, token_scope_map: &[i32]) -> i32 {
    if tok.is_invalid() { -1 } else { token_scope_map[tok.index as usize] }
}

/// Attribute scope before a token: previous token is `]` whose preceding
/// scope is Attributes ('B'). Returns scope index or -1.
pub fn attribute_before(tokens: &[Token], scope_types: &[u8],
                        token_scope_map: &[i32], tok: Token) -> i32 {
    if tok.is_invalid() || tok.index == 0 { return -1; }
    let prev = tokens[(tok.index - 1) as usize];
    if prev.ty == b']' && prev.index > 0 {
        let before = tokens[(prev.index - 1) as usize];
        let scope = token_scope_map[before.index as usize];
        if scope >= 0 && scope_types[scope as usize] == b'B' {
            return scope;
        }
    }
    -1
}
/// Attribute scope after a token: next token is `[` starting Attributes.
pub fn attribute_after(tokens: &[Token], scope_types: &[u8],
                       token_scope_map: &[i32], tok: Token) -> i32 {
    if tok.is_invalid() { return -1; }
    let next_i = tok.index as usize + 1;
    if next_i + 1 >= tokens.len() { return -1; }
    let next = tokens[next_i];
    if next.ty == b'[' {
        let inner = tokens[next_i + 1];
        let scope = token_scope_map[inner.index as usize];
        if scope >= 0 && scope_types[scope as usize] == b'B' {
            return scope;
        }
    }
    -1
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportedError {
    pub message: String,
    pub full_report: String,
}

/// Records only the first error, with file:line:col and a caret underline.
#[derive(Clone, Debug, Default)]
pub struct ErrorHandler {
    pub default_filename: String,
    pub err: Option<ReportedError>,
}
impl ErrorHandler {
    pub fn new(default_filename: impl Into<String>) -> Self {
        Self { default_filename: default_filename.into(), err: None }
    }
    pub fn report_token(&mut self, source: &str, tok: Token, message: &str) {
        if self.err.is_some() { return; }
        let file = filename(source, tok.start);
        let mut report = if file.is_empty() {
            self.default_filename.clone()
        } else { file };
        report += &format!(":{}:{}", line_number(source, tok.start),
                           char_number(source, tok.start) + 1);
        report += &format!(": {message}");
        if !tok.is_invalid() {
            report += "\n";
            report += &line_str(source, tok.start);
            report += "\n";
            let text = &source[tok.start..tok.end];
            if !text.is_empty() {
                report += &" ".repeat(char_number(source, tok.start));
                report += "^";
                report += &"~".repeat(text.len() - 1);
            }
        }
        self.err = Some(ReportedError {
            message: message.to_string(), full_report: report,
        });
    }
    pub fn report_many(&mut self, source: &str, reports: &[(Token, String)]) {
        if self.err.is_some() || reports.is_empty() { return; }
        let message = reports[0].1.clone();
        let mut full = String::new();
        for (tok, msg) in reports {
            self.report_token(source, *tok, msg);
            if let Some(e) = self.err.take() {
                full += "\n";
                full += &e.full_report;
            }
        }
        self.err = Some(ReportedError { message, full_report: full });
    }
    pub fn report_at(&mut self, row: i32, column: i32, line: &str, message: &str) {
        if self.err.is_some() { return; }
        let full = format!("{}:{}:{}: {}\n{}",
                           self.default_filename, row, column + 1, message, line);
        self.err = Some(ReportedError {
            message: message.to_string(), full_report: full,
        });
    }
}

pub mod class {
    pub const NONE: u8 = 0;
    pub const SEPARATOR: u8 = 1 << 1;
    pub const MULTI_TOK: u8 = 1 << 2;
    pub const WHITE_SPACE: u8 = 1 << 3;
    pub const ALPHA: u8 = b'A';
    pub const NUMERIC: u8 = b'1';
}
pub fn default_char_class_table() -> [u8; 128] {
    use class::*;
    let mut t = [NONE; 128];
    t[b'\t' as usize] = WHITE_SPACE;
    t[b'\n' as usize] = SEPARATOR;
    t[b'\r' as usize] = SEPARATOR;
    t[b' ' as usize] = WHITE_SPACE;
    for c in b"!%&*+-./<=>^|" { t[*c as usize] = MULTI_TOK; }
    for c in b"\"#$'(),:;?@[\\]`{}~" { t[*c as usize] = SEPARATOR; }
    for c in b'0'..=b'9' { t[c as usize] = NUMERIC; }
    for c in b'A'..=b'Z' { t[c as usize] = ALPHA; }
    for c in b'a'..=b'z' { t[c as usize] = ALPHA; }
    t[b'_' as usize] = ALPHA;
    t
}
/// BSL table: newline is whitespace; `<`, `>`, `*` are separators (so
/// templates/pointers lex cleanly; `>=`, `<=`, `*=` handled manually).
pub fn bsl_char_class_table() -> [u8; 128] {
    let mut t = default_char_class_table();
    t[b'\n' as usize] = class::WHITE_SPACE;
    t[b'<' as usize] = class::SEPARATOR;
    t[b'>' as usize] = class::SEPARATOR;
    t[b'*' as usize] = class::SEPARATOR;
    t
}

/// Multi-char operator lookup: `==`, `!=`, `||`, `&&`, `<<`, `<=`, `>>`,
/// `>=`, `++`, `+=`, `--`, `-=`, `*=`, `/=`, `##`, `<<=`, `>>=`.
pub fn multi_tok_lookup(input: u8, s: &str) -> u8 {
    let b = s.as_bytes();
    match b.len() {
        2 => match (b[0], b[1]) {
            (b'=', b'=') => b'E', (b'!', b'=') => b'e',
            (b'|', b'|') => b'g', (b'&', b'&') => b'a',
            (b'<', b'<') => b'w', (b'<', b'=') => b'L',
            (b'>', b'>') => b'W', (b'>', b'=') => b'G',
            (b'+', b'+') => b'P', (b'+', b'=') => b'0',
            (b'-', b'-') => b'D', (b'-', b'=') => b'2',
            (b'*', b'=') => b'3', (b'/', b'=') => b'4',
            (b'#', b'#') => b'Q',
            _ => input,
        },
        3 => match (b[0], b[1], b[2]) {
            (b'<', b'<', b'=') => b'5',
            (b'>', b'>', b'=') => b'6',
            _ => input,
        },
        _ => input,
    }
}

/// Perfect hash for the keyword set, as in the original.
pub fn perfect_hash(s: &str) -> u8 {
    let b = s.as_bytes();
    let sz = b.len() as i32;
    let second = b[usize::min(1, b.len() - 1)] as i32;
    (sz * (b[0] as i32 - second * 2 - *b.last().unwrap() as i32 * 2)) as u8
}

pub const KEYWORDS: &[(&str, u8)] = &[
    ("do", b'd'), ("if", b'i'), ("for", b'f'), ("case", b'H'),
    ("else", b'I'), ("enum", b'M'), ("this", b'T'), ("break", b'b'),
    ("class", b'S'), ("const", b'c'), ("union", b'o'), ("using", b'u'),
    ("while", b'F'), ("delete", b'X'), ("inline", b'l'), ("public", b'V'),
    ("return", b'r'), ("static", b'm'), ("struct", b's'), ("switch", b'h'),
    ("default", b'y'), ("private", b'v'), ("continue", b'O'),
    ("template", b't'), ("typename", b'B'), ("constexpr", b'C'),
    ("namespace", b'n'), ("protected", b'x'),
];

/// Keyword type for a word, or `Word` ('A').
pub fn type_lookup(s: &str) -> u8 {
    let h = perfect_hash(s);
    for (word, ty) in KEYWORDS {
        if perfect_hash(word) == h {
            return if s == *word { *ty } else { b'A' };
        }
    }
    b'A'
}

/// Assign keyword/operator types in place over (type, text) pairs.
pub fn identify_keywords(tokens: &mut [(u8, String)]) {
    for (ty, text) in tokens.iter_mut() {
        match *ty {
            b'A' => *ty = type_lookup(text),
            b'1' => {}
            _ => *ty = multi_tok_lookup(*ty, text),
        }
    }
}

/// Mark `<`/`>` as template brackets when formatting suggests it:
/// templates have no space before the bracket, comparisons do.
/// `followed_by_ws[i]` = token i is followed by whitespace.
pub fn identify_template_tokens(types: &mut [u8], followed_by_ws: &[bool]) {
    for i in 1..types.len() {
        let ty = types[i];
        if ty == b'<' || ty == b'>' {
            let prev = types[i - 1];
            let preceded_by_space = followed_by_ws[i - 1];
            if ty == b'<' {
                if (!preceded_by_space && prev != b'<') || prev == b't' {
                    types[i] = b'Y'; // TemplateOpen
                }
            } else if !preceded_by_space && prev != b'>' && prev != b'-' {
                types[i] = b'z'; // TemplateClose
            }
        }
    }
}
pub fn reset_template_tokens(types: &mut [u8]) {
    for ty in types.iter_mut() {
        match *ty {
            b'Y' => *ty = b'<',
            b'z' => *ty = b'>',
            _ => {}
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScopeStackItem {
    pub ty: u8,
    pub start: usize,
    pub index: usize,
}
#[derive(Clone, Debug, Default)]
pub struct ScopeStack {
    pub scope_index: usize,
    pub scopes: Vec<ScopeStackItem>,
    /// (start, size) token ranges per scope.
    pub ranges: Vec<(usize, usize)>,
    pub types: Vec<u8>,
}
impl ScopeStack {
    pub fn new(predicted_scope_count: usize) -> Self {
        Self {
            scope_index: 0,
            scopes: Vec::with_capacity(128),
            ranges: Vec::with_capacity(predicted_scope_count),
            types: Vec::with_capacity(predicted_scope_count),
        }
    }
    pub fn enter_scope(&mut self, ty: u8, start_tok_id: usize) {
        self.scopes.push(ScopeStackItem {
            ty, start: start_tok_id, index: self.scope_index,
        });
        self.scope_index += 1;
        self.ranges.push((start_tok_id, 1));
        self.types.push(ty);
    }
    pub fn exit_scope(&mut self, end_tok_id: usize) {
        if let Some(scope) = self.scopes.pop() {
            self.ranges[scope.index].1 = end_tok_id - scope.start + 1;
        }
    }
    pub fn back(&self) -> ScopeStackItem { *self.scopes.last().unwrap() }
    pub fn empty(&self) -> bool { self.scopes.is_empty() }
}

/// Token -> innermost scope map: later (inner) ranges overwrite outer.
pub fn build_token_to_scope_map(token_count: usize,
                                scope_ranges: &[(usize, usize)]) -> Vec<i32> {
    let mut token_scope = vec![0i32; token_count + 1];
    for (scope_id, (start, size)) in scope_ranges.iter().enumerate() {
        for slot in token_scope.iter_mut().skip(*start).take(*size) {
            *slot = scope_id as i32;
        }
    }
    token_scope
}

/// Scope types as a string view equivalent.
pub fn scope_types_str(scope_types: &[u8]) -> String {
    scope_types.iter().map(|b| *b as char).collect()
}

#[derive(Clone, Debug)]
pub struct Mutation {
    pub start: usize,
    pub size: usize,
    pub replacement: String,
}
/// Apply mutations to `text` in one pass (see intermediate.hh mirror).
pub fn apply_mutations(text: &mut String, mutations: &mut Vec<Mutation>,
                       all_ordered: bool) -> bool {
    if mutations.is_empty() { return false; }
    if !all_ordered {
        mutations.sort_by_key(|m| m.start);
    }
    let mut added_newline = false;
    if !text.ends_with('\n') {
        text.push('\n');
        added_newline = true;
    }
    let mut result = String::with_capacity(text.len());
    let mut offset = 0usize;
    for m in mutations.iter() {
        result.push_str(&text[offset..m.start]);
        result.push_str(&m.replacement);
        offset = m.start + m.size;
    }
    result.push_str(&text[offset..]);
    *text = result;
    mutations.clear();
    if added_newline { text.pop(); }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn positions_and_keywords() {
        let src = "int a;\n#line 10 \"foo.glsl\"\nfloat b;\n";
        let pos = src.find("float").unwrap();
        assert_eq!(line_number(src, pos), 10);
        assert_eq!(filename(src, pos), "foo.glsl");
        assert_eq!(char_number(src, pos), 0);
        assert_eq!(line_str(src, pos), "float b;");
        assert_eq!(type_lookup("struct"), b's');
        assert_eq!(type_lookup("strukt"), b'A');
        assert_eq!(multi_tok_lookup(b'<', "<<="), b'5');
        assert_eq!(multi_tok_lookup(b'=', "=="), b'E');
        let mut types = vec![b'A', b'<', b'A', b'>'];
        identify_template_tokens(&mut types, &[false, false, false, false]);
        assert_eq!(types, vec![b'A', b'Y', b'A', b'z']);
        reset_template_tokens(&mut types);
        assert_eq!(types[1], b'<');
        let mut handler = ErrorHandler::new("in.glsl");
        handler.report_token("int a;\n", Token {
            index: 0, start: 4, end: 5, ty: b'A', scope_index: 0,
        }, "bad");
        assert!(handler.err.unwrap().full_report.contains("in.glsl:1:5: bad"));
    }
}
