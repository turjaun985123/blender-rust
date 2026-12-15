//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/token.hh`.
//!
//! Self-contained; not module-wired. Written, not run (write-only
//! program). The token buffer is a local stand-in for the lexer buffer
//! in the sibling token-stream file; scope lookup returns an index
//! placeholder because the scope tree lives outside this file.

use std::rc::Rc;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/token.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 318;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: Token navigation/text/position helpers and lexit to_str table mirrored; scope()/attribute scopes return placeholder indices, buffer is a local stand-in";

/// Token categories. Single-character punctuation keeps its character,
/// matching the upstream default arm of `to_str`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TokenType {
    Word,
    Number,
    Delete,
    Default,
    TemplateOpen,
    TemplateClose,
    NewLine,
    LogicalAnd,
    Break,
    Const,
    Constexpr,
    Do,
    Decrement,
    NotEqual,
    Equal,
    LShift,
    RShift,
    For,
    While,
    LogicalOr,
    GEqual,
    Switch,
    Case,
    If,
    Else,
    Elif,
    Endif,
    Ifdef,
    Ifndef,
    Inline,
    LEqual,
    Static,
    Enum,
    Namespace,
    Define,
    Union,
    Continue,
    Line,
    Increment,
    Pragma,
    DoubleHash,
    Return,
    Struct,
    Class,
    Template,
    Typename,
    This,
    Using,
    Undef,
    Private,
    Protected,
    Public,
    Invalid,
    Deref,
    SemiColon,
    Char(char),
}

impl TokenType {
    pub fn from_char(c: char) -> Self {
        match c {
            ';' => TokenType::SemiColon,
            '<' => TokenType::TemplateOpen,
            '>' => TokenType::TemplateClose,
            _ => TokenType::Char(c),
        }
    }
}

/// Printable name/spelling of a token type, mirroring `lexit::to_str`.
pub fn to_str(token_type: TokenType) -> String {
    use TokenType::*;
    let s = match token_type {
        Word => "Word",
        Number => "Number",
        Delete => "delete",
        Default => "default",
        TemplateOpen => "<",
        TemplateClose => ">",
        NewLine => "NewLine",
        LogicalAnd => "&&",
        Break => "break",
        Const => "const",
        Constexpr => "constexpr",
        Do => "do",
        Decrement => "decrement",
        NotEqual => "!=",
        Equal => "==",
        LShift => "<<",
        RShift => ">>",
        For => "for",
        While => "while",
        LogicalOr => "||",
        GEqual => ">=",
        Switch => "switch",
        Case => "case",
        If => "if",
        Else => "else",
        Elif => "elif",
        Endif => "endif",
        Ifdef => "ifdef",
        Ifndef => "ifndef",
        Inline => "inline",
        LEqual => "<=",
        Static => "static",
        Enum => "enum",
        Namespace => "namespace",
        Define => "define",
        Union => "union",
        Continue => "continue",
        Line => "line",
        Increment => "++",
        Pragma => "pragma",
        DoubleHash => "##",
        Return => "return",
        Struct => "struct",
        Class => "class",
        Template => "template",
        Typename => "typename",
        This => "this",
        Using => "using",
        Undef => "undef",
        Private => "private",
        Protected => "protected",
        Public => "public",
        Invalid => "EOF",
        Deref => "->",
        SemiColon => ";",
        Char(c) => return c.to_string(),
    };
    s.to_string()
}

/// Keyword lookup used when classifying word tokens.
pub fn keyword_type(word: &str) -> Option<TokenType> {
    use TokenType::*;
    Some(match word {
        "delete" => Delete,
        "default" => Default,
        "break" => Break,
        "const" => Const,
        "constexpr" => Constexpr,
        "do" => Do,
        "for" => For,
        "while" => While,
        "switch" => Switch,
        "case" => Case,
        "if" => If,
        "else" => Else,
        "elif" => Elif,
        "endif" => Endif,
        "ifdef" => Ifdef,
        "ifndef" => Ifndef,
        "inline" => Inline,
        "static" => Static,
        "enum" => Enum,
        "namespace" => Namespace,
        "define" => Define,
        "union" => Union,
        "continue" => Continue,
        "line" => Line,
        "pragma" => Pragma,
        "return" => Return,
        "struct" => Struct,
        "class" => Class,
        "template" => Template,
        "typename" => Typename,
        "this" => This,
        "using" => Using,
        "undef" => Undef,
        "private" => Private,
        "protected" => Protected,
        "public" => Public,
        _ => return None,
    })
}

/// Stand-in token buffer: source text plus per-token offsets/types.
/// `offsets[i]` is the byte start (including leading whitespace is
/// tracked separately in `offsets_end` as the last non-whitespace end).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TokenBuffer {
    pub source: String,
    pub offsets: Vec<usize>,
    pub offsets_end: Vec<usize>,
    pub types: Vec<TokenType>,
    /// Scope index per token, when a parser filled it in.
    pub token_scope: Vec<i64>,
}

