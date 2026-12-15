//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/scope.hh`.
//!
//! Self-contained; not module-wired. Written, not run (write-only program).
//! `Scope` is an index into a parser's scope tables (types, token ranges,
//! parent/neighbour/child links) over local stand-ins for `ParserBase` and
//! `Token`. Includes the pattern-matching engine (`foreach_match` with `?`
//! optional and `..` scope-skip), `foreach_scope`, `foreach_attribute`,
//! `foreach_token`, and the `foreach_function` / `foreach_struct` /
//! `foreach_declaration` pattern families with their exact upstream patterns.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/scope.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 542;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: Scope navigation, pattern matching and foreach families mirrored over stand-in parser/token tables; ParserBase/Token/ScopeParser are local equivalents";

/// Scope categories; codes are the upstream ASCII `ScopeType` values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ScopeType {
    Invalid = 0,
    Global = b'G',
    Namespace = b'N',
    Struct = b'S',
    Function = b'F',
    LoopArgs = b'l',
    LoopBody = b'p',
    SwitchArg = b'w',
    SwitchBody = b'W',
    FunctionArgs = b'f',
    FunctionCall = b'c',
    Template = b'T',
    TemplateArg = b't',
    Subscript = b'A',
    Preprocessor = b'P',
    Assignment = b'a',
    Attributes = b'B',
    Attribute = b'b',
    Local = b'L',
    FunctionArg = b'g',
    FunctionParam = b'm',
    LoopArg = b'r',
    Statement = b's',
    Separator = b'o',
}

impl ScopeType {
    pub fn code(self) -> u8 {
        self as u8
    }
    pub fn from_code(code: u8) -> Self {
        use ScopeType::*;
        match code {
            b'G' => Global,
            b'N' => Namespace,
            b'S' => Struct,
            b'F' => Function,
            b'l' => LoopArgs,
            b'p' => LoopBody,
            b'w' => SwitchArg,
            b'W' => SwitchBody,
            b'f' => FunctionArgs,
            b'c' => FunctionCall,
            b'T' => Template,
            b't' => TemplateArg,
            b'A' => Subscript,
            b'P' => Preprocessor,
            b'a' => Assignment,
            b'B' => Attributes,
            b'b' => Attribute,
            b'L' => Local,
            b'g' => FunctionArg,
            b'm' => FunctionParam,
            b'r' => LoopArg,
            b's' => Statement,
            b'o' => Separator,
            _ => Invalid,
        }
    }
}

/// Token type codes used by patterns (lexit `TokenType` ASCII values).
pub mod token_code {
    pub const INVALID: u8 = 0;
    pub const WORD: u8 = b'A';
    pub const NUMBER: u8 = b'1';
    pub const NEW_LINE: u8 = b'\n';
    pub const STATIC: u8 = b'm';
    pub const CONST: u8 = b'c';
    pub const STRUCT: u8 = b's';
    pub const TEMPLATE: u8 = b't';
    pub const USING: u8 = b'u';
    pub const NAMESPACE: u8 = b'n';
    pub const RETURN: u8 = b'r';
    pub const IF: u8 = b'i';
    pub const FOR: u8 = b'f';
    pub const WHILE: u8 = b'F';
}

/// Half-open token index range `[start, start + size)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct IndexRange {
    pub start: usize,
    pub size: usize,
}

impl IndexRange {
    pub fn new(start: usize, size: usize) -> Self {
        Self { start, size }
    }
    pub fn last(&self) -> usize {
        self.start + self.size.saturating_sub(1)
    }
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }
}

/// Parent / neighbour / first-child links of one scope (-1 = none).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScopeLinks {
    pub parent: i64,
    pub prev: i64,
    pub next: i64,
    pub child_first: i64,
}

impl Default for ScopeLinks {
    fn default() -> Self {
        Self { parent: -1, prev: -1, next: -1, child_first: -1 }
    }
}

/// Stand-in for `ParserBase`: token texts/types, scope tables, and the
/// token->scope assignment used by navigation.
#[derive(Debug, Default, Clone)]
pub struct ParserBase {
    pub source: String,
    /// Byte range of each token in `source`.
    pub token_spans: Vec<(usize, usize)>,
    pub token_types: Vec<u8>,
    /// Scope index owning each token (-1 = none).
    pub token_scopes: Vec<i64>,
    pub scope_types: Vec<ScopeType>,
    pub scope_ranges: Vec<IndexRange>,
    pub scope_links: Vec<ScopeLinks>,
}

