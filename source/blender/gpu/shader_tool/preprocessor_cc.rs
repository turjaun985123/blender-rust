// Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/preprocessor.cc`.
//
// Self-contained; not module-wired. Written, not run (write-only program).
// Fast, not fully compliant C preprocessor for shader sources, mirroring the
// upstream structure over local stand-ins: an atomic lexer (identifiers
// interned to atoms), line/directive views, a token stream with space /
// true / false / concatenate markers, an output stream, macro definition
// and expansion (object/function-like, variadic, `##` pasting, blue-paint
// recursion guard), conditional directives with `defined` and integer
// expression evaluation, and external-define import/export.
//
// Unsupported upstream, hence unsupported here: trigraphs, stringify (`#`),
// backslash continuing a token; `#include`/`#line`/`#pragma`/other
// directives are left untouched. Input must have comments removed.

use std::collections::{HashMap, HashSet};

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/preprocessor.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1739;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: lexer/line/directive/token-stream/macro/conditional/expression logic mirrored over stand-ins; lexit token buffer, atom interning tables and expression parser are local equivalents, error positions are line-based";

/// Initial capacity of the token-pasting buffer (`1024 * 2` upstream).
pub const PASTING_BUFFER_INITIAL: usize = 1024 * 2;
/// Reserved token slots in the pasting buffer.
pub const PASTING_BUFFER_RESERVE: usize = 512;
/// Reserved entries in the defines map ("enough for 100% of our cases").
pub const DEFINES_RESERVE: usize = 1000;

/// Directive keywords recognised by the lexer keyword table, in upstream order.
pub const DIRECTIVE_KEYWORDS: &[&str] =
    &["define", "if", "ifdef", "ifndef", "else", "elif", "endif", "pragma", "undef"];

/// Common identifiers warmed into the identifier map upstream.
pub const WARM_IDENTIFIERS: &[&str] = &[
    "r", "a", "void", "return", "x", "y", "texture", "coord", "struct", "int", "uint", "float",
];

/// Poor man's `ELEM()`: true when `value` equals any candidate.
pub fn elem<T: PartialEq>(value: &T, candidates: &[T]) -> bool {
    candidates.iter().any(|c| c == value)
}

/// Token categories needed by the preprocessor. Punctuation keeps its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TokenType {
    Word,
    Number,
    String,
    NewLine,
    Hash,
    DoubleHash,
    Backslash,
    ParOpen,
    ParClose,
    Comma,
    Other,
    EndOfFile,
    Invalid,
}

/// One lexed token. `atom` is the interned identifier id (0 = invalid/reserved,
/// mirroring the reserved `" "` atom); `flag` records followed-by-whitespace,
/// as in the upstream token stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub text: String,
    pub ty: TokenType,
    pub atom: u32,
    pub flag: bool,
    pub line: u32,
}

impl Token {
    pub fn new(text: impl Into<String>, ty: TokenType) -> Self {
        Self { text: text.into(), ty, atom: 0, flag: false, line: 1 }
    }
    pub fn is_word(&self, word: &str) -> bool {
        self.ty == TokenType::Word && self.text == word
    }
    pub fn followed_by_whitespace(&self) -> bool {
        self.flag
    }
}

/// Interning map: identifier string -> atom. Atom 0 is reserved.
#[derive(Debug, Default)]
pub struct IdentifierMap {
    map: HashMap<String, u32>,
    next: u32,
}

impl IdentifierMap {
    pub fn new() -> Self {
        let mut m = Self { map: HashMap::new(), next: 1 };
        m.lookup_or_add(" "); // reserved 0 atom upstream (stored as first real id here is avoided below)
        m.map.insert(" ".to_string(), 0);
        for kw in DIRECTIVE_KEYWORDS.iter().chain(WARM_IDENTIFIERS.iter()) {
            m.lookup_or_add(kw);
        }
        m
    }
    pub fn lookup_or_add(&mut self, s: &str) -> u32 {
        if let Some(&a) = self.map.get(s) {
            return a;
        }
        let a = self.next;
        self.next += 1;
        self.map.insert(s.to_string(), a);
        a
    }
    pub fn max_atom_value(&self) -> u32 {
        self.next
    }
}

/// Buffer holding pasted (`##`) tokens so their text stays alive; grows by
/// doubling, keeping old buffers, mirroring `TokenPastingBuffer`.
#[derive(Debug)]
pub struct TokenPastingBuffer {
    buffers: Vec<String>,
    pub tokens: Vec<Token>,
}

impl Default for TokenPastingBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl TokenPastingBuffer {
    pub fn new() -> Self {
        Self {
            buffers: vec![String::with_capacity(PASTING_BUFFER_INITIAL)],
            tokens: Vec::with_capacity(PASTING_BUFFER_RESERVE),
        }
    }
    pub fn paste_token(&mut self, text: &str, ty: TokenType, followed_by_space: bool) -> Token {
        let occupied: usize = self.buffers.iter().map(|b| b.len()).sum();
        if occupied + text.len() > self.buffers.last().map(|b| b.capacity()).unwrap_or(0) {
            let cap = self.buffers.last().map(|b| b.capacity() * 2).unwrap_or(PASTING_BUFFER_INITIAL);
            self.buffers.push(String::with_capacity(cap.max(PASTING_BUFFER_INITIAL)));
        }
        if let Some(buf) = self.buffers.last_mut() {
            buf.push_str(text);
            if followed_by_space {
                buf.push(' ');
            }
        }
        let mut tok = Token::new(text, ty);
        tok.flag = followed_by_space;
        self.tokens.push(tok.clone());
        tok
    }
}

/// Lexer variant for the preprocessor: does not merge newlines/spaces,
/// atomizes words, builds line offsets and directive line indices.
#[derive(Debug)]
pub struct AtomicLexer {
    pub tokens: Vec<Token>,
    pub line_offsets: Vec<usize>,
    pub directive_lines: Vec<usize>,
    pub identifiers: IdentifierMap,
    pub pasting_buf: TokenPastingBuffer,
}

