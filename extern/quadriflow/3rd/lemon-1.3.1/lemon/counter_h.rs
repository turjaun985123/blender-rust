//! Port of `extern/quadriflow/3rd/lemon-1.3.1/lemon/counter.h`
//! (LEMON 1.3.1, EGRES; Boost Software License 1.0, see upstream LICENSE).
//! Reimplemented in Rust; no verbatim C++.
//!
//! Step/event counters with hierarchical subcounters. A [`Counter`]
//! reports `title + count` on drop (to stderr, or into a shared report
//! sink when one is supplied, which keeps tests quiet). A
//! [`SubCounter`] accumulates privately and adds its total to the
//! parent on drop, reporting itself first — so nested reports print
//! innermost-first, as in LEMON. [`NoSubCounter`] forwards every
//! operation straight to the parent and reports nothing; [`NoCounter`]
//! does nothing at all. Both no-op variants keep the same interface so
//! counting can be compiled away by swapping types.

pub const ORIGINAL_PATH: &str =
    "extern/quadriflow/3rd/lemon-1.3.1/lemon/counter.h";
pub const ORIGINAL_LINES: u32 = 249;
pub const STATUS: &str = "written";

use std::cell::RefCell;
use std::ops::{AddAssign, SubAssign};
use std::rc::Rc;

/// Shared report sink: lines that would have been printed.
pub type ReportSink = Rc<RefCell<Vec<String>>>;

fn emit(sink: &Option<ReportSink>, line: String) {
    match sink {
        Some(s) => s.borrow_mut().push(line),
        None => eprintln!("{line}"),
    }
}

/// Common counter interface (`++`, `--`, `+=`, `-=`, value, reset).
pub trait CounterLike {
    fn increment(&mut self) -> i64;
    fn decrement(&mut self) -> i64;
    fn add(&mut self, c: i64);
    fn value(&self) -> i64;
    fn reset(&mut self, c: i64);
}

#[derive(Clone, Debug)]
pub struct Counter {
    title: String,
    count: Rc<RefCell<i64>>,
    sink: Option<ReportSink>,
    report: bool,
}
impl Counter {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            count: Rc::new(RefCell::new(0)),
            sink: None,
            report: true,
        }
    }
    pub fn with_sink(title: impl Into<String>, sink: ReportSink) -> Self {
        Self {
            title: title.into(),
            count: Rc::new(RefCell::new(0)),
            sink: Some(sink),
            report: true,
        }
    }
    /// Suppress the drop report (value still tracked).
    pub fn silent(mut self) -> Self {
        self.report = false;
        self
    }
    pub fn sub_counter(&self, title: impl Into<String>) -> SubCounter {
        SubCounter {
            title: title.into(),
            count: Rc::new(RefCell::new(0)),
            parent: Rc::clone(&self.count),
            sink: self.sink.clone(),
            report: true,
        }
    }
    pub fn no_sub_counter(&self) -> NoSubCounter {
        NoSubCounter {
            parent: Rc::clone(&self.count),
        }
    }
    fn cell(&self) -> Rc<RefCell<i64>> {
        Rc::clone(&self.count)
    }
}
impl CounterLike for Counter {
    fn increment(&mut self) -> i64 {
        *self.count.borrow_mut() += 1;
        self.value()
    }
    fn decrement(&mut self) -> i64 {
        *self.count.borrow_mut() -= 1;
        self.value()
    }
    fn add(&mut self, c: i64) {
        *self.count.borrow_mut() += c;
    }
    fn value(&self) -> i64 {
        *self.count.borrow()
    }
    fn reset(&mut self, c: i64) {
        *self.count.borrow_mut() = c;
    }
}
impl AddAssign<i64> for Counter {
    fn add_assign(&mut self, rhs: i64) {
        self.add(rhs);
    }
}
impl SubAssign<i64> for Counter {
    fn sub_assign(&mut self, rhs: i64) {
        self.add(-rhs);
    }
}
impl Drop for Counter {
    fn drop(&mut self) {
        if self.report {
            emit(&self.sink, format!("{}{}", self.title, self.value()));
        }
    }
}

