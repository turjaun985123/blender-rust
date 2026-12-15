//! Rust port of upstream Blender file
//! `extern/gmock/include/gmock/gmock-more-matchers.h`
//! (GoogleMock, third-party; Google Inc., BSD-3-Clause).
//!
//! Upstream commit: 7d892b4e. Independent Rust re-expression of the
//! public API: `IsEmpty`, `IsTrue`, `IsFalse`. No verbatim C++.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/gmock/include/gmock/gmock-more-matchers.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 120;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Polymorphic-matcher protocol of this header (`MatchAndExplain` /
/// `DescribeTo` / `DescribeNegationTo`), self-contained.
pub trait MoreMatcher<T> {
    fn match_and_explain(&self, value: &T, listener: &mut String) -> bool;
    fn describe_to(&self) -> String;
    fn describe_negation_to(&self) -> String;
}

/// Types `IsEmpty` can inspect (C++: containers with empty()/size(), and
/// C strings).
pub trait EmptyLike {
    fn is_empty_like(&self) -> bool;
    fn size_like(&self) -> usize;
}
impl<T> EmptyLike for [T] {
    fn is_empty_like(&self) -> bool { self.is_empty() }
    fn size_like(&self) -> usize { self.len() }
}
impl<T, const N: usize> EmptyLike for [T; N] {
    fn is_empty_like(&self) -> bool { self.is_empty() }
    fn size_like(&self) -> usize { self.len() }
}
impl EmptyLike for str {
    fn is_empty_like(&self) -> bool { self.is_empty() }
    fn size_like(&self) -> usize { self.len() }
}
impl EmptyLike for String {
    fn is_empty_like(&self) -> bool { self.is_empty() }
    fn size_like(&self) -> usize { self.len() }
}
impl<T> EmptyLike for Vec<T> {
    fn is_empty_like(&self) -> bool { self.is_empty() }
    fn size_like(&self) -> usize { self.len() }
}
impl<T> EmptyLike for Option<T> {
    fn is_empty_like(&self) -> bool { self.is_none() }
    fn size_like(&self) -> usize { usize::from(self.is_some()) }
}

/// `internal::IsEmptyMatcher`.
#[derive(Clone, Copy, Debug, Default)]
pub struct IsEmptyMatcher;
impl<T: EmptyLike> MoreMatcher<T> for IsEmptyMatcher {
    fn match_and_explain(&self, value: &T, listener: &mut String) -> bool {
        if value.is_empty_like() { return true; }
        listener.push_str(&format!("whose size is {}", value.size_like()));
        false
    }
    fn describe_to(&self) -> String { "is empty".to_owned() }
    fn describe_negation_to(&self) -> String { "isn't empty".to_owned() }
}
/// `IsEmpty()` factory.
pub fn is_empty() -> IsEmptyMatcher { IsEmptyMatcher }

/// `MATCHER(IsTrue, negation ? "is false" : "is true")`.
#[derive(Clone, Copy, Debug, Default)]
pub struct IsTrueMatcher;
impl MoreMatcher<bool> for IsTrueMatcher {
    fn match_and_explain(&self, value: &bool, _l: &mut String) -> bool { *value }
    fn describe_to(&self) -> String { "is true".to_owned() }
    fn describe_negation_to(&self) -> String { "is false".to_owned() }
}
pub fn is_true() -> IsTrueMatcher { IsTrueMatcher }

/// `MATCHER(IsFalse, negation ? "is true" : "is false")`.
#[derive(Clone, Copy, Debug, Default)]
pub struct IsFalseMatcher;
impl MoreMatcher<bool> for IsFalseMatcher {
    fn match_and_explain(&self, value: &bool, _l: &mut String) -> bool { !*value }
    fn describe_to(&self) -> String { "is false".to_owned() }
    fn describe_negation_to(&self) -> String { "is true".to_owned() }
}
pub fn is_false() -> IsFalseMatcher { IsFalseMatcher }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_matches_and_explains() {
        let mut s = String::new();
        assert!(is_empty().match_and_explain(&Vec::<i32>::new(), &mut s));
        assert!(!is_empty().match_and_explain(&vec![1, 2], &mut s));
        assert_eq!(s, "whose size is 2");
        assert_eq!(is_empty().describe_negation_to(), "isn't empty");
    }
    #[test]
    fn true_false() {
        let mut s = String::new();
        assert!(is_true().match_and_explain(&true, &mut s));
        assert!(!is_true().match_and_explain(&false, &mut s));
        assert!(is_false().match_and_explain(&false, &mut s));
    }
}