impl AtomicLexer {
    pub fn new(source: &str) -> Self {
        let mut identifiers = IdentifierMap::new();
        let tokens = lex(source, &mut identifiers);
        // Line structure: line_offsets[i] = first token of line i.
        let mut line_offsets = vec![0usize];
        for (i, tok) in tokens.iter().enumerate() {
            if tok.ty == TokenType::NewLine {
                line_offsets.push(i + 1);
            }
        }
        if line_offsets.last() == Some(&tokens.len()) && tokens.len() > 0 {
            // Trailing newline does not start a content line upstream either;
            // keep the slot so line_count matches physical lines.
        }
        let mut directive_lines = Vec::new();
        for (line, &off) in line_offsets.iter().enumerate() {
            if tokens.get(off).map(|t| t.ty) == Some(TokenType::Hash) {
                directive_lines.push(line);
            }
        }
        Self { tokens, line_offsets, directive_lines, identifiers, pasting_buf: TokenPastingBuffer::new() }
    }

    pub fn line_count(&self) -> usize {
        self.line_offsets.len().saturating_sub(1).max(if self.tokens.is_empty() { 0 } else { 1 })
    }
    pub fn line_begin(&self, line: usize) -> usize {
        self.line_offsets.get(line).copied().unwrap_or(self.tokens.len())
    }
    pub fn line_end(&self, line: usize) -> usize {
        self.line_offsets.get(line + 1).copied().unwrap_or(self.tokens.len())
    }
    pub fn line(&self, index: usize) -> Line {
        Line { index: index as i64 }
    }
    pub fn directive(&self, index: usize) -> Directive {
        Directive { index: index as i64 }
    }
    pub fn hash(&mut self, s: &str) -> u32 {
        self.identifiers.lookup_or_add(s)
    }
    pub fn paste_token(&mut self, text: &str, ty: TokenType, followed_by_space: bool) -> Token {
        let mut tok = self.pasting_buf.paste_token(text, ty, followed_by_space);
        tok.atom = self.identifiers.lookup_or_add(&tok.text.clone());
        tok
    }
    pub fn max_atom_value(&self) -> u32 {
        self.identifiers.max_atom_value()
    }
}

/// Lex `source` into tokens, preserving newline tokens and the
/// followed-by-whitespace flag. Strings/chars are single tokens.
pub fn lex(source: &str, identifiers: &mut IdentifierMap) -> Vec<Token> {
    let bytes = source.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0usize;
    let mut line = 1u32;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c == '\n' {
            let mut t = Token::new("\n", TokenType::NewLine);
            t.line = line;
            tokens.push(t);
            line += 1;
            i += 1;
            continue;
        }
        if c == ' ' || c == '\t' || c == '\r' {
            if let Some(last) = tokens.last_mut() {
                let last: &mut Token = last;
                if last.ty != TokenType::NewLine {
                    last.flag = true;
                }
            }
            i += 1;
            continue;
        }
        let start = i;
        let ty = if c.is_ascii_alphabetic() || c == '_' {
            while i < bytes.len() && ((bytes[i] as char).is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            TokenType::Word
        } else if c.is_ascii_digit() || (c == '.' && bytes.get(i + 1).map(|b| b.is_ascii_digit()).unwrap_or(false)) {
            while i < bytes.len()
                && ((bytes[i] as char).is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'_')
            {
                i += 1;
            }
            TokenType::Number
        } else if c == '"' || c == '\'' {
            i += 1;
            while i < bytes.len() && bytes[i] != c as u8 {
                if bytes[i] == b'\\' {
                    i += 1;
                }
                i += 1;
            }
            i = (i + 1).min(bytes.len());
            TokenType::String
        } else if source[i..].starts_with("##") {
            i += 2;
            TokenType::DoubleHash
        } else if source[i..].starts_with("...") {
            i += 3;
            TokenType::Other
        } else {
            // Two-character operators stay one token for expression parsing.
            let two = &source[i..(i + 2).min(source.len())];
            if ["&&", "||", "==", "!=", "<=", ">=", "<<", ">>"].contains(&two) {
                i += 2;
            } else {
                i += 1;
            }
            match c {
                '#' => TokenType::Hash,
                '\\' => TokenType::Backslash,
                '(' => TokenType::ParOpen,
                ')' => TokenType::ParClose,
                ',' => TokenType::Comma,
                _ => TokenType::Other,
            }
        };
        let text = &source[start..i];
        let mut tok = Token::new(text, ty);
        tok.line = line;
        if ty == TokenType::Word {
            tok.atom = identifiers.lookup_or_add(text);
        }
        tokens.push(tok);
    }
    tokens
}

/// Type-safe line index into an [`AtomicLexer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Line {
    pub index: i64,
}