impl ParserBase {
    pub fn token_count(&self) -> usize {
        self.token_types.len()
    }
    pub fn token_types_str(&self) -> &[u8] {
        &self.token_types
    }
    pub fn scope_types_str(&self) -> Vec<u8> {
        self.scope_types.iter().map(|t| t.code()).collect()
    }
    pub fn token_text(&self, index: usize) -> &str {
        match self.token_spans.get(index) {
            Some(&(a, b)) => self.source.get(a..b).unwrap_or(""),
            None => "",
        }
    }
    /// Source text from token `first` through token `last` inclusive.
    /// Without whitespace, interior whitespace runs collapse to one space
    /// (stand-in for the upstream whitespace-stripped substring).
    pub fn substr(&self, first: usize, last: usize, with_whitespace: bool) -> String {
        let (Some(&(a, _)), Some(&(_, b))) =
            (self.token_spans.get(first), self.token_spans.get(last))
        else {
            return String::new();
        };
        let raw = self.source.get(a..b).unwrap_or("");
        if with_whitespace {
            raw.to_string()
        } else {
            raw.split_whitespace().collect::<Vec<_>>().join(" ")
        }
    }
    pub fn add_scope(&mut self, ty: ScopeType, range: IndexRange, links: ScopeLinks) -> Scope {
        self.scope_types.push(ty);
        self.scope_ranges.push(range);
        self.scope_links.push(links);
        Scope { index: (self.scope_types.len() - 1) as i64 }
    }
}

/// Stand-in token handle: an index into a [`ParserBase`], -1 = invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Token {
    pub index: i64,
}

impl Token {
    pub fn invalid() -> Self {
        Self { index: -1 }
    }
    pub fn is_valid(&self, parser: &ParserBase) -> bool {
        self.index >= 0 && (self.index as usize) < parser.token_count()
    }
    pub fn ty(&self, parser: &ParserBase) -> u8 {
        if self.is_valid(parser) {
            parser.token_types[self.index as usize]
        } else {
            token_code::INVALID
        }
    }
    pub fn text<'a>(&self, parser: &'a ParserBase) -> &'a str {
        if self.is_valid(parser) {
            parser.token_text(self.index as usize)
        } else {
            ""
        }
    }
    pub fn next(&self) -> Self {
        Self { index: self.index + 1 }
    }
    pub fn prev(&self) -> Self {
        Self { index: self.index - 1 }
    }
    pub fn scope(&self, parser: &ParserBase) -> Scope {
        if self.is_valid(parser) {
            Scope { index: parser.token_scopes[self.index as usize] }
        } else {
            Scope::invalid()
        }
    }
    pub fn str_index_start(&self, parser: &ParserBase) -> usize {
        if self.is_valid(parser) {
            parser.token_spans[self.index as usize].0
        } else {
            0
        }
    }
    pub fn str_index_last(&self, parser: &ParserBase) -> usize {
        if self.is_valid(parser) {
            parser.token_spans[self.index as usize].1
        } else {
            0
        }
    }
}

/// A scope: index into the parser's scope tables. Out-of-range indices are
/// normalised to `scope_types.len()` (invalid), as upstream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Scope {
    pub index: i64,
}

