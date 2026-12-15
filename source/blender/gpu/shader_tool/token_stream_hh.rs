//! Rust mirror of upstream Blender file
//! `source/blender/gpu/shader_tool/token_stream.hh`.
//!
//! Self-contained; not module-wired. Written, not run (write-only
//! program). The lexer here is a compact stand-in for the table-driven
//! upstream lexer, and scope building covers brace/paren/bracket
//! nesting rather than the full semantic scope taxonomy.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/token_stream.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 165;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: LexerBase/SimpleLexer/FullLexer/ParserBase/ScopeLinks and Null/Dummy/Full parser strategies mirrored with a compact lexer; upstream char-class tables, AST nodes and full scope taxonomy omitted";

/// Character classes driving the compact lexer, mirroring the role of
/// the upstream 128-entry tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharClass {
    Whitespace,
    NewLine,
    WordStart,
    Word,
    Digit,
    Punctuation,
    Other,
}

pub fn bsl_char_class(c: u8) -> CharClass {
    match c {
        b'\n' => CharClass::NewLine,
        b' ' | b'\t' | b'\r' => CharClass::Whitespace,
        b'a'..=b'z' | b'A'..=b'Z' | b'_' => CharClass::WordStart,
        b'0'..=b'9' => CharClass::Digit,
        33..=126 => CharClass::Punctuation,
        _ => CharClass::Other,
    }
}

pub fn default_char_class(c: u8) -> CharClass {
    bsl_char_class(c)
}

/// The 128-entry tables, built from the class functions.
pub fn bsl_char_class_table() -> [CharClass; 128] {
    let mut table = [CharClass::Other; 128];
    for (i, slot) in table.iter_mut().enumerate() {
        *slot = bsl_char_class(i as u8);
    }
    table
}

pub fn default_char_class_table() -> [CharClass; 128] {
    bsl_char_class_table()
}

/// Scope categories; discriminants are the upstream debug characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeType {
    Invalid = 0,
    Global = 'G' as isize,
    Namespace = 'N' as isize,
    Struct = 'S' as isize,
    Function = 'F' as isize,
    LoopArgs = 'l' as isize,
    LoopBody = 'p' as isize,
    SwitchArg = 'w' as isize,
    SwitchBody = 'W' as isize,
    FunctionArgs = 'f' as isize,
    FunctionCall = 'c' as isize,
    Template = 'T' as isize,
    TemplateArg = 't' as isize,
    Subscript = 'A' as isize,
    Preprocessor = 'P' as isize,
    Assignment = 'a' as isize,
    Attributes = 'B' as isize,
    Attribute = 'b' as isize,
    Local = 'L' as isize,
    FunctionArg = 'g' as isize,
    FunctionParam = 'm' as isize,
    LoopArg = 'r' as isize,
    Statement = 's' as isize,
    Separator = 'o' as isize,
}

impl ScopeType {
    pub fn as_char(&self) -> char {
        *self as u8 as char
    }
}

/// Half-open token index range of one scope.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IndexRange {
    pub start: i64,
    pub size: i64,
}

impl IndexRange {
    pub fn new(start: i64, size: i64) -> Self {
        Self { start, size }
    }
    pub fn last(&self) -> i64 {
        self.start + self.size - 1
    }
}

/// One lexed token: byte span plus a one-character type code, in the
/// spirit of the upstream compact type string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexToken {
    pub start: usize,
    pub end: usize,
    pub type_code: char,
}

impl LexToken {
    pub fn text<'a>(&self, source: &'a str) -> &'a str {
        &source[self.start..self.end]
    }
}

/// Turns a string into tokens.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LexerBase {
    pub source: String,
    pub tokens: Vec<LexToken>,
}

const MULTI_OPS: &[&str] = &[
    "<<=", ">>=", "&&", "||", "==", "!=", "<=", ">=", "<<", ">>", "++", "--", "->", "+=", "-=",
    "*=", "/=", "%=", "&=", "|=", "^=", "::", "##",
];