impl Line {
    pub fn invalid() -> Self {
        Self { index: -1 }
    }
    pub fn is_valid(&self, lex: &AtomicLexer) -> bool {
        self.index >= 0 && (self.index as usize) < lex.line_offsets.len()
    }
    pub fn is_last(&self, lex: &AtomicLexer) -> bool {
        lex.line_count() as i64 - 1 == self.index
    }
    pub fn next(&self) -> Self {
        Self { index: self.index + 1 }
    }
    pub fn prev(&self) -> Self {
        Self { index: self.index - 1 }
    }
    /// First token index of the line.
    pub fn first(&self, lex: &AtomicLexer) -> usize {
        lex.line_begin(self.index.max(0) as usize)
    }
    /// Token before the newline, or the newline itself for an empty line.
    pub fn last(&self, lex: &AtomicLexer) -> usize {
        let begin = lex.line_begin(self.index.max(0) as usize);
        let end = lex.line_end(self.index.max(0) as usize);
        if end > begin + 1 {
            end - 2
        } else {
            end.saturating_sub(1)
        }
    }
    pub fn hash(&self) -> u64 {
        self.index as u64
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DirectiveType {
    Define,
    Undef,
    If,
    Ifdef,
    Ifndef,
    Elif,
    Else,
    Endif,
    Pragma,
    /// Any other unhandled directive (include/line/warning/error...).
    Other,
}

impl DirectiveType {
    pub fn from_keyword(word: &str) -> Self {
        match word {
            "define" => Self::Define,
            "undef" => Self::Undef,
            "if" => Self::If,
            "ifdef" => Self::Ifdef,
            "ifndef" => Self::Ifndef,
            "elif" => Self::Elif,
            "else" => Self::Else,
            "endif" => Self::Endif,
            "pragma" => Self::Pragma,
            _ => Self::Other,
        }
    }
    pub fn is_conditional(self) -> bool {
        matches!(self, Self::If | Self::Ifdef | Self::Ifndef | Self::Else | Self::Elif | Self::Endif)
    }
}

/// Type-safe directive index into an [`AtomicLexer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Directive {
    pub index: i64,
}

impl Directive {
    pub fn invalid() -> Self {
        Self { index: -1 }
    }
    pub fn is_valid(&self, lex: &AtomicLexer) -> bool {
        self.index >= 0 && (self.index as usize) < lex.directive_lines.len()
    }
    pub fn is_last(&self, lex: &AtomicLexer) -> bool {
        lex.directive_lines.len() as i64 - 1 == self.index
    }
    pub fn next(&self) -> Self {
        Self { index: self.index + 1 }
    }
    pub fn prev(&self) -> Self {
        Self { index: self.index - 1 }
    }
    pub fn first(&self, lex: &AtomicLexer) -> Line {
        lex.line(lex.directive_lines[self.index.max(0) as usize])
    }
    /// Last line, following backslash continuations.
    pub fn last(&self, lex: &AtomicLexer) -> Line {
        let mut line = self.first(lex);
        loop {
            let last = line.last(lex);
            if lex.tokens.get(last).map(|t| t.ty) == Some(TokenType::Backslash) {
                line = line.next();
            } else {
                return line;
            }
        }
    }
    pub fn hash(&self) -> u64 {
        self.index as u64
    }
}

/// Advance `dir` to the next conditional directive; report a missing `#endif`.
pub fn increment_to_next_conditional(
    lex: &AtomicLexer,
    dir: &mut Directive,
    types: &[DirectiveType],
    errors: &mut Vec<String>,
) -> DirectiveType {
    let start = *dir;
    *dir = dir.next();
    while dir.is_valid(lex) {
        let ty = types[dir.index as usize];
        if ty.is_conditional() {
            return ty;
        }
        *dir = dir.next();
    }
    let _ = start;
    errors.push("Missing matching #endif.".to_string());
    DirectiveType::Other
}

/// Find the matching `#else`/`#elif`/`#endif` at the same nesting level.
pub fn find_next_matching_conditional(
    lex: &AtomicLexer,
    mut dir: Directive,
    types: &[DirectiveType],
    errors: &mut Vec<String>,
) -> Directive {
    let mut stack = 1i32;
    while dir.is_valid(lex) {
        let ty = increment_to_next_conditional(lex, &mut dir, types, errors);
        match ty {
            DirectiveType::If | DirectiveType::Ifdef | DirectiveType::Ifndef => stack += 1,
            DirectiveType::Endif => stack -= 1,
            _ => {}
        }
        if stack == 0 {
            return dir;
        }
        if stack == 1 && matches!(ty, DirectiveType::Else | DirectiveType::Elif) {
            return dir;
        }
    }
    errors.push("Missing matching #endif.".to_string());
    Directive::invalid()
}

/// Markers that can be pushed into a [`TokenStream`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamMarker {
    /// Ensure a space after the previous token.
    Space,
    /// Paste a `1` token.
    True,
    /// Paste a `0` token.
    False,
    /// Concatenate the previous token with the next one.
    Concatenate,
}

/// Token container whose tokens may come from different lexers.
#[derive(Debug, Default, Clone)]
pub struct TokenStream {
    pub tokens: Vec<Token>,
    concat_next: bool,
}

impl TokenStream {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn clear(&mut self) {
        self.tokens.clear();
        self.concat_next = false;
    }
    pub fn push_stream(&mut self, other: &TokenStream) {
        for tok in &other.tokens {
            self.push_token(tok.clone());
        }
    }
    pub fn push_token(&mut self, mut tok: Token) {
        if self.concat_next {
            if let Some(last) = self.tokens.last_mut() {
                last.text.push_str(&tok.text);
                last.flag = tok.flag;
                last.ty = TokenType::Word;
            }
            self.concat_next = false;
        } else {
            tok.flag = tok.followed_by_whitespace();
            self.tokens.push(tok);
        }
    }
    pub fn push_marker(&mut self, marker: StreamMarker) {
        match marker {
            StreamMarker::True => self.tokens.push(Token::new("1", TokenType::Number)),
            StreamMarker::False => self.tokens.push(Token::new("0", TokenType::Number)),
            StreamMarker::Concatenate => self.concat_next = !self.tokens.is_empty(),
            StreamMarker::Space => {
                if let Some(last) = self.tokens.last_mut() {
                    last.flag = true;
                }
            }
        }
    }
    pub fn push_range(&mut self, range: &[Token]) {
        for tok in range {
            self.push_token(tok.clone());
        }
        self.concat_next = false; // cancel concatenation for an empty range
    }
    /// Rendered text (condition evaluation / output).
    pub fn str(&self) -> String {
        let mut out = String::with_capacity(self.tokens.len() * 7);
        for tok in &self.tokens {
            out.push_str(&tok.text);
            if tok.flag {
                out.push(' ');
            }
        }
        out
    }
    pub fn iter(&self) -> TokenStreamIter<'_> {
        TokenStreamIter { stream: self, index: if self.tokens.is_empty() { None } else { Some(0) } }
    }
}

/// Iterator wrapper with the same interface as a token.
#[derive(Debug, Clone, Copy)]
pub struct TokenStreamIter<'a> {
    pub stream: &'a TokenStream,
    pub index: Option<usize>,
}

impl<'a> TokenStreamIter<'a> {
    pub fn is_valid(&self) -> bool {
        self.index.is_some()
    }
    pub fn token(&self) -> Option<&'a Token> {
        self.index.and_then(|i| self.stream.tokens.get(i))
    }
    pub fn ty(&self) -> TokenType {
        self.token().map(|t| t.ty).unwrap_or(TokenType::Invalid)
    }
    pub fn text(&self) -> &str {
        self.token().map(|t| t.text.as_str()).unwrap_or("")
    }
    pub fn next(&self) -> Self {
        match self.index {
            Some(i) if i + 1 < self.stream.tokens.len() => Self { stream: self.stream, index: Some(i + 1) },
            _ => Self { stream: self.stream, index: None },
        }
    }
    pub fn prev(&self) -> Self {
        match self.index {
            Some(i) if i > 0 => Self { stream: self.stream, index: Some(i - 1) },
            _ => Self { stream: self.stream, index: None },
        }
    }
}