/// Subcounter: private count, folded into the parent on drop.
#[derive(Debug)]
pub struct SubCounter {
    title: String,
    count: Rc<RefCell<i64>>,
    parent: Rc<RefCell<i64>>,
    sink: Option<ReportSink>,
    report: bool,
}
impl SubCounter {
    pub fn sub_counter(&self, title: impl Into<String>) -> SubCounter {
        SubCounter {
            title: title.into(),
            count: Rc::new(RefCell::new(0)),
            parent: Rc::clone(&self.count),
            sink: self.sink.clone(),
            report: true,
        }
    }
    pub fn no_sub_counter(&self) -> NoSubCounter {
        NoSubCounter {
            parent: Rc::clone(&self.count),
        }
    }
    pub fn silent(mut self) -> Self {
        self.report = false;
        self
    }
}
impl CounterLike for SubCounter {
    fn increment(&mut self) -> i64 {
        *self.count.borrow_mut() += 1;
        self.value()
    }
    fn decrement(&mut self) -> i64 {
        *self.count.borrow_mut() -= 1;
        self.value()
    }
    fn add(&mut self, c: i64) {
        *self.count.borrow_mut() += c;
    }
    fn value(&self) -> i64 {
        *self.count.borrow()
    }
    fn reset(&mut self, c: i64) {
        *self.count.borrow_mut() = c;
    }
}
impl AddAssign<i64> for SubCounter {
    fn add_assign(&mut self, rhs: i64) {
        self.add(rhs);
    }
}
impl SubAssign<i64> for SubCounter {
    fn sub_assign(&mut self, rhs: i64) {
        self.add(-rhs);
    }
}
impl Drop for SubCounter {
    fn drop(&mut self) {
        if self.report {
            emit(&self.sink, format!("{}{}", self.title, self.value()));
        }
        *self.parent.borrow_mut() += self.value();
    }
}

/// Forwarding subcounter: operations hit the parent immediately, its
/// own value is always 0, and nothing is reported.
#[derive(Debug)]
pub struct NoSubCounter {
    parent: Rc<RefCell<i64>>,
}
impl NoSubCounter {
    pub fn from_counter(parent: &Counter) -> Self {
        Self {
            parent: parent.cell(),
        }
    }
}
impl CounterLike for NoSubCounter {
    fn increment(&mut self) -> i64 {
        *self.parent.borrow_mut() += 1;
        0
    }
    fn decrement(&mut self) -> i64 {
        *self.parent.borrow_mut() -= 1;
        0
    }
    fn add(&mut self, c: i64) {
        *self.parent.borrow_mut() += c;
    }
    fn value(&self) -> i64 {
        0
    }
    fn reset(&mut self, _c: i64) {}
}
impl AddAssign<i64> for NoSubCounter {
    fn add_assign(&mut self, rhs: i64) {
        self.add(rhs);
    }
}
impl SubAssign<i64> for NoSubCounter {
    fn sub_assign(&mut self, rhs: i64) {
        self.add(-rhs);
    }
}

/// Do-nothing counter with the same interface.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoCounter;
impl NoCounter {
    pub fn new(_title: impl Into<String>) -> Self {
        Self
    }
    pub fn sub_counter(&self) -> NoCounter {
        NoCounter
    }
    pub fn no_sub_counter(&self) -> NoCounter {
        NoCounter
    }
}
impl CounterLike for NoCounter {
    fn increment(&mut self) -> i64 {
        0
    }
    fn decrement(&mut self) -> i64 {
        0
    }
    fn add(&mut self, _c: i64) {}
    fn value(&self) -> i64 {
        0
    }
    fn reset(&mut self, _c: i64) {}
}
impl AddAssign<i64> for NoCounter {
    fn add_assign(&mut self, _rhs: i64) {}
}
impl SubAssign<i64> for NoCounter {
    fn sub_assign(&mut self, _rhs: i64) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subcounters_fold_into_parent_innermost_first() {
        let sink: ReportSink = Rc::new(RefCell::new(Vec::new()));
        {
            let mut ops = Counter::with_sink("Operations: ", Rc::clone(&sink));
            {
                let mut assign = ops.sub_counter("Assignments: ");
                let mut compare = ops.sub_counter("Comparisons: ");
                assign += 57;
                for _ in 0..45 {
                    compare.increment();
                }
                assert_eq!(ops.value(), 0); // not folded until drop
            }
            assert_eq!(ops.value(), 102);
            ops.increment();
        }
        assert_eq!(
            *sink.borrow(),
            vec![
                "Comparisons: 45".to_string(),
                "Assignments: 57".to_string(),
                "Operations: 103".to_string(),
            ]
        );
    }
    #[test]
    fn no_variants() {
        let mut ops = Counter::new("x").silent();
        let mut fwd = ops.no_sub_counter();
        fwd += 3;
        fwd.increment();
        assert_eq!(fwd.value(), 0);
        assert_eq!(ops.value(), 4);
        ops.reset(0);
        assert_eq!(ops.value(), 0);
        let mut none = NoCounter::new("ignored");
        none += 10;
        assert_eq!(none.increment(), 0);
        assert_eq!(none.value(), 0);
    }
}