impl Scope {
    pub fn new(parser: &ParserBase, index: i64) -> Self {
        if index < 0 || index as usize >= parser.scope_types.len() {
            Self { index: parser.scope_types.len() as i64 }
        } else {
            Self { index }
        }
    }
    pub fn invalid() -> Self {
        Self { index: i64::MAX }
    }
    pub fn is_valid(&self, parser: &ParserBase) -> bool {
        self.index >= 0 && (self.index as usize) < parser.scope_types.len()
    }
    pub fn is_invalid(&self, parser: &ParserBase) -> bool {
        !self.is_valid(parser)
    }
    pub fn range(&self, parser: &ParserBase) -> IndexRange {
        if self.is_invalid(parser) {
            IndexRange::new(0, 0)
        } else {
            parser.scope_ranges[self.index as usize]
        }
    }
    pub fn token_at(&self, parser: &ParserBase, i: i64) -> Token {
        if self.is_invalid(parser) {
            Token::invalid()
        } else {
            Token { index: self.range(parser).start as i64 + i }
        }
    }
    pub fn front(&self, parser: &ParserBase) -> Token {
        if self.is_invalid(parser) {
            Token::invalid()
        } else {
            Token { index: self.range(parser).start as i64 }
        }
    }
    pub fn back(&self, parser: &ParserBase) -> Token {
        if self.is_invalid(parser) {
            Token::invalid()
        } else {
            Token { index: self.range(parser).last() as i64 }
        }
    }
    pub fn token_count(&self, parser: &ParserBase) -> usize {
        if self.is_invalid(parser) {
            0
        } else {
            self.range(parser).size
        }
    }
    pub fn ty(&self, parser: &ParserBase) -> ScopeType {
        if self.is_invalid(parser) {
            ScopeType::Invalid
        } else {
            parser.scope_types[self.index as usize]
        }
    }
    /// Semantic tagging workaround: retained only until the next parse pass.
    pub fn set_type(&self, parser: &mut ParserBase, ty: ScopeType) {
        if self.is_valid(parser) {
            parser.scope_types[self.index as usize] = ty;
        }
    }

    fn link(&self, parser: &ParserBase, pick: fn(&ScopeLinks) -> i64) -> Scope {
        if self.is_invalid(parser) {
            return Scope::new(parser, -1);
        }
        Scope::new(parser, pick(&parser.scope_links[self.index as usize]))
    }
    /// Parent node (equivalent to `scope()`, should replace it).
    pub fn parent(&self, parser: &ParserBase) -> Scope {
        self.link(parser, |l| l.parent)
    }
    pub fn prev_neighbor(&self, parser: &ParserBase) -> Scope {
        self.link(parser, |l| l.prev)
    }
    pub fn next_neighbor(&self, parser: &ParserBase) -> Scope {
        self.link(parser, |l| l.next)
    }
    pub fn child_first(&self, parser: &ParserBase) -> Scope {
        self.link(parser, |l| l.child_first)
    }

    /// Previous scope before this one (container or previous sibling),
    /// via the scope owning the token before `front`.
    pub fn prev(&self, parser: &ParserBase) -> Scope {
        if self.is_invalid(parser) {
            Scope::new(parser, -1)
        } else {
            self.front(parser).prev().scope(parser)
        }
    }
    /// Next scope after this one, via the token after `back`.
    pub fn next(&self, parser: &ParserBase) -> Scope {
        if self.is_invalid(parser) {
            Scope::new(parser, -1)
        } else {
            self.back(parser).next().scope(parser)
        }
    }
    /// Containing scope, found by walking `prev` until a scope extends past
    /// this scope's start.
    pub fn scope(&self, parser: &ParserBase) -> Scope {
        if self.is_invalid(parser) {
            return Scope::new(parser, -1);
        }
        let start = self.front(parser).str_index_start(parser);
        let mut scope = *self;
        loop {
            scope = scope.prev(parser);
            if scope.is_invalid(parser) {
                return scope;
            }
            if scope.back(parser).str_index_last(parser) > start {
                return scope;
            }
        }
    }