/// Simple output string builder.
#[derive(Debug, Default)]
pub struct OutputStream {
    pub result: String,
}

impl OutputStream {
    pub fn push_str(&mut self, s: &str) {
        self.result.push_str(s);
    }
    pub fn push_stream(&mut self, src: &TokenStream) {
        for tok in &src.tokens {
            self.result.push_str(&tok.text);
            if tok.flag {
                self.result.push(' ');
            }
        }
    }
    pub fn push_token(&mut self, tok: &Token) {
        self.result.push_str(&tok.text);
        if tok.flag {
            self.result.push(' ');
        }
    }
}

/// Pool of reusable token streams (allocation avoidance upstream).
#[derive(Debug, Default)]
pub struct TokenStreamPool {
    pool: Vec<TokenStream>,
    free_indices: Vec<usize>,
    pub allocated: usize,
    pub used: usize,
}

impl TokenStreamPool {
    pub fn alloc(&mut self) -> usize {
        self.used += 1;
        if let Some(idx) = self.free_indices.pop() {
            self.pool[idx].clear();
            idx
        } else {
            self.allocated += 1;
            self.pool.push(TokenStream::new());
            self.pool.len() - 1
        }
    }
    pub fn free(&mut self, idx: usize) {
        self.free_indices.push(idx);
    }
    pub fn get_mut(&mut self, idx: usize) -> &mut TokenStream {
        &mut self.pool[idx]
    }
}

/// A parsed macro definition.
#[derive(Debug, Clone)]
pub struct Macro {
    pub name: String,
    /// `None` for object-like, `Some(params)` for function-like (`...` is
    /// stored as `__VA_ARGS__`).
    pub params: Option<Vec<String>>,
    pub definition: TokenStream,
    pub contains_concat: bool,
    /// Raw text following the macro name, for external-define export.
    pub raw_definition: String,
}

impl Macro {
    pub fn is_function(&self) -> bool {
        self.params.is_some()
    }
    pub fn is_empty(&self) -> bool {
        self.definition.tokens.is_empty()
    }
}

/// Error sink stand-in (line + message).
#[derive(Debug, Default, Clone)]
pub struct ErrorHandler {
    pub errors: Vec<(u32, String)>,
}

impl ErrorHandler {
    pub fn report(&mut self, line: u32, message: impl Into<String>) {
        self.errors.push((line, message.into()));
    }
    pub fn has_error(&self) -> bool {
        !self.errors.is_empty()
    }
}

#[derive(Debug, Clone, Copy)]
struct ConditionalFrame {
    parent_active: bool,
    branch_taken: bool,
    active: bool,
    seen_else: bool,
    start_line: u32,
}

/// The preprocessor proper.
pub struct Preprocessor {
    defines: HashMap<String, Macro>,
    enabled_macros: HashSet<String>,
    visited_macros: Vec<String>,
    pub stream_pool: TokenStreamPool,
}

impl Default for Preprocessor {
    fn default() -> Self {
        Self::new()
    }
}

impl Preprocessor {
    pub fn new() -> Self {
        Self {
            defines: HashMap::with_capacity(DEFINES_RESERVE),
            enabled_macros: HashSet::new(),
            visited_macros: Vec::new(),
            stream_pool: TokenStreamPool::default(),
        }
    }

    fn lookup_macro(&self, name: &str) -> Option<&Macro> {
        if self.enabled_macros.contains(name) {
            self.defines.get(name)
        } else {
            None
        }
    }

    /// Parse macro parameters starting just after `(`; returns params and the
    /// index just past `)`. `...` becomes `__VA_ARGS__`.
    fn parse_macro_params(tokens: &[Token], mut i: usize) -> (Vec<String>, usize) {
        let mut params = Vec::new();
        while i < tokens.len() {
            let tok = &tokens[i];
            if tok.ty == TokenType::Backslash {
                i += 2; // line continuation
                continue;
            }
            if tok.ty == TokenType::ParClose {
                return (params, i + 1);
            }
            if tok.ty == TokenType::Comma {
                i += 1;
                continue;
            }
            params.push(if tok.text == "..." { "__VA_ARGS__".to_string() } else { tok.text.clone() });
            i += 1;
        }
        (params, i)
    }

    /// Parse a macro body until end of directive; `##` becomes a hash token
    /// and sets `contains_concat`; a lone `#` reports stringify unsupported.
    fn parse_macro_definition(
        tokens: &[Token],
        errors: &mut ErrorHandler,
        line: u32,
    ) -> (TokenStream, bool) {
        let mut definition = TokenStream::new();
        let mut contains_concat = false;
        let mut i = 0;
        while i < tokens.len() {
            let tok = &tokens[i];
            if tok.ty == TokenType::Backslash {
                definition.push_marker(StreamMarker::Space);
                i += 2;
                continue;
            }
            if tok.ty == TokenType::DoubleHash {
                definition.push_token(Token::new("#", TokenType::Hash));
                contains_concat = true;
                i += 1;
                continue;
            }
            if tok.ty == TokenType::Hash {
                errors.report(line, "Stringify operator is not supported.");
            }
            definition.push_token(tok.clone());
            i += 1;
        }
        (definition, contains_concat)
    }

    /// Register a `#define` given the directive text after `#define`.
    fn define_macro(&mut self, rest: &str, line: u32, errors: &mut ErrorHandler) {
        // Callers pass the text after the `define` keyword, leading
        // whitespace included; `raw_definition` below slices by name
        // length, so the name must start at offset 0.
        let rest = rest.trim_start();
        let mut ids = IdentifierMap::new();
        let tokens = lex(rest, &mut ids);
        let Some(name_tok) = tokens.first() else {
            errors.report(line, "#define expects an identifier.");
            return;
        };
        if name_tok.ty != TokenType::Word {
            errors.report(line, "#define expects an identifier.");
            return;
        }
        let name = name_tok.text.clone();
        // Function-like only when '(' directly follows the name (no space).
        let is_function = tokens.get(1).map(|t| t.ty) == Some(TokenType::ParOpen) && !name_tok.flag;
        let (params, body_start) = if is_function {
            let (p, next) = Self::parse_macro_params(&tokens, 2);
            (Some(p), next)
        } else {
            (None, 1)
        };
        let (definition, contains_concat) =
            Self::parse_macro_definition(&tokens[body_start.min(tokens.len())..], errors, line);
        let raw_definition = rest[name.len()..].trim().to_string();
        self.enabled_macros.insert(name.clone());
        self.defines.insert(
            name.clone(),
            Macro { name, params, definition, contains_concat, raw_definition },
        );
    }

