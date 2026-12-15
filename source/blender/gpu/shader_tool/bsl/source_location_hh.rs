//! BSL source locations: a token position rendered for diagnostics and
//! ordered across `#include` hierarchies. The stand-in token carries the
//! filename/line/column/index/include id the upstream token exposes.

use std::cmp::Ordering;
use std::fmt;

pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/source_location.hh";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written";

/// Lexical token stand-in (upstream `parser::Token` plus its buffer).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Token {
    pub filename: String,
    pub line_number: u32,
    /// Zero-based character offset within the line.
    pub char_number: u32,
    /// Index of the token within its buffer.
    pub index: i64,
    /// Include id of the owning buffer (upstream `ParserBase::include_id`).
    pub include_id: i32,
}

impl Token {
    pub fn new(filename: impl Into<String>, line_number: u32, char_number: u32) -> Self {
        Self { filename: filename.into(), line_number, char_number, index: 0, include_id: 0 }
    }
    pub fn with_position(mut self, index: i64, include_id: i32) -> Self {
        self.index = index;
        self.include_id = include_id;
        self
    }
}

/// A specific position within a source file or included sub-file.
#[derive(Clone, Debug, Default)]
pub struct SourceLocation {
    pub tok: Token,
}

impl SourceLocation {
    pub fn new(tok: Token) -> Self {
        Self { tok }
    }
    fn include_id(&self) -> i32 {
        self.tok.include_id
    }
    /// `file.hh:12:5` form (column is one-based in the rendering).
    pub fn to_display_string(&self) -> String {
        format!("{}:{}:{}", self.tok.filename, self.tok.line_number, self.tok.char_number + 1)
    }
}

impl From<Token> for SourceLocation {
    fn from(tok: Token) -> Self {
        Self::new(tok)
    }
}
impl From<&SourceLocation> for String {
    fn from(loc: &SourceLocation) -> Self {
        loc.to_display_string()
    }
}
impl fmt::Display for SourceLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_display_string())
    }
}

/// Equality is include id + token index only (filename/line are derived).
impl PartialEq for SourceLocation {
    fn eq(&self, other: &Self) -> bool {
        self.include_id() == other.include_id() && self.tok.index == other.tok.index
    }
}
impl Eq for SourceLocation {}

/// Ordering compares include id first, then token index within the buffer.
impl Ord for SourceLocation {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.include_id().cmp(&other.include_id()) {
            Ordering::Equal => self.tok.index.cmp(&other.tok.index),
            ord => ord,
        }
    }
}
impl PartialOrd for SourceLocation {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loc(file: &str, line: u32, ch: u32, index: i64, include: i32) -> SourceLocation {
        SourceLocation::new(Token::new(file, line, ch).with_position(index, include))
    }

    #[test]
    fn renders_one_based_column() {
        assert_eq!(loc("a.hh", 12, 4, 0, 0).to_string(), "a.hh:12:5");
        assert_eq!(String::from(&loc("b.glsl", 1, 0, 0, 0)), "b.glsl:1:1");
    }

    #[test]
    fn equality_uses_include_and_index() {
        assert_eq!(loc("a", 1, 0, 7, 2), loc("other", 99, 3, 7, 2));
        assert_ne!(loc("a", 1, 0, 7, 2), loc("a", 1, 0, 7, 3));
        assert_ne!(loc("a", 1, 0, 7, 2), loc("a", 1, 0, 8, 2));
    }

    #[test]
    fn ordering_include_first_then_index() {
        assert!(loc("a", 1, 0, 100, 0) < loc("a", 1, 0, 0, 1));
        assert!(loc("a", 1, 0, 3, 1) <= loc("a", 1, 0, 3, 1));
        assert!(loc("a", 1, 0, 4, 1) > loc("a", 1, 0, 3, 1));
    }
}