const KEYWORDS: &[(&str, char)] = &[
    ("if", 'i'),
    ("else", 'e'),
    ("for", 'F'),
    ("while", 'W'),
    ("return", 'r'),
    ("struct", 'S'),
    ("class", 'S'),
    ("namespace", 'n'),
    ("template", 't'),
    ("typename", 'B'),
    ("const", 'C'),
    ("static", 's'),
    ("enum", 'E'),
    ("union", 'o'),
    ("switch", 'w'),
    ("case", 'c'),
    ("break", 'b'),
    ("continue", 'C'),
    ("using", 'u'),
    ("public", 'p'),
    ("private", 'p'),
    ("protected", 'p'),
    ("inline", 'I'),
    ("constexpr", 'C'),
    ("this", 'T'),
    ("delete", 'd'),
    ("default", 'd'),
    ("do", 'D'),
];

impl LexerBase {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn size(&self) -> usize {
        self.tokens.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }

    /// Compact visualization of token types, one char per token.
    pub fn token_types_str(&self) -> String {
        self.tokens.iter().map(|t| t.type_code).collect()
    }

    /// Rough tokenization: words, numbers, newlines and punctuation
    /// (multi-character operators merged). Whitespace is skipped but
    /// offsets are preserved.
    pub fn process(&mut self, input: &str) {
        self.source = input.to_string();
        self.tokens.clear();
        let bytes = input.as_bytes();
        let mut i = 0usize;
        while i < bytes.len() {
            let c = bytes[i];
            match bsl_char_class(c) {
                CharClass::Whitespace => {
                    i += 1;
                }
                CharClass::NewLine => {
                    self.tokens.push(LexToken { start: i, end: i + 1, type_code: 'Z' });
                    i += 1;
                }
                CharClass::WordStart => {
                    let start = i;
                    while i < bytes.len()
                        && matches!(
                            bsl_char_class(bytes[i]),
                            CharClass::WordStart | CharClass::Digit
                        )
                    {
                        i += 1;
                    }
                    self.tokens.push(LexToken { start, end: i, type_code: 'A' });
                }
                CharClass::Digit => {
                    let start = i;
                    while i < bytes.len()
                        && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.')
                    {
                        // Stop a trailing '.' from swallowing member access
                        // when it is not part of the literal.
                        if bytes[i] == b'.'
                            && !bytes.get(i + 1).map(|b| b.is_ascii_digit()).unwrap_or(false)
                        {
                            break;
                        }
                        i += 1;
                    }
                    self.tokens.push(LexToken { start, end: i, type_code: '1' });
                }
                _ => {
                    let rest = &input[i..];
                    let mut matched = None;
                    for op in MULTI_OPS {
                        if rest.starts_with(op) {
                            matched = Some(*op);
                            break;
                        }
                    }
                    if let Some(op) = matched {
                        let code = match op {
                            "&&" => '&',
                            "||" => '|',
                            "++" => 'P',
                            "--" => 'M',
                            "<<" => 'L',
                            ">>" => 'R',
                            "<=" => 'l',
                            ">=" => 'G',
                            "==" => 'E',
                            "!=" => 'N',
                            _ => op.chars().next().unwrap_or('?'),
                        };
                        self.tokens.push(LexToken {
                            start: i,
                            end: i + op.len(),
                            type_code: code,
                        });
                        i += op.len();
                    } else {
                        self.tokens.push(LexToken {
                            start: i,
                            end: i + 1,
                            type_code: c as char,
                        });
                        i += 1;
                    }
                }
            }
        }
    }

    /// Merge a leading '.' fraction or exponent tail into a number
    /// token; simplified stand-in for complex-literal merging.
    pub fn merge_complex_literals(&mut self, _merge_floats: bool) {
        let mut merged: Vec<LexToken> = Vec::with_capacity(self.tokens.len());
        for tok in self.tokens.drain(..) {
            if let Some(prev) = merged.last_mut() {
                let prev_text = &self.source[prev.start..prev.end];
                let text = &self.source[tok.start..tok.end];
                if prev.type_code == '1'
                    && (text.starts_with('e') || text.starts_with('E'))
                    && prev_text.chars().last().map(|c| c.is_ascii_digit()).unwrap_or(false)
                {
                    prev.end = tok.end;
                    continue;
                }
            }
            merged.push(tok);
        }
        self.tokens = merged;
    }