    fn undefine_macro(
        &mut self,
        rest: &str,
        line: u32,
        errors: &mut ErrorHandler,
        external: &mut HashMap<String, String>,
    ) {
        let mut ids = IdentifierMap::new();
        let tokens = lex(rest, &mut ids);
        match tokens.first() {
            Some(tok) if tok.ty == TokenType::Word => {
                self.enabled_macros.remove(&tok.text);
                self.defines.remove(&tok.text);
                external.remove(&tok.text);
            }
            _ => errors.report(line, "#undef expects an identifier."),
        }
    }

    /// Write still-defined macros back to the external map.
    fn export_macro_definitions(&self, external: &mut HashMap<String, String>) {
        external.clear();
        for (name, mac) in &self.defines {
            external.insert(name.clone(), mac.raw_definition.trim().to_string());
        }
    }

    /// Split invocation arguments; `tok` is just past `(`. Returns the
    /// argument token ranges and the index just past the matching `)`, or
    /// `None` on a missing/too-many-arguments error (cancel expansion).
    fn parse_macro_args(
        &self,
        params: &[String],
        tokens: &[Token],
        mut i: usize,
    ) -> Option<(Vec<Vec<Token>>, usize)> {
        let mut args: Vec<Vec<Token>> = Vec::new();
        if params.is_empty() {
            // Skip to the closing parenthesis.
            let mut depth = 1i32;
            while i < tokens.len() {
                match tokens[i].ty {
                    TokenType::ParOpen => depth += 1,
                    TokenType::ParClose => {
                        depth -= 1;
                        if depth == 0 {
                            return Some((args, i + 1));
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            return None;
        }
        for (pi, param) in params.iter().enumerate() {
            let variadic = param == "__VA_ARGS__";
            let mut arg = Vec::new();
            let mut depth = 1i32;
            loop {
                if i >= tokens.len() {
                    return None; // missing closing parenthesis
                }
                let tok = &tokens[i];
                match tok.ty {
                    TokenType::ParOpen => depth += 1,
                    TokenType::ParClose => {
                        depth -= 1;
                        if depth == 0 {
                            i += 1;
                            args.push(arg);
                            if pi + 1 != params.len() {
                                return None;
                            }
                            return Some((args, i));
                        }
                    }
                    TokenType::Comma if depth == 1 && !variadic => {
                        i += 1;
                        break;
                    }
                    _ => {}
                }
                arg.push(tok.clone());
                i += 1;
            }
            args.push(arg);
        }
        // After the last parameter the next token must be ')'.
        if tokens.get(i).map(|t| t.ty) == Some(TokenType::ParClose) {
            Some((args, i + 1))
        } else {
            None // too many arguments
        }
    }

    /// Substitute parameters into a macro body. Arguments adjacent to `##`
    /// are inserted unexpanded; others are expanded first.
    fn expand_macro_args(&mut self, mac: &Macro, args: &[Vec<Token>]) -> TokenStream {
        let mut out = TokenStream::new();
        let params: &[String] = mac.params.as_deref().unwrap_or(&[]);
        let body = &mac.definition.tokens;
        for (idx, tok) in body.iter().enumerate() {
            if tok.ty == TokenType::Hash {
                out.push_marker(StreamMarker::Concatenate);
                continue;
            }
            if tok.ty == TokenType::Word {
                if let Some(arg_id) = params.iter().position(|p| p == &tok.text) {
                    if let Some(arg) = args.get(arg_id) {
                        let adjacent_hash = (idx > 0 && body[idx - 1].ty == TokenType::Hash)
                            || body.get(idx + 1).map(|t| t.ty) == Some(TokenType::Hash);
                        if adjacent_hash {
                            out.push_range(arg);
                        } else {
                            let expanded = self.expand_tokens(arg);
                            out.push_stream(&expanded);
                        }
                        if tok.flag {
                            out.push_marker(StreamMarker::Space);
                        }
                        continue;
                    }
                }
            }
            out.push_token(tok.clone());
        }
        out
    }

    /// Expand one macro invocation at `tokens[i]`; returns replacement and
    /// the index just past the invocation.
    fn expand_macro(&mut self, tokens: &[Token], i: usize, mac: Macro) -> (TokenStream, usize) {
        if self.visited_macros.contains(&mac.name) {
            // Recursion (blue paint): do not expand.
            let mut out = TokenStream::new();
            out.push_token(tokens[i].clone());
            return (out, i + 1);
        }
        let mut end = i + 1;
        let mut args: Vec<Vec<Token>> = Vec::new();
        if mac.is_function() {
            if tokens.get(i + 1).map(|t| t.ty) != Some(TokenType::ParOpen) {
                let mut out = TokenStream::new();
                out.push_token(tokens[i].clone());
                return (out, i + 1);
            }
            match self.parse_macro_args(mac.params.as_deref().unwrap_or(&[]), tokens, i + 2) {
                Some((parsed, next)) => {
                    args = parsed;
                    end = next;
                }
                None => {
                    let mut out = TokenStream::new();
                    out.push_token(tokens[i].clone());
                    return (out, i + 1);
                }
            }
        }
        if mac.is_empty() {
            return (TokenStream::new(), end);
        }
        let substituted = if !mac.is_function() && !mac.contains_concat {
            mac.definition.clone()
        } else {
            self.expand_macro_args(&mac, &args)
        };
        self.visited_macros.push(mac.name.clone());
        let mut result = self.expand_tokens(&substituted.tokens);
        self.visited_macros.pop();
        if tokens.get(end - 1).map(|t| t.flag).unwrap_or(false) {
            result.push_marker(StreamMarker::Space);
        }
        (result, end)
    }

    /// Expand all macro invocations in a token range.
    pub fn expand_tokens(&mut self, tokens: &[Token]) -> TokenStream {
        let mut out = TokenStream::new();
        let mut i = 0;
        while i < tokens.len() {
            let tok = &tokens[i];
            if tok.ty == TokenType::Word {
                if let Some(mac) = self.lookup_macro(&tok.text).cloned() {
                    let (replacement, next) = self.expand_macro(tokens, i, mac);
                    out.push_stream(&replacement);
                    i = next;
                    continue;
                }
            }
            out.push_token(tok.clone());
            i += 1;
        }
        out
    }

    /// Candidate token indices that may expand (enabled-macro coarse check).
    pub fn gather_candidates(&self, tokens: &[Token]) -> Vec<usize> {
        tokens
            .iter()
            .enumerate()
            .filter(|(_, t)| t.ty == TokenType::Word && self.enabled_macros.contains(&t.text))
            .map(|(i, _)| i)
            .collect()
    }

    /// Expand a `#if` expression: macros, `defined X` / `defined(X)`, and
    /// remaining identifiers become `0`.
    fn expand_expression(&mut self, tokens: &[Token], line: u32, errors: &mut ErrorHandler) -> TokenStream {
        let mut out = TokenStream::new();
        let mut i = 0;
        while i < tokens.len() {
            let tok = &tokens[i];
            if tok.is_word("defined") {
                let mut j = i + 1;
                let is_function = tokens.get(j).map(|t| t.ty) == Some(TokenType::ParOpen);
                if is_function {
                    j += 1;
                }
                match tokens.get(j) {
                    Some(name) if name.ty == TokenType::Word => {
                        out.push_marker(if self.defines.contains_key(&name.text) {
                            StreamMarker::True
                        } else {
                            StreamMarker::False
                        });
                        j += 1;
                    }
                    _ => {
                        errors.report(line, "'defined' expects an identifier.");
                        out.push_marker(StreamMarker::False);
                    }
                }
                if is_function && tokens.get(j).map(|t| t.ty) == Some(TokenType::ParClose) {
                    j += 1;
                }
                i = j;
                continue;
            }
            if tok.ty == TokenType::Word {
                if let Some(mac) = self.lookup_macro(&tok.text).cloned() {
                    let (replacement, next) = self.expand_macro(tokens, i, mac);
                    out.push_stream(&replacement);
                    i = next;
                    continue;
                }
                out.push_marker(StreamMarker::False); // substitution failure -> 0
                i += 1;
                continue;
            }
            out.push_token(tok.clone());
            i += 1;
        }
        out
    }

    fn evaluate_condition(
        &mut self,
        ty: DirectiveType,
        rest: &str,
        line: u32,
        errors: &mut ErrorHandler,
    ) -> bool {
        match ty {
            DirectiveType::Else => true,
            DirectiveType::Ifdef => self.defines.contains_key(rest.trim()),
            DirectiveType::Ifndef => !self.defines.contains_key(rest.trim()),
            DirectiveType::If | DirectiveType::Elif => {
                let mut ids = IdentifierMap::new();
                let tokens = lex(rest, &mut ids);
                let expanded = self.expand_expression(&tokens, line, errors);
                if expanded.tokens.len() == 1 {
                    match expanded.tokens[0].text.as_str() {
                        "0" => return false,
                        "1" => return true,
                        _ => {}
                    }
                }
                match eval_integer_expression(&expanded.str()) {
                    Ok(v) => v != 0,
                    Err(_) => {
                        errors.report(line, "Invalid condition expression.");
                        false
                    }
                }
            }
            _ => true,
        }
    }

    /// Run the preprocessor over `source`.
    pub fn preprocess(
        &mut self,
        source: &str,
        external: &mut HashMap<String, String>,
        errors: &mut ErrorHandler,
    ) -> String {
        // Import external defines as if prepended `#define` directives.
        let external_source = build_external_defines_source(external);
        for line in external_source.lines() {
            if let Some(rest) = line.strip_prefix("#define ") {
                self.define_macro(rest, 1, errors);
            }
        }

        let mut out = OutputStream::default();
        let mut stack: Vec<ConditionalFrame> = Vec::new();
        let physical: Vec<&str> = source.split_inclusive('\n').collect();
        let mut idx = 0usize;
        let mut chunk = String::new();
        let active = |stack: &[ConditionalFrame]| stack.last().map(|f| f.active).unwrap_or(true);

        while idx < physical.len() {
            // Join backslash-continued directive lines.
            let start_line = (idx + 1) as u32;
            let mut logical = physical[idx].to_string();
            let mut consumed = 1usize;
            if logical.trim_start().starts_with('#') {
                while logical.trim_end_matches(['\n', '\r']).ends_with('\\')
                    && idx + consumed < physical.len()
                {
                    logical.push_str(physical[idx + consumed]);
                    consumed += 1;
                }
            }
            let trimmed = logical.trim_start();
            if !trimmed.starts_with('#') {
                if active(&stack) {
                    chunk.push_str(&logical);
                } else {
                    chunk.push('\n');
                }
                idx += 1;
                continue;
            }
            // Directive: flush pending code first.
            if !chunk.is_empty() {
                let mut ids = IdentifierMap::new();
                let tokens = lex(&chunk, &mut ids);
                out.push_stream(&self.expand_tokens(&tokens));
                chunk.clear();
            }
            let after_hash = trimmed[1..].trim_start();
            let keyword_end = after_hash
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(after_hash.len());
            let keyword = &after_hash[..keyword_end];
            let rest = after_hash[keyword_end..].trim_end_matches(['\n', '\r']);
            let ty = DirectiveType::from_keyword(keyword);
            let erase = |out: &mut OutputStream| {
                for _ in 0..consumed {
                    out.push_str("\n");
                }
            };
            match ty {
                DirectiveType::If | DirectiveType::Ifdef | DirectiveType::Ifndef => {
                    let parent = active(&stack);
                    let cond = parent && self.evaluate_condition(ty, rest, start_line, errors);
                    stack.push(ConditionalFrame {
                        parent_active: parent,
                        branch_taken: cond,
                        active: cond,
                        seen_else: false,
                        start_line,
                    });
                    erase(&mut out);
                }
                DirectiveType::Elif => {
                    if let Some(frame) = stack.last_mut() {
                        if frame.seen_else || !frame.parent_active || frame.branch_taken {
                            frame.active = false;
                        } else {
                            let cond = self.evaluate_condition(ty, rest, start_line, errors);
                            frame.active = cond;
                            frame.branch_taken = cond;
                        }
                    }
                    erase(&mut out);
                }
                DirectiveType::Else => {
                    if let Some(frame) = stack.last_mut() {
                        frame.active = frame.parent_active && !frame.branch_taken;
                        frame.branch_taken = true;
                        frame.seen_else = true;
                    }
                    erase(&mut out);
                }
                DirectiveType::Endif => {
                    if stack.pop().is_none() {
                        errors.report(start_line, "Missing matching #endif.");
                    }
                    erase(&mut out);
                }
                DirectiveType::Define => {
                    if active(&stack) {
                        // Body may contain continuations; keep them for the
                        // body parser, which skips backslash-newline.
                        self.define_macro(rest, start_line, errors);
                    }
                    erase(&mut out);
                }
                DirectiveType::Undef => {
                    if active(&stack) {
                        self.undefine_macro(rest, start_line, errors, external);
                    }
                    erase(&mut out);
                }
                DirectiveType::Pragma | DirectiveType::Other => {
                    // Unsupported directives are left untouched.
                    if active(&stack) {
                        out.push_str(&logical);
                    } else {
                        erase(&mut out);
                    }
                }
            }
            idx += consumed;
        }
        if !chunk.is_empty() {
            let mut ids = IdentifierMap::new();
            let tokens = lex(&chunk, &mut ids);
            out.push_stream(&self.expand_tokens(&tokens));
        }
        for frame in &stack {
            errors.report(frame.start_line, "Missing matching #endif.");
        }
        self.export_macro_definitions(external);
        out.result
    }
}

/// Build a `#define` line per external macro, sanitising stray newlines
/// (line continuations are kept) and keeping `(` glued to the name for
/// function-like macros.
pub fn build_external_defines_source(external: &HashMap<String, String>) -> String {
    let mut names: Vec<&String> = external.keys().collect();
    names.sort();
    let mut source = String::new();
    for name in names {
        let definition = &external[name];
        source.push_str("#define ");
        source.push_str(name);
        let mut sanitized = String::with_capacity(definition.len());
        for (i, c) in definition.chars().enumerate() {
            if c == '\n' && (i == 0 || !definition[..i].ends_with('\\')) {
                sanitized.push(' ');
            } else {
                sanitized.push(c);
            }
        }
        if !sanitized.starts_with('(') {
            source.push(' ');
        }
        source.push_str(&sanitized);
        source.push('\n');
    }
    source
}

/// Interface function declared in `preprocessor.hh`.
pub fn preprocess(
    source: &str,
    external_defines: &mut HashMap<String, String>,
    error_handler: &mut ErrorHandler,
) -> String {
    debug_assert!(!source.contains("//") && !source.contains("/*"));
    if source.is_empty() {
        return String::new();
    }
    Preprocessor::new().preprocess(source, external_defines, error_handler)
}

/// Integer expression evaluator for `#if` (stand-in for `ExpressionParser`):
/// ternary, logical, bitwise, equality, relational, shift, additive,
/// multiplicative, unary, parentheses, decimal/hex/octal literals with
/// suffixes. Division by zero is an error.
pub fn eval_integer_expression(expr: &str) -> Result<i64, String> {
    let mut ids = IdentifierMap::new();
    let tokens: Vec<Token> = lex(expr, &mut ids)
        .into_iter()
        .filter(|t| t.ty != TokenType::NewLine)
        .collect();
    let mut parser = ExprParser { tokens, pos: 0 };
    let value = parser.parse_ternary()?;
    if parser.pos != parser.tokens.len() {
        return Err("trailing tokens".to_string());
    }
    Ok(value)
}

struct ExprParser {
    tokens: Vec<Token>,
    pos: usize,
}

impl ExprParser {
    fn peek(&self) -> Option<&str> {
        self.tokens.get(self.pos).map(|t| t.text.as_str())
    }
    fn eat(&mut self, text: &str) -> bool {
        if self.peek() == Some(text) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn parse_ternary(&mut self) -> Result<i64, String> {
        let cond = self.parse_logical_or()?;
        if self.eat("?") {
            let then = self.parse_ternary()?;
            if !self.eat(":") {
                return Err("expected ':'".to_string());
            }
            let otherwise = self.parse_ternary()?;
            Ok(if cond != 0 { then } else { otherwise })
        } else {
            Ok(cond)
        }
    }
    fn parse_logical_or(&mut self) -> Result<i64, String> {
        let mut v = self.parse_logical_and()?;
        while self.eat("||") {
            let r = self.parse_logical_and()?;
            v = ((v != 0) || (r != 0)) as i64;
        }
        Ok(v)
    }
    fn parse_logical_and(&mut self) -> Result<i64, String> {
        let mut v = self.parse_bit_or()?;
        while self.eat("&&") {
            let r = self.parse_bit_or()?;
            v = ((v != 0) && (r != 0)) as i64;
        }
        Ok(v)
    }
    fn parse_bit_or(&mut self) -> Result<i64, String> {
        let mut v = self.parse_bit_xor()?;
        while self.eat("|") {
            v |= self.parse_bit_xor()?;
        }
        Ok(v)
    }
    fn parse_bit_xor(&mut self) -> Result<i64, String> {
        let mut v = self.parse_bit_and()?;
        while self.eat("^") {
            v ^= self.parse_bit_and()?;
        }
        Ok(v)
    }
    fn parse_bit_and(&mut self) -> Result<i64, String> {
        let mut v = self.parse_equality()?;
        while self.eat("&") {
            v &= self.parse_equality()?;
        }
        Ok(v)
    }
    fn parse_equality(&mut self) -> Result<i64, String> {
        let mut v = self.parse_relational()?;
        loop {
            if self.eat("==") {
                v = (v == self.parse_relational()?) as i64;
            } else if self.eat("!=") {
                v = (v != self.parse_relational()?) as i64;
            } else {
                return Ok(v);
            }
        }
    }
    fn parse_relational(&mut self) -> Result<i64, String> {
        let mut v = self.parse_shift()?;
        loop {
            if self.eat("<=") {
                v = (v <= self.parse_shift()?) as i64;
            } else if self.eat(">=") {
                v = (v >= self.parse_shift()?) as i64;
            } else if self.eat("<") {
                v = (v < self.parse_shift()?) as i64;
            } else if self.eat(">") {
                v = (v > self.parse_shift()?) as i64;
            } else {
                return Ok(v);
            }
        }
    }
    fn parse_shift(&mut self) -> Result<i64, String> {
        let mut v = self.parse_additive()?;
        loop {
            if self.eat("<<") {
                v <<= self.parse_additive()?;
            } else if self.eat(">>") {
                v >>= self.parse_additive()?;
            } else {
                return Ok(v);
            }
        }
    }
    fn parse_additive(&mut self) -> Result<i64, String> {
        let mut v = self.parse_multiplicative()?;
        loop {
            if self.eat("+") {
                v += self.parse_multiplicative()?;
            } else if self.eat("-") {
                v -= self.parse_multiplicative()?;
            } else {
                return Ok(v);
            }
        }
    }
    fn parse_multiplicative(&mut self) -> Result<i64, String> {
        let mut v = self.parse_unary()?;
        loop {
            if self.eat("*") {
                v *= self.parse_unary()?;
            } else if self.eat("/") {
                let r = self.parse_unary()?;
                if r == 0 {
                    return Err("division by zero".to_string());
                }
                v /= r;
            } else if self.eat("%") {
                let r = self.parse_unary()?;
                if r == 0 {
                    return Err("division by zero".to_string());
                }
                v %= r;
            } else {
                return Ok(v);
            }
        }
    }
    fn parse_unary(&mut self) -> Result<i64, String> {
        if self.eat("!") {
            Ok((self.parse_unary()? == 0) as i64)
        } else if self.eat("~") {
            Ok(!self.parse_unary()?)
        } else if self.eat("-") {
            Ok(-self.parse_unary()?)
        } else if self.eat("+") {
            self.parse_unary()
        } else {
            self.parse_primary()
        }
    }
    fn parse_primary(&mut self) -> Result<i64, String> {
        let tok = self.tokens.get(self.pos).cloned().ok_or("unexpected end")?;
        self.pos += 1;
        if tok.text == "(" {
            let v = self.parse_ternary()?;
            if !self.eat(")") {
                return Err("expected ')'".to_string());
            }
            return Ok(v);
        }
        if tok.ty != TokenType::Number {
            return Err(format!("unexpected token {}", tok.text));
        }
        let text = tok.text.trim_end_matches(['u', 'U', 'l', 'L']);
        if let Some(hex) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
            i64::from_str_radix(hex, 16).map_err(|e| e.to_string())
        } else if text.len() > 1 && text.starts_with('0') {
            i64::from_str_radix(&text[1..], 8).map_err(|e| e.to_string())
        } else {
            text.parse::<i64>().map_err(|e| e.to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(src: &str) -> (String, HashMap<String, String>, ErrorHandler) {
        let mut defines = HashMap::new();
        let mut errors = ErrorHandler::default();
        let out = preprocess(src, &mut defines, &mut errors);
        (out, defines, errors)
    }

    #[test]
    fn object_and_function_macros() {
        let (out, defines, errors) =
            run("#define N 2\n#define ADD(a, b) ((a) + (b))\nint x = ADD(N, 3);\n");
        assert!(!errors.has_error(), "{:?}", errors.errors);
        assert!(out.contains("((2) + (3))"), "{out}");
        assert_eq!(defines.get("N").map(String::as_str), Some("2"));
    }

    #[test]
    fn conditionals_and_defined() {
        let (out, _, errors) = run(
            "#define A 1\n#if defined(A) && A == 1\nint yes;\n#else\nint no;\n#endif\n#ifdef B\nint b;\n#elif 1\nint elif;\n#endif\n",
        );
        assert!(!errors.has_error(), "{:?}", errors.errors);
        assert!(out.contains("int yes;") && !out.contains("int no;"));
        assert!(out.contains("int elif;") && !out.contains("int b;"));
    }

    #[test]
    fn paste_variadic_and_recursion_guard() {
        let (out, _, _) = run(
            "#define CAT(a, b) a##b\n#define LOG(...) f(__VA_ARGS__)\n#define SELF SELF\nint CAT(he, llo);\nLOG(1, 2);\nSELF;\n",
        );
        assert!(out.contains("hello"), "{out}");
        assert!(out.contains("f(1, 2)"), "{out}");
        assert!(out.contains("SELF;"), "{out}");
    }

    #[test]
    fn undef_and_external_round_trip() {
        let mut defines = HashMap::from([("EXT".to_string(), "7".to_string())]);
        let mut errors = ErrorHandler::default();
        let out = preprocess("int a = EXT;\n#undef EXT\n#define LOCAL 9\n", &mut defines, &mut errors);
        assert!(out.contains("int a = 7;"), "{out}");
        assert!(!defines.contains_key("EXT"));
        assert_eq!(defines.get("LOCAL").map(String::as_str), Some("9"));
    }

    #[test]
    fn untouched_directives_and_errors() {
        let (out, _, errors) = run("#include \"a.hh\"\n#pragma once\n#if 1\nint x;\n");
        assert!(out.contains("#include \"a.hh\""));
        assert!(out.contains("#pragma once"));
        assert!(errors.errors.iter().any(|(_, m)| m == "Missing matching #endif."));
        let (_, _, errors) = run("#define 1x 2\n#define S(x) #x\n");
        assert!(errors.errors.iter().any(|(_, m)| m == "#define expects an identifier."));
        assert!(errors.errors.iter().any(|(_, m)| m.contains("Stringify")));
    }

    #[test]
    fn expression_precedence() {
        assert_eq!(eval_integer_expression("1 + 2 << 2"), Ok(12));
        assert_eq!(eval_integer_expression("0 || 1 && 0"), Ok(0));
        assert_eq!(eval_integer_expression("1 ? 2 : 3"), Ok(2));
        assert_eq!(eval_integer_expression("0x10 + 010"), Ok(24));
    }

    #[test]
    fn lexer_lines_and_directives() {
        let lex = AtomicLexer::new("#define A 1\nint x;\n");
        assert_eq!(lex.directive_lines, vec![0]);
        assert!(lex.line_count() >= 2);
        assert_eq!(DIRECTIVE_KEYWORDS.len(), 9);
    }
}