    pub fn contains_scope(&self, parser: &ParserBase, sub: Scope) -> bool {
        let mut parent = sub.scope(parser);
        while parent.ty(parser) != ScopeType::Global && parent != *self {
            if parent.is_invalid(parser) {
                return false;
            }
            parent = parent.scope(parser);
        }
        parent == *self
    }
    pub fn contains_str(&self, parser: &ParserBase, needle: &str) -> bool {
        self.str(parser).contains(needle)
    }
    pub fn str_with_whitespace(&self, parser: &ParserBase) -> String {
        if self.is_invalid(parser) {
            String::new()
        } else {
            parser.substr(self.front(parser).index as usize, self.back(parser).index as usize, true)
        }
    }
    pub fn str(&self, parser: &ParserBase) -> String {
        if self.is_invalid(parser) {
            String::new()
        } else {
            parser.substr(self.front(parser).index as usize, self.back(parser).index as usize, false)
        }
    }
    /// Content without first and last token.
    pub fn str_exclusive(&self, parser: &ParserBase) -> String {
        if self.is_invalid(parser) || self.token_count(parser) <= 2 {
            String::new()
        } else {
            parser.substr(
                self.front(parser).next().index as usize,
                self.back(parser).prev().index as usize,
                false,
            )
        }
    }
    pub fn find_token(&self, parser: &ParserBase, token_type: u8) -> Token {
        if self.is_invalid(parser) {
            return Token::invalid();
        }
        let range = self.range(parser);
        for i in 0..range.size {
            if parser.token_types[range.start + i] == token_type {
                return Token { index: (range.start + i) as i64 };
            }
        }
        Token::invalid()
    }
    pub fn contains_token(&self, parser: &ParserBase, token_type: u8) -> bool {
        self.find_token(parser, token_type).is_valid(parser)
    }
    /// First containing scope (including itself) of the given type.
    pub fn first_scope_of_type(&self, parser: &ParserBase, ty: ScopeType) -> Scope {
        let mut scope = *self;
        while scope.ty(parser) != ScopeType::Global && scope.ty(parser) != ty {
            if scope.is_invalid(parser) {
                break;
            }
            scope = scope.scope(parser);
        }
        if scope.ty(parser) == ty {
            scope
        } else {
            Scope::new(parser, -1)
        }
    }

    /// Pattern matching engine. Pattern is a sequence of token-type codes;
    /// a single `?` after a token makes it optional, `??` matches a literal
    /// question mark, `..` skips to the end of the current matched scope.
    /// Control tokens and unmatched optionals are invalid in the match
    /// vector. Matches cannot overlap. Unless `include_preprocessor`,
    /// tokens in preprocessor scopes reject the match.
    pub fn foreach_match<F: FnMut(Vec<Token>)>(
        &self,
        parser: &ParserBase,
        pattern: &str,
        include_preprocessor: bool,
        mut callback: F,
    ) {
        assert!(!pattern.is_empty());
        if self.is_invalid(parser) {
            return;
        }
        let pat = pattern.as_bytes();
        let range = self.range(parser);
        let count_occurrences = |needle: &[u8]| -> usize {
            pat.windows(needle.len()).filter(|w| *w == needle).count()
        };
        let control = count_occurrences(b"?") * 2 + count_occurrences(b"..") * 2;
        if range.size + control < pat.len() {
            return;
        }
        let searchable = range.size.saturating_sub(pat.len().saturating_sub(1 + control));
        let mut pos = 0usize;
        while pos < searchable {
            let mut cursor = range.start + pos;
            let mut matched = vec![Token::invalid(); pat.len()];
            let mut ok = true;
            let mut i = 0usize;
            while i < pat.len() {
                let is_last = i + 1 == pat.len();
                let curr = pat[i];
                let next = if is_last { 0 } else { pat[i + 1] };
                // Scope skipping: `..` after a matched opening token.
                if !is_last && curr == b'.' && next == b'.' && i > 0 {
                    let prev_scope = matched[i - 1].scope(parser);
                    cursor = prev_scope.back(parser).index.max(0) as usize;
                    i += 2;
                    if i >= pat.len() {
                        break;
                    }
                    continue;
                }
                let token_type = parser.token_types.get(cursor).copied().unwrap_or(0);
                if curr == token_type {
                    matched[i] = Token { index: cursor as i64 };
                    cursor += 1;
                } else if curr == b'?' {
                    matched[i] = Token::invalid(); // optional already consumed
                } else if !is_last && next == b'?' {
                    matched[i] = Token::invalid(); // optional token skipped
                    i += 2;
                    continue;
                } else {
                    ok = false;
                    break;
                }
                if !include_preprocessor
                    && matched[i].is_valid(parser)
                    && matched[i].scope(parser).ty(parser) == ScopeType::Preprocessor
                {
                    ok = false;
                    break;
                }
                if is_last {
                    callback(matched.clone());
                    pos = cursor.saturating_sub(range.start).saturating_sub(1);
                }
                i += 1;
            }
            let _ = ok;
            pos += 1;
        }
    }

