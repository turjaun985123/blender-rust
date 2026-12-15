//! LEMON exceptions — Rust port of LEMON 1.3.1 `lemon/error.h` (vendored in
//! extern/quadriflow). Third-party: LEMON, Copyright (C) 2003-2013
//! Egervary Research Group on Combinatorial Optimization (EGRES),
//! Boost Software License 1.0. No verbatim C++ is copied; the algorithm
//! is re-expressed over plain index inputs (nodes/arcs are `usize` ids).
//! Upstream commit: 7d892b4e.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/error.h";
pub const ORIGINAL_LINES: u32 = 276;
pub const STATUS: &str = "written";

use std::fmt;

/// Port of `lemon::Exception`: base type with a `what()` message.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Exception { message: String }
impl Exception {
    pub fn new(message: impl Into<String>) -> Self { Self { message: message.into() } }
    pub fn what(&self) -> &str {
        if self.message.is_empty() { "lemon::Exception" } else { &self.message }
    }
}
impl fmt::Display for Exception {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.what()) }
}
impl std::error::Error for Exception {}

/// Port of `lemon::IoError`: file-operation failure with optional filename.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IoError { message: String, file: String }
impl IoError {
    pub fn new(message: impl Into<String>) -> Self {
        Self { message: message.into(), file: String::new() }
    }
    pub fn with_file(message: impl Into<String>, file: impl Into<String>) -> Self {
        Self { message: message.into(), file: file.into() }
    }
    pub fn set_message(&mut self, message: impl Into<String>) { self.message = message.into(); }
    pub fn set_file(&mut self, file: impl Into<String>) { self.file = file.into(); }
    pub fn message(&self) -> &str { &self.message }
    pub fn file(&self) -> &str { &self.file }
    pub fn what(&self) -> String {
        if self.file.is_empty() { self.message.clone() }
        else { format!("{} ('{}')", self.message, self.file) }
    }
}
impl fmt::Display for IoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.what()) }
}
impl std::error::Error for IoError {}
impl From<IoError> for Exception {
    fn from(e: IoError) -> Self { Exception::new(e.what()) }
}

/// Port of `lemon::FormatError`: malformed input, with file and line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FormatError { message: String, file: String, line: i32 }
impl FormatError {
    pub fn new(message: impl Into<String>) -> Self {
        Self { message: message.into(), file: String::new(), line: 0 }
    }
    pub fn with_location(message: impl Into<String>, file: impl Into<String>, line: i32) -> Self {
        Self { message: message.into(), file: file.into(), line }
    }
    pub fn set_message(&mut self, message: impl Into<String>) { self.message = message.into(); }
    pub fn set_file(&mut self, file: impl Into<String>) { self.file = file.into(); }
    pub fn set_line(&mut self, line: i32) { self.line = line; }
    pub fn message(&self) -> &str { &self.message }
    pub fn file(&self) -> &str { &self.file }
    pub fn line(&self) -> i32 { self.line }
    pub fn what(&self) -> String {
        let mut out = self.message.clone();
        if !self.file.is_empty() || self.line != 0 {
            out.push(' ');
            if !self.file.is_empty() { out.push_str(&format!("in file '{}'", self.file)); }
            if !self.file.is_empty() && self.line != 0 { out.push(' '); }
            if self.line != 0 { out.push_str(&format!("at line {}", self.line)); }
        }
        out
    }
}
impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.what()) }
}
impl std::error::Error for FormatError {}
impl From<FormatError> for Exception {
    fn from(e: FormatError) -> Self { Exception::new(e.what()) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn messages() {
        assert_eq!(IoError::with_file("cannot open", "a.lgf").what(), "cannot open ('a.lgf')");
        assert_eq!(IoError::new("boom").what(), "boom");
        assert_eq!(FormatError::with_location("bad token", "a.dimacs", 7).what(),
                   "bad token in file 'a.dimacs' at line 7");
        assert_eq!(FormatError::new("bad").what(), "bad");
        let e: Exception = FormatError::new("x").into();
        assert_eq!(e.what(), "x");
    }
}
