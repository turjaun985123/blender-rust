//! Rust port of upstream `extern/gmock/include/gmock/gmock-cardinalities.h` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., GoogleMock; see extern/gmock/LICENSE); CMake file GPL-2.0-or-later (Blender Foundation)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/gmock/include/gmock/gmock-cardinalities.h";
pub const ORIGINAL_LINES: u32 = 159;
pub const STATUS: &str = "written";

use std::sync::Arc;
pub trait CardinalityInterface: Send + Sync {
    fn conservative_lower_bound(&self) -> i32 { 0 }
    fn conservative_upper_bound(&self) -> i32 { i32::MAX }
    fn is_satisfied_by_call_count(&self, call_count: i32) -> bool;
    fn is_saturated_by_call_count(&self, call_count: i32) -> bool;
    fn describe_to(&self) -> String;
}
#[derive(Clone, Default)]
pub struct Cardinality { impl_: Option<Arc<dyn CardinalityInterface>> }
impl Cardinality {
    pub fn new(impl_: Arc<dyn CardinalityInterface>) -> Self { Self { impl_: Some(impl_) } }
    pub fn is_null(&self) -> bool { self.impl_.is_none() }
    pub fn conservative_lower_bound(&self) -> i32 {
        self.impl_.as_ref().map_or(0, |i| i.conservative_lower_bound()) }
    pub fn conservative_upper_bound(&self) -> i32 {
        self.impl_.as_ref().map_or(i32::MAX, |i| i.conservative_upper_bound()) }
    pub fn is_satisfied_by_call_count(&self, n: i32) -> bool {
        self.impl_.as_ref().map_or(false, |i| i.is_satisfied_by_call_count(n)) }
    pub fn is_saturated_by_call_count(&self, n: i32) -> bool {
        self.impl_.as_ref().map_or(false, |i| i.is_saturated_by_call_count(n)) }
    pub fn is_over_saturated_by_call_count(&self, n: i32) -> bool {
        self.is_saturated_by_call_count(n) && !self.is_satisfied_by_call_count(n) }
    pub fn describe_to(&self) -> String {
        self.impl_.as_ref().map_or_else(|| "null cardinality".into(), |i| i.describe_to()) }
    pub fn describe_actual_call_count_to(actual: i32) -> String {
        match actual { 0 => "never called".into(), 1 => "called once".into(),
                       n => format!("called {n} times") }
    }
}
struct RangeCardinality { min: i32, max: i32 } // max = INT_MAX for AtLeast/AnyNumber
impl CardinalityInterface for RangeCardinality {
    fn conservative_lower_bound(&self) -> i32 { self.min }
    fn conservative_upper_bound(&self) -> i32 { self.max }
    fn is_satisfied_by_call_count(&self, n: i32) -> bool { n >= self.min && n <= self.max }
    fn is_saturated_by_call_count(&self, n: i32) -> bool { n >= self.max }
    fn describe_to(&self) -> String {
        if self.min == 0 && self.max == i32::MAX { "any number of times".into() }
        else if self.min == self.max { format!("exactly {} times", self.min) }
        else if self.max == i32::MAX { format!("at least {} times", self.min) }
        else if self.min == 0 { format!("at most {} times", self.max) }
        else { format!("between {} and {} times", self.min, self.max) }
    }
}
pub fn make_cardinality(impl_: Arc<dyn CardinalityInterface>) -> Cardinality { Cardinality::new(impl_) }
pub fn at_least(n: i32) -> Cardinality {
    Cardinality::new(Arc::new(RangeCardinality { min: n, max: i32::MAX })) }
pub fn at_most(n: i32) -> Cardinality {
    Cardinality::new(Arc::new(RangeCardinality { min: 0, max: n })) }
pub fn any_number() -> Cardinality {
    Cardinality::new(Arc::new(RangeCardinality { min: 0, max: i32::MAX })) }
pub fn between(min: i32, max: i32) -> Cardinality {
    Cardinality::new(Arc::new(RangeCardinality { min, max })) }
pub fn exactly(n: i32) -> Cardinality {
    Cardinality::new(Arc::new(RangeCardinality { min: n, max: n })) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn cardinalities() {
        assert!(exactly(2).is_satisfied_by_call_count(2));
        assert!(exactly(2).is_over_saturated_by_call_count(3));
        assert!(!exactly(2).is_saturated_by_call_count(1));
        assert!(at_least(1).is_satisfied_by_call_count(100));
        assert!(at_most(1).is_satisfied_by_call_count(0));
        assert!(any_number().is_satisfied_by_call_count(0));
        assert!(between(1, 3).is_satisfied_by_call_count(3));
        assert_eq!(Cardinality::describe_actual_call_count_to(1), "called once");
        assert!(Cardinality::default().is_null());
    }
}