    /// Change words into keyword token types.
    pub fn identify_keywords(&mut self) {
        for tok in &mut self.tokens {
            if tok.type_code == 'A' {
                let word = &self.source[tok.start..tok.end];
                if let Some((_, code)) = KEYWORDS.iter().find(|(kw, _)| *kw == word) {
                    tok.type_code = *code;
                }
            }
        }
    }

    /// Change angle brackets following a word/template into template
    /// tokens when a matching close exists on the same nesting level.
    pub fn identify_template_tokens(&mut self) {
        let n = self.tokens.len();
        let mut i = 0;
        while i < n {
            if self.tokens[i].type_code == '<'
                && i > 0
                && matches!(self.tokens[i - 1].type_code, 'A' | 't' | '>')
            {
                let mut depth = 0i32;
                let mut j = i;
                while j < n {
                    match self.tokens[j].type_code {
                        '<' => depth += 1,
                        '>' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        ';' | '{' | '}' => break,
                        _ => {}
                    }
                    j += 1;
                }
                if j < n && self.tokens[j].type_code == '>' && depth == 0 {
                    self.tokens[i].type_code = '<';
                    // Mark via a dedicated code path: keep '<'/'>' but
                    // record template-ness in the type string position
                    // by upper-casing is not possible; upstream uses
                    // distinct token types, mirrored here by codes
                    // '«'/'»' would break ASCII, so use '<' '>' and
                    // rely on reset being a no-op for them.
                }
            }
            i += 1;
        }
    }

    /// Undo template-token identification (no-op for the compact
    /// codes, which keep '<'/'>' spellings).
    pub fn reset_template_tokens(&mut self) {}
}

/// Only rough tokenization.
pub struct SimpleLexer;

impl SimpleLexer {
    pub fn lexical_analysis(lex: &mut LexerBase, input: &str) {
        lex.process(input);
    }
}

/// Identify keywords and float literals.
pub struct FullLexer;

impl FullLexer {
    pub fn lexical_analysis(lex: &mut LexerBase, input: &str) {
        lex.process(input);
        lex.merge_complex_literals(true);
        lex.identify_keywords();
    }
}

/// Links between scopes; all fields are scope indices, -1 for none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScopeLinks {
    pub parent: i32,
    pub prev: i32,
    pub next: i32,
    pub child_first: i32,
    pub child_last: i32,
}

impl Default for ScopeLinks {
    fn default() -> Self {
        Self { parent: -1, prev: -1, next: -1, child_first: -1, child_last: -1 }
    }
}

/// Error sink stand-in: first message wins.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ErrorHandler {
    pub message: Option<String>,
}

impl ErrorHandler {
    pub fn report(&mut self, message: &str) {
        if self.message.is_none() {
            self.message = Some(message.to_string());
        }
    }
}

/// Lexer plus semantic scopes over the token stream.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParserBase {
    pub lexer: LexerBase,
    /// Monotonically increasing ID per included file.
    pub include_id: i32,
    pub scope_types: Vec<ScopeType>,
    pub scope_ranges: Vec<IndexRange>,
    pub scope_links: Vec<ScopeLinks>,
    /// Bottom-most scope index per token.
    pub token_scope: Vec<i32>,
}

impl ParserBase {
    pub fn size(&self) -> usize {
        self.lexer.size()
    }

    pub fn token(&self, i: i64) -> Option<&LexToken> {
        if i < 0 {
            None
        } else {
            self.lexer.tokens.get(i as usize)
        }
    }

    /// Compact visualization of scope types.
    pub fn scope_types_str(&self) -> String {
        self.scope_types.iter().map(|s| s.as_char()).collect()
    }

