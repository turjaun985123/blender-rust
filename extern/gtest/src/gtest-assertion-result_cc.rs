//! Rust port of `extern/gtest/src/gtest-assertion-result.cc`.
//! Third-party: GoogleTest, Copyright Google Inc., BSD-3-Clause.
//! Defines `AssertionResult`: success flag plus optional message, with
//! negation, swap, and the `AssertionSuccess`/`AssertionFailure` makers.
pub const ORIGINAL_PATH: &str = "extern/gtest/src/gtest-assertion-result.cc";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written";

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssertionResult {
    success: bool,
    message: Option<String>,
}

impl AssertionResult {
    pub fn new(success: bool) -> Self { Self { success, message: None } }
    pub fn is_success(&self) -> bool { self.success }
    pub fn is_failure(&self) -> bool { !self.success }
    pub fn message(&self) -> Option<&str> { self.message.as_deref() }
    /// Original `operator<<`: appends to the message, creating it if absent.
    pub fn append_message(&mut self, text: &str) {
        match &mut self.message {
            Some(m) => m.push_str(text),
            None => self.message = Some(text.to_owned()),
        }
    }
    pub fn with_message(mut self, text: impl fmt::Display) -> Self {
        self.append_message(&text.to_string());
        self
    }
    pub fn swap(&mut self, other: &mut Self) { std::mem::swap(self, other); }
    /// Original `operator!`: negated result carrying the same message.
    pub fn negate(&self) -> Self {
        Self { success: !self.success, message: self.message.clone() }
    }
}

impl std::ops::Not for AssertionResult {
    type Output = Self;
    fn not(self) -> Self { self.negate() }
}
impl From<bool> for AssertionResult {
    fn from(success: bool) -> Self { Self::new(success) }
}
impl fmt::Display for AssertionResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.message {
            Some(m) => f.write_str(m),
            None => f.write_str(if self.success { "Success" } else { "Failure" }),
        }
    }
}

pub fn assertion_success() -> AssertionResult { AssertionResult::new(true) }
pub fn assertion_failure() -> AssertionResult { AssertionResult::new(false) }
/// Failed result with message (deprecated overload in the original).
pub fn assertion_failure_with_message(message: &str) -> AssertionResult {
    assertion_failure().with_message(message)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn assertion_result_semantics() {
        assert!(assertion_success().is_success());
        let f = assertion_failure_with_message("nope");
        assert!(f.is_failure());
        assert_eq!(f.message(), Some("nope"));
        assert!((!f.clone()).is_success());
        assert_eq!((!f).message(), Some("nope"));
        let (mut a, mut b) = (assertion_success(), assertion_failure());
        a.swap(&mut b);
        assert!(a.is_failure() && b.is_success());
    }
}
