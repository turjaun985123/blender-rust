//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/lexit/lexit.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
//! LexIt: small lexer for source processors. ASCII inputs under 4GB
//! (32-bit offsets). Token/scope data is structure-of-arrays; whitespace
//! merges into the preceding token's trailing range.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/lexit/lexit.hh";
pub const ORIGINAL_LINES: u32 = 412;
pub const STATUS: &str = "written-partial: SIMD tokenize/atomize fast paths (scalar mirror)";

pub type TokenAtom = u16;
pub const END_OF_FILE: u8 = 0;
pub const WORD: u8 = b'A';

/// Character classes (values from types.hh).
pub mod class {
    pub const NONE: u8 = 0;
    pub const SEPARATOR: u8 = 1 << 1;
    pub const MULTI_TOK: u8 = 1 << 2;
    pub const WHITE_SPACE: u8 = 1 << 3;
    pub const ALPHA: u8 = b'A';
    pub const NUMERIC: u8 = b'1';
    pub const CAN_MERGE: u8 = ALPHA | NUMERIC | MULTI_TOK | WHITE_SPACE;
    pub const CLASS_TO_TYPE_THRESHOLD: u8 = NUMERIC - 1;
}

/// Default ASCII class table (from tables.hh).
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

/// Handle into a `TokenBuffer` (index-based; out-of-range clamps to the
/// EndOfFile token, as in the original).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Token {
    pub index: i32,
    pub flag: i32,
}
impl Token {
    pub fn new(buf_size: u32, index: i32) -> Self {
        let index = if index < 0 || index > buf_size as i32 {
            buf_size as i32
        } else { index };
        Self { index, flag: 0 }
    }
    pub fn invalid(buf_size: u32) -> Self { Self::new(buf_size, buf_size as i32) }
    pub fn next(&self, buf_size: u32, i: i32) -> Self {
        Self::new(buf_size, self.index + i)
    }
    pub fn prev(&self, buf_size: u32, i: i32, is_valid: bool) -> Self {
        if is_valid { Self::new(buf_size, self.index - i) }
        else { Self::new(buf_size, -1) }
    }
}

/// Same as `Token` but allows type/atom assignment (via buffer accessors).
pub type TokenMut = Token;

#[derive(Clone, Debug, Default)]
pub struct TokenBuffer {
    /// Input string (owned here; borrowed in the original).
    pub str_: String,
    pub types: Vec<u8>,
    /// Starting character index of each token.
    pub offsets: Vec<u32>,
    /// End character index before whitespace merging.
    pub offsets_end: Vec<u32>,
    /// Token length, saturated at 127.
    pub lengths: Vec<u8>,
    /// Unique id for identifiers (externally set, optional).
    pub atoms: Vec<TokenAtom>,
    /// Token count excluding the terminating EndOfFile token.
    pub size_: u32,
    pub allocated_size: u32,
}

impl TokenBuffer {
    pub fn new() -> Self { Self::default() }
    pub fn from_str(s: &str, table: &[u8; 128]) -> Self {
        let mut buf = Self::new();
        buf.process(s, table);
        buf
    }

    pub fn process(&mut self, s: &str, table: &[u8; 128]) {
        assert!(s.len() < u32::MAX as usize);
        self.str_ = s.to_string();
        self.clear();
        self.tokenize(table);
        self.compute_lengths();
    }

    /// Discard held data; does not reallocate.
    pub fn clear(&mut self) { self.size_ = 0; }

    /// Allocate for `count` tokens (+1 for EndOfFile), keeping data.
    pub fn reserve(&mut self, count: u32) {
        if self.allocated_size >= count + 1 { return; }
        self.allocated_size = count + 1;
        let n = self.allocated_size as usize;
        self.types.resize(n, 0);
        self.offsets.resize(n, 0);
        self.offsets_end.resize(n, 0);
        self.atoms.resize(n, 0);
        self.lengths.resize(n, 0);
    }