    /// Direct child scopes of the given type.
    pub fn foreach_scope<F: FnMut(Scope)>(&self, parser: &ParserBase, ty: ScopeType, mut callback: F) {
        assert!(ty != ScopeType::Global);
        if self.is_invalid(parser) {
            return;
        }
        for (idx, &scope_ty) in parser.scope_types.iter().enumerate().skip(self.index.max(0) as usize) {
            if scope_ty != ty {
                continue;
            }
            let scope = Scope { index: idx as i64 };
            if scope.front(parser).index > self.back(parser).index {
                break;
            }
            if scope.scope(parser).index == self.index {
                callback(scope);
            }
        }
    }

    /// Attributes of an `Attributes` scope: (name token, parameter scope).
    pub fn foreach_attribute<F: FnMut(Token, Scope)>(&self, parser: &ParserBase, mut callback: F) {
        assert_eq!(self.ty(parser), ScopeType::Attributes);
        self.foreach_scope(parser, ScopeType::Attribute, |attr| {
            let params = if attr.token_at(parser, 1).ty(parser) == b'(' {
                attr.token_at(parser, 1).scope(parser)
            } else {
                Scope::new(parser, -1)
            };
            callback(attr.token_at(parser, 0), params);
        });
    }

    pub fn foreach_token<F: FnMut(Token)>(&self, parser: &ParserBase, token_type: u8, mut callback: F) {
        if self.is_invalid(parser) {
            return;
        }
        let range = self.range(parser);
        for i in 0..range.size {
            if parser.token_types[range.start + i] == token_type {
                callback(Token { index: (range.start + i) as i64 });
            }
        }
    }

    /// Function scopes that are direct children:
    /// `(is_static, type, name, args, is_const, body)`.
    pub fn foreach_function<F: FnMut(bool, Token, Token, Scope, bool, Scope)>(
        &self,
        parser: &ParserBase,
        mut callback: F,
    ) {
        let patterns: [(&str, usize, usize, usize, usize, usize); 4] = [
            ("m?AA(..)c?{..}", 2, 3, 4, 8, 10),
            ("m?A<..>A(..)c?{..}", 2, 7, 8, 12, 14),
            ("m?AA::A(..)c?{..}", 2, 6, 7, 11, 13),
            ("m?AA<..>(..)c?{..}", 2, 3, 8, 12, 14),
        ];
        for (pattern, ty, name, args, konst, body) in patterns {
            self.foreach_match(parser, pattern, false, |m| {
                callback(
                    m[0].ty(parser) == token_code::STATIC,
                    m[ty],
                    m[name],
                    m[args].scope(parser),
                    m[konst].ty(parser) == token_code::CONST,
                    m[body].scope(parser),
                );
            });
        }
    }

    /// Struct scopes that are direct children:
    /// `(struct token, attributes, name, body)`.
    pub fn foreach_struct<F: FnMut(Token, Scope, Token, Scope)>(&self, parser: &ParserBase, mut callback: F) {
        self.foreach_match(parser, "sA{..}", false, |m| {
            callback(m[0], Scope::new(parser, -1), m[1], m[2].scope(parser));
        });
        self.foreach_match(parser, "sA<..>{..}", false, |m| {
            callback(m[0], Scope::new(parser, -1), m[1], m[6].scope(parser));
        });
        self.foreach_match(parser, "s[[..]]A{..}", false, |m| {
            callback(m[0], m[2].scope(parser), m[7], m[8].scope(parser));
        });
        self.foreach_match(parser, "s[[..]]A<..>{..}", false, |m| {
            callback(m[0], m[2].scope(parser), m[7], m[12].scope(parser));
        });
    }