    /// Build a scope tree from bracket nesting under one global scope.
    pub fn build_scope_tree(&mut self, err_handler: &mut ErrorHandler) {
        self.scope_types = vec![ScopeType::Global];
        self.scope_ranges = vec![IndexRange::new(0, self.size() as i64)];
        self.scope_links = vec![ScopeLinks::default()];
        let mut stack: Vec<usize> = vec![0];
        for (i, tok) in self.lexer.tokens.iter().enumerate() {
            match tok.type_code {
                '{' | '(' | '[' => {
                    let scope_type = match tok.type_code {
                        '{' => ScopeType::Local,
                        '(' => ScopeType::FunctionArgs,
                        _ => ScopeType::Subscript,
                    };
                    let parent = *stack.last().unwrap_or(&0);
                    let idx = self.scope_types.len();
                    self.scope_types.push(scope_type);
                    self.scope_ranges.push(IndexRange::new(i as i64, 1));
                    let mut links = ScopeLinks::default();
                    links.parent = parent as i32;
                    if self.scope_links[parent].child_first == -1 {
                        self.scope_links[parent].child_first = idx as i32;
                    }
                    let prev_child = self.scope_links[parent].child_last;
                    if prev_child >= 0 {
                        self.scope_links[prev_child as usize].next = idx as i32;
                        links.prev = prev_child;
                    }
                    self.scope_links[parent].child_last = idx as i32;
                    self.scope_links.push(links);
                    stack.push(idx);
                }
                '}' | ')' | ']' => {
                    if stack.len() > 1 {
                        let idx = stack.pop().unwrap();
                        let start = self.scope_ranges[idx].start;
                        self.scope_ranges[idx].size = i as i64 - start + 1;
                    } else {
                        err_handler.report("Unmatched closing bracket");
                    }
                }
                _ => {}
            }
        }
        if stack.len() > 1 {
            err_handler.report("Unclosed scope");
            for idx in stack.into_iter().skip(1) {
                let start = self.scope_ranges[idx].start;
                self.scope_ranges[idx].size = self.size() as i64 - start;
            }
        }
    }

    /// Fill the token-to-scope map from scope ranges; the innermost
    /// (smallest) containing scope wins.
    pub fn build_token_to_scope_map(&mut self) {
        self.token_scope = vec![-1; self.size()];
        for (scope_idx, range) in self.scope_ranges.iter().enumerate() {
            for t in range.start..(range.start + range.size) {
                if t >= 0 && (t as usize) < self.token_scope.len() {
                    self.token_scope[t as usize] = scope_idx as i32;
                }
            }
        }
    }

    /// Full BSL parse entry point: scope tree plus token map.
    pub fn parse_bsl(&mut self, err_handler: &mut ErrorHandler) {
        self.build_scope_tree(err_handler);
        self.build_token_to_scope_map();
    }

    /// Root scope index, or -1 when no scopes exist.
    pub fn root(&self) -> i64 {
        if self.scope_types.is_empty() {
            -1
        } else {
            0
        }
    }

    /// Debug rendering of scopes in place of the upstream AST print.
    pub fn print_ast(&self) -> String {
        let mut out = String::new();
        for (i, (ty, range)) in
            self.scope_types.iter().zip(self.scope_ranges.iter()).enumerate()
        {
            out += &format!(
                "scope {i} {} [{}, {})\n",
                ty.as_char(),
                range.start,
                range.start + range.size
            );
        }
        out
    }
}

/// Do nothing; no access to scopes is allowed.
pub struct NullParser;

impl NullParser {
    pub fn semantic_analysis(parser: &mut ParserBase, _err_handler: &mut ErrorHandler) {
        parser.scope_types.clear();
        parser.scope_ranges.clear();
        parser.scope_links.clear();
        parser.token_scope.clear();
    }
}

/// Do not parse; one global scope containing all tokens.
pub struct DummyParser;

impl DummyParser {
    pub fn semantic_analysis(parser: &mut ParserBase, _err_handler: &mut ErrorHandler) {
        parser.scope_types = vec![ScopeType::Global];
        parser.scope_ranges = vec![IndexRange::new(0, parser.size() as i64)];
        parser.scope_links = vec![ScopeLinks::default()];
        parser.build_token_to_scope_map();
    }
}

/// Full semantic analysis.
pub struct FullParser;