    /// Group contiguous characters of the same class into tokens. Only
    /// `CAN_MERGE` classes merge; classes above the threshold become the
    /// token type, otherwise the first character does. Whitespace merges
    /// into the preceding token (see offsets vs offsets_end).
    pub fn tokenize(&mut self, table: &[u8; 128]) {
        self.reserve(self.str_.len() as u32);
        if self.str_.is_empty() {
            self.size_ = 0;
            self.types[0] = END_OF_FILE;
            return;
        }
        let bytes = self.str_.as_bytes().to_vec();
        let class_of = |b: u8| if b < 128 { table[b as usize] } else { class::NONE };
        let type_of = |b: u8, c: u8| {
            if c > class::CLASS_TO_TYPE_THRESHOLD { c } else { b }
        };
        let mut cursor = 1usize;      // next token start slot
        let mut cursor_end = 0usize;  // next token end slot
        let mut prev_class = class_of(bytes[0]);
        let mut prev_ws = prev_class == class::WHITE_SPACE;
        self.types[0] = type_of(bytes[0], prev_class);
        self.offsets[0] = 0;
        self.offsets_end[0] = 0;
        if prev_ws { cursor_end = 1; }
        for offset in 1..bytes.len() {
            let curr_class = class_of(bytes[offset]);
            self.types[cursor] = type_of(bytes[offset], curr_class);
            self.offsets[cursor] = offset as u32;
            self.offsets_end[cursor_end] = offset as u32;
            let emit = (curr_class & prev_class & class::CAN_MERGE) == 0;
            prev_class = curr_class;
            let curr_ws = curr_class == class::WHITE_SPACE;
            let emit_ws = emit && curr_ws;
            let emit_start = emit && !curr_ws;
            let follow_non_ws = emit_start && !prev_ws;
            let emit_end = emit_ws || follow_non_ws;
            prev_ws = curr_ws;
            if emit_start { cursor += 1; }
            if emit_end { cursor_end += 1; }
        }
        self.offsets[cursor] = bytes.len() as u32;
        self.offsets_end[cursor_end] = bytes.len() as u32;
        let _ = prev_ws;
        self.size_ = cursor as u32;
        let size = self.size_ as usize;
        self.types[size] = END_OF_FILE;
        self.offsets[size] = bytes.len() as u32;
        self.offsets_end[size] = bytes.len() as u32;
    }

    /// Merge complex literals: floats, strings, comments; optionally BSL
    /// angle-bracket and `*=` handling. Full logic in the lexit.cc mirror;
    /// this header mirror provides the same entry point.
    pub fn merge_complex_literals(&mut self, do_bsl_literals: bool) {
        crate::merge::merge_complex_literals(self, do_bsl_literals);
    }

    pub fn compute_lengths(&mut self) {
        for i in 0..self.size_ as usize {
            let len = self.offsets_end[i] - self.offsets[i];
            self.lengths[i] = if len > 127 { 127 } else { len as u8 };
        }
    }

    pub fn size(&self) -> u32 { self.size_ }

    pub fn token(&self, index: i32) -> Token { Token::new(self.size_, index) }
    pub fn front(&self) -> Token { self.token(0) }
    pub fn back(&self) -> Token { self.token(self.size_ as i32 - 1) }
    pub fn iter(&self) -> impl Iterator<Item = Token> + '_ {
        (0..self.size_ as i32).map(move |i| Token::new(self.size_, i))
    }

    pub fn ty(&self, tok: Token) -> u8 { self.types[tok.index as usize] }
    pub fn ty_mut(&mut self, tok: Token) -> &mut u8 {
        &mut self.types[tok.index as usize]
    }
    pub fn atom(&self, tok: Token) -> TokenAtom { self.atoms[tok.index as usize] }
    pub fn atom_mut(&mut self, tok: Token) -> &mut TokenAtom {
        &mut self.atoms[tok.index as usize]
    }
    pub fn is_valid(&self, tok: Token) -> bool { self.ty(tok) != END_OF_FILE }
    pub fn is_invalid(&self, tok: Token) -> bool { self.ty(tok) == END_OF_FILE }

    pub fn str_of(&self, tok: Token) -> &str {
        let start = self.offsets[tok.index as usize] as usize;
        let end = self.offsets_end[tok.index as usize] as usize;
        &self.str_[start..end]
    }
    pub fn str_with_whitespace(&self, tok: Token) -> &str {
        let start = self.offsets[tok.index as usize] as usize;
        let end = self.offsets[tok.index as usize + 1] as usize;
        &self.str_[start..end]
    }
    pub fn followed_by_whitespace(&self, tok: Token) -> bool {
        assert!(self.is_valid(tok));
        self.offsets_end[tok.index as usize] != self.offsets[tok.index as usize + 1]
    }

    /// Substring between start and end tokens (inclusive).
    pub fn substr(&self, start: Token, end: Token, with_trailing_ws: bool) -> &str {
        let start_char = self.offsets[start.index as usize] as usize;
        let end_char = if with_trailing_ws {
            self.offsets[end.index as usize + 1] as usize
        } else {
            self.offsets_end[end.index as usize] as usize
        };
        &self.str_[start_char..end_char]
    }

    /// Append a token at the end of the buffer.
    pub fn append(&mut self, ty: u8, atom: TokenAtom,
                  str_size: i32, str_size_with_ws: i32) {
        self.reserve(self.size_ + 1);
        let i = self.size_ as usize;
        self.types[i] = ty;
        self.atoms[i] = atom;
        self.offsets[i + 1] = (self.offsets[i] as i32 + str_size_with_ws) as u32;
        self.offsets_end[i] = (self.offsets[i] as i32 + str_size) as u32;
        self.size_ += 1;
    }
}