impl TokenBuffer {
    pub fn new(source: String) -> Self {
        Self { source, ..Default::default() }
    }
    pub fn push(&mut self, start: usize, end: usize, token_type: TokenType) {
        self.offsets.push(start);
        self.offsets_end.push(end);
        self.types.push(token_type);
        self.token_scope.push(-1);
    }
    pub fn size(&self) -> usize {
        self.types.len()
    }
    pub fn is_empty(&self) -> bool {
        self.types.is_empty()
    }
}

/// Semantic token: a buffer plus an index. Index -1 (or out of range)
/// is the invalid token and never causes invalid behavior.
#[derive(Debug, Clone)]
pub struct Token {
    pub buffer: Rc<TokenBuffer>,
    pub index: i64,
}

impl Token {
    pub fn new(buffer: Rc<TokenBuffer>, index: i64) -> Self {
        Self { buffer, index }
    }

    /// Create an invalid token bound to a buffer.
    pub fn invalid(buffer: Rc<TokenBuffer>) -> Self {
        Self { buffer, index: -1 }
    }

    pub fn is_valid(&self) -> bool {
        self.index >= 0 && (self.index as usize) < self.buffer.size()
    }

    pub fn is_invalid(&self) -> bool {
        !self.is_valid()
    }

    pub fn prev(&self, i: i64) -> Token {
        Token::new(self.buffer.clone(), self.index - i)
    }

    pub fn next(&self, i: i64) -> Token {
        Token::new(self.buffer.clone(), self.index + i)
    }

    pub fn find_next(&self, token_type: TokenType) -> Token {
        let mut tok = self.next(1);
        while tok.is_valid() && tok.token_type() != token_type {
            tok = tok.next(1);
        }
        tok
    }

    /// Start of the namespace identifier if this token is part of one.
    pub fn namespace_start(&self) -> Token {
        if self.token_type() != TokenType::Word {
            return self.clone();
        }
        let mut tok = self.clone();
        while tok.is_valid() {
            if tok.prev(1).eq_char(':') && tok.prev(2).eq_char(':') {
                tok = tok.prev(3);
            } else {
                return tok;
            }
        }
        tok
    }

    /// For a word, the name including prefix namespaces if present.
    pub fn full_symbol_name(&self) -> String {
        if self.is_invalid() {
            return String::new();
        }
        let start = self.namespace_start().str_index_start();
        let end = self.str_index_last_no_whitespace();
        if end < start || end >= self.buffer.source.len() {
            return String::new();
        }
        self.buffer.source[start..=end].to_string()
    }

    /// Index of the scope containing this token, or -1. The scope tree
    /// itself is built by the parser in the sibling file.
    pub fn scope_index(&self) -> i64 {
        if self.is_invalid() {
            -1
        } else {
            self.buffer.token_scope[self.index as usize]
        }
    }

    pub fn str_index_start(&self) -> usize {
        if self.is_invalid() {
            0
        } else {
            self.buffer.offsets[self.index as usize]
        }
    }

    pub fn str_index_last(&self) -> usize {
        if self.is_invalid() {
            0
        } else if (self.index as usize) + 1 < self.buffer.offsets.len() {
            self.buffer.offsets[self.index as usize + 1].saturating_sub(1)
        } else {
            self.buffer.source.len().saturating_sub(1)
        }
    }

    pub fn str_index_last_no_whitespace(&self) -> usize {
        if self.is_invalid() {
            0
        } else {
            self.buffer.offsets_end[self.index as usize].saturating_sub(1)
        }
    }

    /// Byte index of the first character of this token's line.
    pub fn line_start(&self) -> usize {
        let start = self.str_index_start();
        match self.buffer.source[..start].rfind('\n') {
            Some(pos) => pos + 1,
            None => 0,
        }
    }

    /// Byte index of the last character of this token's line,
    /// excluding the newline.
    pub fn line_end(&self) -> usize {
        let start = self.str_index_start();
        match self.buffer.source[start..].find('\n') {
            Some(rel) => start + rel - 1,
            None => self.buffer.source.len().saturating_sub(1),
        }
    }

    pub fn str_with_whitespace(&self) -> &str {
        if self.is_invalid() {
            return "";
        }
        let start = self.str_index_start();
        let end = if (self.index as usize) + 1 < self.buffer.offsets.len() {
            self.buffer.offsets[self.index as usize + 1]
        } else {
            self.buffer.source.len()
        };
        &self.buffer.source[start.min(end)..end.min(self.buffer.source.len())]
    }

    pub fn str(&self) -> &str {
        if self.is_invalid() {
            return "";
        }
        let start = self.str_index_start();
        let end = self.buffer.offsets_end[self.index as usize];
        &self.buffer.source[start.min(end)..end.min(self.buffer.source.len())]
    }