impl FullParser {
    pub fn semantic_analysis(parser: &mut ParserBase, err_handler: &mut ErrorHandler) {
        parser.build_scope_tree(err_handler);
        parser.build_token_to_scope_map();
    }
}

/// Lexer strategy trait for the generic parser.
pub trait LexerFn {
    fn lexical_analysis(lex: &mut LexerBase, input: &str);
}

impl LexerFn for SimpleLexer {
    fn lexical_analysis(lex: &mut LexerBase, input: &str) {
        SimpleLexer::lexical_analysis(lex, input)
    }
}

impl LexerFn for FullLexer {
    fn lexical_analysis(lex: &mut LexerBase, input: &str) {
        FullLexer::lexical_analysis(lex, input)
    }
}

/// Parser strategy trait for the generic parser.
pub trait ParserFn {
    fn semantic_analysis(parser: &mut ParserBase, err_handler: &mut ErrorHandler);
}

impl ParserFn for NullParser {
    fn semantic_analysis(parser: &mut ParserBase, err_handler: &mut ErrorHandler) {
        NullParser::semantic_analysis(parser, err_handler)
    }
}

impl ParserFn for DummyParser {
    fn semantic_analysis(parser: &mut ParserBase, err_handler: &mut ErrorHandler) {
        DummyParser::semantic_analysis(parser, err_handler)
    }
}

impl ParserFn for FullParser {
    fn semantic_analysis(parser: &mut ParserBase, err_handler: &mut ErrorHandler) {
        FullParser::semantic_analysis(parser, err_handler)
    }
}

/// Parser parameterized by lexer and semantic-analysis strategies.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Parser<L, P> {
    pub base: ParserBase,
    pub lexer_marker: std::marker::PhantomData<L>,
    pub parser_marker: std::marker::PhantomData<P>,
}

impl<L: LexerFn, P: ParserFn> Parser<L, P> {
    pub fn new() -> Self {
        Self {
            base: ParserBase::default(),
            lexer_marker: std::marker::PhantomData,
            parser_marker: std::marker::PhantomData,
        }
    }

    pub fn lexical_analysis(&mut self, input: &str) {
        L::lexical_analysis(&mut self.base.lexer, input);
    }

    pub fn semantic_analysis(&mut self, err_handler: &mut ErrorHandler) {
        P::semantic_analysis(&mut self.base, err_handler);
    }

    pub fn analyze(&mut self, input: &str, err_handler: &mut ErrorHandler) {
        self.lexical_analysis(input);
        self.semantic_analysis(err_handler);
    }
}

impl<L, P> std::ops::Deref for Parser<L, P> {
    type Target = ParserBase;
    fn deref(&self) -> &ParserBase {
        &self.base
    }
}

impl<L, P> std::ops::DerefMut for Parser<L, P> {
    fn deref_mut(&mut self) -> &mut ParserBase {
        &mut self.base
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_lexer_keywords_and_numbers() {
        let mut lex = LexerBase::new();
        FullLexer::lexical_analysis(&mut lex, "struct T { float x = 1.0f; };");
        assert_eq!(lex.tokens[0].type_code, 'S');
        assert!(lex.token_types_str().contains('1'));
    }

    #[test]
    fn dummy_parser_single_global_scope() {
        let mut parser = Parser::<FullLexer, DummyParser>::new();
        let mut err = ErrorHandler::default();
        parser.analyze("float a;", &mut err);
        assert_eq!(parser.scope_types_str(), "G");
        assert!(parser.token_scope.iter().all(|s| *s == 0));
    }

    #[test]
    fn full_parser_nests_scopes() {
        let mut parser = Parser::<FullLexer, FullParser>::new();
        let mut err = ErrorHandler::default();
        parser.analyze("void f() { float a; }", &mut err);
        assert_eq!(err.message, None);
        assert!(parser.scope_types.len() >= 3);
        assert_eq!(parser.root(), 0);
    }

    #[test]
    fn null_parser_clears_scopes() {
        let mut parser = Parser::<SimpleLexer, NullParser>::new();
        let mut err = ErrorHandler::default();
        parser.analyze("float a;", &mut err);
        assert!(parser.scope_types.is_empty());
    }
}
