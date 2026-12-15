//! Rust port of `extern/gtest/src/gtest-matchers.cc`.
//! Third-party: GoogleTest, Copyright Google Inc., BSD-3-Clause.
//! Original: just enough matcher interface for `EXPECT_DEATH` etc. to
//! accept a string matcher — string-constructed matchers become `Eq(s)`.
pub const ORIGINAL_PATH: &str = "extern/gtest/src/gtest-matchers.cc";
pub const ORIGINAL_LINES: u32 = 98;
pub const STATUS: &str = "written";

use std::fmt;

/// A matcher over `T` (original `testing::Matcher<T>`).
pub struct Matcher<T: ?Sized> {
    describe: String,
    predicate: Box<dyn Fn(&T) -> bool + Send + Sync>,
}

impl<T: ?Sized> Matcher<T> {
    pub fn new(
        describe: impl Into<String>,
        predicate: impl Fn(&T) -> bool + Send + Sync + 'static,
    ) -> Self {
        Self { describe: describe.into(), predicate: Box::new(predicate) }
    }
    pub fn matches(&self, value: &T) -> bool { (self.predicate)(value) }
    pub fn describe(&self) -> &str { &self.describe }
    pub fn explain(&self, value: &T) -> String
    where T: fmt::Debug {
        if self.matches(value) {
            format!("{value:?} matches {}", self.describe)
        } else {
            format!("{value:?} does not match {}", self.describe)
        }
    }
}

/// `Eq(s)` for strings.
pub fn eq_string(expected: impl Into<String>) -> Matcher<String> {
    let expected = expected.into();
    let desc = format!("is equal to {expected:?}");
    Matcher::new(desc, move |v: &String| *v == expected)
}
pub fn eq_str(expected: impl Into<String>) -> Matcher<str> {
    let expected = expected.into();
    let desc = format!("is equal to {expected:?}");
    Matcher::new(desc, move |v: &str| v == expected)
}
pub fn has_substr(needle: impl Into<String>) -> Matcher<String> {
    let needle = needle.into();
    let desc = format!("contains {needle:?}");
    Matcher::new(desc, move |v: &String| v.contains(&needle))
}

/// Implicit conversions defined by the original file: a plain string where
/// a `Matcher<string>` is expected means equality.
impl From<&str> for Matcher<String> {
    fn from(s: &str) -> Self { eq_string(s) }
}
impl From<String> for Matcher<String> {
    fn from(s: String) -> Self { eq_string(s) }
}
impl From<&String> for Matcher<String> {
    fn from(s: &String) -> Self { eq_string(s.clone()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn string_matcher_is_equality() {
        let m: Matcher<String> = "death".into();
        assert!(m.matches(&"death".to_string()));
        assert!(!m.matches(&"life".to_string()));
        assert!(has_substr("eat").matches(&"death".to_string()));
        assert!(eq_str("x").matches("x"));
    }
}
