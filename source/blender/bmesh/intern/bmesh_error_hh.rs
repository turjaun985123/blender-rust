//! Rust port of `source/blender/bmesh/intern/bmesh_error.hh` (commit 7d892b4e).
//! Operator error stack. Omitted: `BMO_error_catch_op` (not implemented
//! upstream either) and the C `BMESH_ASSERT` abort hook (a Rust
//! `debug_assert`-style macro is provided instead).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_error.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 97;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i32)]
pub enum BMOpErrorLevel { Cancel = 0, Warn = 1, Fatal = 2 }
impl BMOpErrorLevel {
    pub fn from_i32(v: i32) -> Option<Self> { match v { 0 => Some(Self::Cancel), 1 => Some(Self::Warn), 2 => Some(Self::Fatal), _ => None } }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BMOpError { pub level: BMOpErrorLevel, pub owner_op: u32, pub msg: String }
/// The error stack stored on a BMesh (`errorstack` list).
#[derive(Clone, Debug, Default)]
pub struct BMErrorStack { pub errors: Vec<BMOpError> }
impl BMErrorStack {
    pub fn new() -> Self { Self::default() }
    /// `BMO_error_raise`.
    pub fn raise(&mut self, owner_op: u32, level: BMOpErrorLevel, msg: &str) {
        self.errors.push(BMOpError { level, owner_op, msg: msg.to_string() });
    }
    /// `BMO_error_get`: topmost error, if any.
    pub fn get(&self) -> Option<&BMOpError> { self.errors.last() }
    /// `BMO_error_get_at_level`: topmost error at exactly `level`.
    pub fn get_at_level(&self, level: BMOpErrorLevel) -> Option<&BMOpError> {
        self.errors.iter().rev().find(|e| e.level == level)
    }
    pub fn occurred_at_level(&self, level: BMOpErrorLevel) -> bool { self.get_at_level(level).is_some() }
    /// Highest severity present (helper for callers deciding usability).
    pub fn max_level(&self) -> Option<BMOpErrorLevel> { self.errors.iter().map(|e| e.level).max() }
    pub fn pop(&mut self) -> Option<BMOpError> { self.errors.pop() }
    pub fn clear(&mut self) { self.errors.clear(); }
    pub fn is_empty(&self) -> bool { self.errors.is_empty() }
    pub fn len(&self) -> usize { self.errors.len() }
}
/// `BM_ELEM_INDEX_VALIDATE` location tag helper.
pub fn elem_index_validate_tag(file: &str, line: u32, func: &str) -> String { format!("{file}:{line} {func}") }
#[macro_export]
macro_rules! bmesh_assert {
    ($cond:expr) => {
        if !$cond { eprintln!("BMESH_ASSERT failed: {}:{}: {}", file!(), line!(), stringify!($cond)); }
    };
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn stack_behaviour() {
        let mut s = BMErrorStack::new();
        assert!(s.get().is_none());
        s.raise(7, BMOpErrorLevel::Warn, "partial");
        s.raise(7, BMOpErrorLevel::Fatal, "bad mesh");
        s.raise(9, BMOpErrorLevel::Cancel, "no input");
        assert_eq!(s.get().unwrap().msg, "no input");
        assert_eq!(s.get_at_level(BMOpErrorLevel::Fatal).unwrap().owner_op, 7);
        assert!(s.occurred_at_level(BMOpErrorLevel::Warn));
        assert_eq!(s.max_level(), Some(BMOpErrorLevel::Fatal));
        assert_eq!(s.pop().unwrap().level, BMOpErrorLevel::Cancel);
        s.clear(); assert!(s.is_empty());
        assert_eq!(BMOpErrorLevel::from_i32(2), Some(BMOpErrorLevel::Fatal));
    }
}