    /// Variable declarations (without assignment) that are direct children:
    /// `(attributes, const token, type, template scope, name, array, end)`.
    pub fn foreach_declaration<F: FnMut(Scope, Token, Token, Scope, Token, Scope, Token)>(
        &self,
        parser: &ParserBase,
        mut callback: F,
    ) {
        // (pattern, type idx, template idx, name idx, array idx); const is 2.
        let patterns: [(&str, usize, Option<usize>, usize, Option<usize>); 12] = [
            ("m?c?AA;", 4, None, 5, None),
            ("m?c?AA[..];", 4, None, 5, Some(6)),
            ("m?c?AA[..][..];", 4, None, 5, Some(6)),
            ("m?c?A<..>A;", 4, Some(5), 9, None),
            ("m?c?A<..>A[..];", 4, Some(5), 9, Some(10)),
            ("m?c?A<..>A[..][..];", 4, Some(5), 9, Some(10)),
            ("m?c?A&A;", 4, None, 6, None),
            ("m?c?A(&A)[..];", 4, None, 7, Some(9)),
            ("m?c?A(&A)[..][..];", 4, None, 7, Some(9)),
            ("m?c?A<..>&A;", 4, Some(5), 10, None),
            ("m?c?A<..>(&A)[..];", 4, Some(5), 11, Some(13)),
            ("m?c?A<..>(&A)[..][..];", 4, Some(5), 11, Some(13)),
        ];
        for (pattern, ty, template, name, array) in patterns {
            self.foreach_match(parser, pattern, false, |toks| {
                if toks[ty].scope(parser) != *self {
                    return;
                }
                let first = if toks[0].is_valid(parser) {
                    toks[0]
                } else if toks[2].is_valid(parser) {
                    toks[2]
                } else {
                    toks[4]
                };
                let mut attributes = first.prev().prev().scope(parser);
                if attributes.ty(parser) != ScopeType::Attributes {
                    attributes = Scope::new(parser, -1);
                }
                callback(
                    attributes,
                    toks[2],
                    toks[ty],
                    template.map(|i| toks[i].scope(parser)).unwrap_or_else(|| Scope::new(parser, -1)),
                    toks[name],
                    array.map(|i| toks[i].scope(parser)).unwrap_or_else(|| Scope::new(parser, -1)),
                    *toks.last().unwrap(),
                );
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tokens: struct S { int x ; } ;  (types s A { A A ; } ;)
    fn fixture() -> ParserBase {
        let source = "struct S { int x; };".to_string();
        let spans = vec![(0, 6), (7, 8), (9, 10), (11, 14), (15, 16), (16, 17), (18, 19), (19, 20)];
        let types = vec![b's', b'A', b'{', b'A', b'A', b';', b'}', b';'];
        let mut parser = ParserBase {
            source,
            token_spans: spans,
            token_types: types,
            token_scopes: vec![0, 0, 1, 1, 1, 1, 1, 0],
            ..Default::default()
        };
        parser.add_scope(ScopeType::Global, IndexRange::new(0, 8), ScopeLinks::default());
        parser.add_scope(
            ScopeType::Struct,
            IndexRange::new(2, 5),
            ScopeLinks { parent: 0, ..Default::default() },
        );
        parser
    }

    #[test]
    fn navigation_and_text() {
        let parser = fixture();
        let global = Scope::new(&parser, 0);
        let body = Scope::new(&parser, 1);
        assert_eq!(body.ty(&parser), ScopeType::Struct);
        assert_eq!(body.token_count(&parser), 5);
        assert_eq!(body.str_exclusive(&parser), "int x;");
        assert_eq!(body.parent(&parser), global);
        assert!(body.contains_token(&parser, b';'));
        assert!(Scope::new(&parser, 99).is_invalid(&parser));
        assert_eq!(ScopeType::from_code(b'S'), ScopeType::Struct);
    }

    #[test]
    fn pattern_matching() {
        let parser = fixture();
        let global = Scope::new(&parser, 0);
        let mut structs = Vec::new();
        global.foreach_struct(&parser, |_tok, _attrs, name, _body| {
            structs.push(name.text(&parser).to_string());
        });
        assert_eq!(structs, vec!["S".to_string()]);

        let body = Scope::new(&parser, 1);
        let mut decls = Vec::new();
        body.foreach_declaration(&parser, |_a, _c, ty, _t, name, _arr, _end| {
            decls.push((ty.text(&parser).to_string(), name.text(&parser).to_string()));
        });
        assert_eq!(decls, vec![("int".to_string(), "x".to_string())]);
    }

    #[test]
    fn optional_pattern_tokens() {
        let parser = fixture();
        let global = Scope::new(&parser, 0);
        let mut count = 0;
        // Optional static, then struct keyword + name.
        global.foreach_match(&parser, "m?sA", false, |m| {
            assert!(!m[0].is_valid(&parser));
            count += 1;
        });
        assert_eq!(count, 1);
    }
}