    /// Line number of this token, honoring `#line` directives. With
    /// `at_end`, the line number after this token.
    pub fn line_number(&self, at_end: bool) -> usize {
        if self.is_invalid() {
            return 0;
        }
        let index = if at_end {
            self.str_index_last()
        } else {
            self.str_index_last_no_whitespace()
        };
        let line_num = line_number_of(&self.buffer.source, index);
        let extra = if at_end
            && self.buffer.source.as_bytes().get(index) == Some(&b'\n')
        {
            1
        } else {
            0
        };
        line_num + extra
    }

    /// Offset from the start of the line.
    pub fn char_number(&self) -> usize {
        if self.is_invalid() {
            0
        } else {
            char_number_of(&self.buffer.source, self.str_index_start())
        }
    }

    /// Name of the file containing this token, from `#line` directives.
    pub fn filename(&self) -> String {
        if self.is_invalid() {
            String::new()
        } else {
            filename_of(&self.buffer.source, self.str_index_start())
        }
    }

    /// The line this token is on.
    pub fn line_str(&self) -> String {
        line_str_of(&self.buffer.source, self.str_index_start())
    }

    pub fn token_type(&self) -> TokenType {
        if self.is_invalid() {
            TokenType::Invalid
        } else {
            self.buffer.types[self.index as usize]
        }
    }

    /// Scope index of an attribute block immediately before this token,
    /// or -1 when there is none / scopes were not built.
    pub fn attribute_before(&self) -> i64 {
        let prev = self.prev(1);
        if prev.eq_char(']') {
            prev.prev(1).scope_index()
        } else {
            -1
        }
    }

    /// Scope index of an attribute block immediately after this token.
    pub fn attribute_after(&self) -> i64 {
        let next = self.next(1);
        if next.eq_char('[') {
            next.next(1).scope_index()
        } else {
            -1
        }
    }

    pub fn eq_type(&self, token_type: TokenType) -> bool {
        self.token_type() == token_type
    }

    pub fn eq_char(&self, c: char) -> bool {
        self.token_type() == TokenType::from_char(c)
            || (self.is_valid() && self.str() == c.to_string().as_str())
    }

    pub fn eq_str(&self, s: &str) -> bool {
        self.str() == s
    }
}

impl PartialEq<TokenType> for Token {
    fn eq(&self, other: &TokenType) -> bool {
        self.eq_type(*other)
    }
}

impl PartialEq<char> for Token {
    fn eq(&self, other: &char) -> bool {
        self.eq_char(*other)
    }
}

impl PartialEq<&str> for Token {
    fn eq(&self, other: &&str) -> bool {
        self.eq_str(other)
    }
}

/// Line number at byte position `pos`, honoring `#line` directives.
pub fn line_number_of(s: &str, pos: usize) -> usize {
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

pub fn char_number_of(s: &str, pos: usize) -> usize {
    let sub = &s[..pos.min(s.len())];
    match sub.rfind('\n') {
        None => sub.len(),
        Some(idx) => sub.len() - idx - 1,
    }
}

pub fn filename_of(s: &str, pos: usize) -> String {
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

pub fn line_str_of(s: &str, pos: usize) -> String {
    let pos = pos.min(s.len());
    let start = s[..pos].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let end = s[pos..].find('\n').map(|i| pos + i).unwrap_or(s.len());
    s[start..end].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Rc<TokenBuffer> {
        // "ns::Foo bar;" with hand-built offsets.
        let mut buf = TokenBuffer::new("ns::Foo bar;".to_string());
        buf.push(0, 2, TokenType::Word);
        buf.push(2, 3, TokenType::Char(':'));
        buf.push(3, 4, TokenType::Char(':'));
        buf.push(4, 7, TokenType::Word);
        buf.push(8, 11, TokenType::Word);
        buf.push(11, 12, TokenType::SemiColon);
        Rc::new(buf)
    }

    #[test]
    fn navigation_and_names() {
        let buf = sample();
        let foo = Token::new(buf.clone(), 3);
        assert_eq!(foo.str(), "Foo");
        assert_eq!(foo.namespace_start().index, 0);
        assert_eq!(foo.full_symbol_name(), "ns::Foo");
        assert_eq!(foo.find_next(TokenType::SemiColon).index, 5);
        assert!(foo == TokenType::Word);
        assert!(Token::new(buf.clone(), 5) == ';');
        assert!(foo == "Foo");
    }

    #[test]
    fn invalid_token_is_safe() {
        let buf = sample();
        let tok = Token::invalid(buf);
        assert_eq!(tok.str(), "");
        assert_eq!(tok.token_type(), TokenType::Invalid);
        assert_eq!(tok.line_number(false), 0);
        assert_eq!(tok.filename(), "");
    }

    #[test]
    fn to_str_table() {
        assert_eq!(to_str(TokenType::Word), "Word");
        assert_eq!(to_str(TokenType::LogicalAnd), "&&");
        assert_eq!(to_str(TokenType::Invalid), "EOF");
        assert_eq!(to_str(TokenType::Char('{')), "{");
        assert_eq!(keyword_type("struct"), Some(TokenType::Struct));
        assert_eq!(keyword_type("banana"), None);
    }
}