/// Merge logic shared shape (implemented fully in lexit.cc mirror).
pub mod merge {
    use super::*;
    pub fn merge_complex_literals(buf: &mut TokenBuffer, do_bsl: bool) {
        let in_types = buf.types.clone();
        let in_offsets = buf.offsets.clone();
        let in_ends = buf.offsets_end.clone();
        let s = buf.str_.clone();
        let mut out = 0usize;
        let mut i = 0usize;
        while i < buf.size_ as usize {
            let ty = in_types[i];
            buf.types[out] = ty;
            buf.offsets[out] = in_offsets[i];
            buf.offsets_end[out] = in_ends[i];
            match ty {
                b'"' => { // string, honoring escapes
                    loop {
                        i += 1;
                        if i >= in_types.len() { break; }
                        if in_types[i] == b'\\' { i += 1; continue; }
                        if in_types[i] == b'"' || in_types[i] == END_OF_FILE { break; }
                    }
                }
                b'1' => { // number: absorb float-ish continuations
                    if in_ends[i] == in_offsets[i + 1] {
                        loop {
                            i += 1;
                            let t = in_types[i];
                            if (t == b'+' || t == b'-')
                                && s.as_bytes()[(in_offsets[i] - 1) as usize] != b'e' {
                                i -= 1; break;
                            }
                            if !(t == WORD || t == b'1' || t == b'.'
                                 || t == b'+' || t == b'-') {
                                i -= 1; break;
                            }
                            if in_ends[i] != in_offsets[i + 1] { break; }
                        }
                    }
                }
                b'/' => { // comment
                    let start = in_offsets[i] as usize;
                    let c = s.as_bytes().get(start + 1).copied().unwrap_or(0);
                    let end_pos = if c == b'/' {
                        s[start + 2..].find('\n').map(|p| start + 2 + p)
                    } else if c == b'*' {
                        s[start + 2..].find("*/").map(|p| start + 2 + p + 1)
                    } else { None };
                    if c == b'/' || c == b'*' {
                        buf.types[out] = b'Z'; // Comment
                        let end = end_pos.unwrap_or(usize::MAX);
                        while in_types[i] != END_OF_FILE
                            && (in_offsets[i] as usize) <= end {
                            i += 1;
                        }
                        i -= 1;
                    }
                }
                b'<' | b'>' if do_bsl => {
                    // Merge back split <<, <=, <<=, >>, >=, >>= when the
                    // angle is not a template bracket (preceded by space
                    // or same angle / minus rules from the original).
                    let start = in_offsets[i] as usize;
                    let preceded_by_space = start > 0
                        && matches!(s.as_bytes()[start - 1],
                                    b' ' | b'\t' | b'\n' | b'\r' | 0x0B | 0x0C);
                    let prev = if out == 0 { END_OF_FILE } else { buf.types[out - 1] };
                    let template_like = if ty == b'<' {
                        !preceded_by_space && prev != b'<'
                    } else {
                        !preceded_by_space && prev != b'-' && prev != b'>'
                    };
                    if !template_like && out > 0 {
                        for _ in 0..2 {
                            if in_ends[i] == in_offsets[i + 1]
                                && (in_types[i + 1] == ty || in_types[i + 1] == b'=') {
                                i += 1;
                            } else { break; }
                        }
                    }
                }
                b'*' if do_bsl => {
                    if in_types[i + 1] == b'=' {
                        buf.types[out] = b'3'; // AssignMul
                        i += 1;
                    }
                }
                _ => {}
            }
            buf.offsets_end[out] = in_ends[i];
            out += 1;
            i += 1;
        }
        buf.size_ = out as u32;
        buf.types[out] = END_OF_FILE;
        buf.offsets[out] = s.len() as u32;
        buf.compute_lengths();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tokenizes() {
        let table = default_char_class_table();
        let buf = TokenBuffer::from_str("int a = 0; ", &table);
        let texts: Vec<&str> = buf.iter().map(|t| buf.str_of(t)).collect();
        assert_eq!(texts, ["int", "a", "=", "0", ";"]);
        assert!(buf.followed_by_whitespace(buf.front()));
        assert_eq!(buf.str_with_whitespace(buf.front()), "int ");
        let mut buf = TokenBuffer::from_str("float x = 1.5f; // hi\n", &table);
        buf.merge_complex_literals(false);
        let texts: Vec<&str> = buf.iter().map(|t| buf.str_of(t)).collect();
        assert!(texts.contains(&"1.5f"));
        assert!(texts.iter().any(|t| t.starts_with("//")));
    }
}
