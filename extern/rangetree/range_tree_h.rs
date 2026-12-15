//! Rust mirror of `extern/rangetree/range_tree.h` (Blender, commit 7d892b4e).
//!
//! Public API of RangeTree (https://github.com/ideasman42/rangetree-c):
//! a set of still-available unsigned integers in `[min, max]`, stored
//! as disjoint inclusive intervals. Values can be taken out and later
//! released back, merging with neighbouring intervals.
//!
//! License: Apache-2.0 with a modified Section 6 (Trademarks),
//! Copyright (c) 2016 Campbell Barton. See the header of the upstream
//! file for the full text. This is an independent Rust re-expression
//! of the declared API, not a copy of the C source.
//!
//! In C, `RangeTreeUInt` is opaque and heap-allocated
//! (`range_tree_uint_alloc` / `range_tree_uint_free` /
//! `range_tree_uint_copy`); here it is an owned value type and
//! `Clone` plays the role of the copy function. The implementation
//! lives in the sibling `intern/range_tree_c` module; this header
//! module carries the same behaviour in self-contained form, as
//! files in this tree are not module-wired to each other yet.

pub const ORIGINAL_PATH: &str = "extern/rangetree/range_tree.h";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";

/// Available values as sorted, disjoint, non-adjacent inclusive
/// intervals `(min, max)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RangeTreeUInt {
    range: [u32; 2],
    intervals: Vec<(u32, u32)>,
}

impl RangeTreeUInt {
    /// `range_tree_uint_alloc(min, max)`: every value in `[min, max]`
    /// starts out available. Panics if `min > max` (undefined in C).
    pub fn alloc(min: u32, max: u32) -> Self {
        assert!(min <= max, "range_tree_uint_alloc: min > max");
        Self { range: [min, max], intervals: vec![(min, max)] }
    }

    /// The `[min, max]` bounds the tree was created with.
    pub fn range(&self) -> [u32; 2] {
        self.range
    }

    /// The currently available intervals, sorted and merged.
    pub fn intervals(&self) -> &[(u32, u32)] {
        &self.intervals
    }

    /// `range_tree_uint_has`: true if `value` is still available.
    /// The C version asserts `value` is inside the tree's range.
    pub fn has(&self, value: u32) -> bool {
        debug_assert!(value >= self.range[0] && value <= self.range[1]);
        self.intervals.iter().any(|&(lo, hi)| lo <= value && value <= hi)
    }

    /// `range_tree_uint_take`: remove `value`; it must be available.
    pub fn take(&mut self, value: u32) {
        assert!(self.retake(value), "range_tree_uint_take: value not available");
    }

    /// `range_tree_uint_retake`: remove `value` if available,
    /// returning whether it was.
    pub fn retake(&mut self, value: u32) -> bool {
        let Some(i) = self.intervals.iter().position(|&(lo, hi)| lo <= value && value <= hi)
        else {
            return false;
        };
        let (lo, hi) = self.intervals[i];
        match (lo == value, hi == value) {
            (true, true) => {
                self.intervals.remove(i);
            }
            (true, false) => self.intervals[i].0 = value + 1,
            (false, true) => self.intervals[i].1 = value - 1,
            (false, false) => {
                self.intervals[i].1 = value - 1;
                self.intervals.insert(i + 1, (value + 1, hi));
            }
        }
        true
    }

    /// `range_tree_uint_take_any`: remove and return the lowest
    /// available value. Panics if none remain (undefined in C).
    pub fn take_any(&mut self) -> u32 {
        let value = self.intervals.first().expect("range_tree_uint_take_any: empty").0;
        self.take(value);
        value
    }

    /// `range_tree_uint_release`: return a previously taken `value`,
    /// merging with adjacent intervals where they touch.
    pub fn release(&mut self, value: u32) {
        debug_assert!(!self.has(value), "range_tree_uint_release: value not taken");
        let pos = self.intervals.partition_point(|&(_, hi)| hi < value);
        let touch_prev = pos > 0 && self.intervals[pos - 1].1.checked_add(1) == Some(value);
        let touch_next =
            pos < self.intervals.len() && value.checked_add(1) == Some(self.intervals[pos].0);
        match (touch_prev, touch_next) {
            (true, true) => {
                let hi = self.intervals[pos].1;
                self.intervals[pos - 1].1 = hi;
                self.intervals.remove(pos);
            }
            (true, false) => self.intervals[pos - 1].1 = value,
            (false, true) => self.intervals[pos].0 = value,
            (false, false) => self.intervals.insert(pos, (value, value)),
        }
    }
}

// Free-function forms mirroring the C names one-to-one. `free` has
// no counterpart: dropping the value releases it.

pub fn range_tree_uint_alloc(min: u32, max: u32) -> RangeTreeUInt {
    RangeTreeUInt::alloc(min, max)
}

pub fn range_tree_uint_copy(rt_src: &RangeTreeUInt) -> RangeTreeUInt {
    rt_src.clone()
}

pub fn range_tree_uint_has(rt: &RangeTreeUInt, value: u32) -> bool {
    rt.has(value)
}

pub fn range_tree_uint_take(rt: &mut RangeTreeUInt, value: u32) {
    rt.take(value)
}

pub fn range_tree_uint_retake(rt: &mut RangeTreeUInt, value: u32) -> bool {
    rt.retake(value)
}

pub fn range_tree_uint_take_any(rt: &mut RangeTreeUInt) -> u32 {
    rt.take_any()
}

pub fn range_tree_uint_release(rt: &mut RangeTreeUInt, value: u32) {
    rt.release(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn take_release_round_trip() {
        let mut rt = range_tree_uint_alloc(0, 9);
        assert!(range_tree_uint_has(&rt, 5));
        range_tree_uint_take(&mut rt, 5);
        assert!(!range_tree_uint_has(&rt, 5));
        assert_eq!(rt.intervals(), &[(0, 4), (6, 9)]);
        assert!(!range_tree_uint_retake(&mut rt, 5));
        range_tree_uint_release(&mut rt, 5);
        assert_eq!(rt.intervals(), &[(0, 9)]);
    }

    #[test]
    fn edges_and_take_any() {
        let mut rt = RangeTreeUInt::alloc(3, 5);
        assert_eq!(rt.take_any(), 3);
        rt.take(5);
        assert_eq!(rt.intervals(), &[(4, 4)]);
        rt.release(5);
        rt.release(3);
        assert_eq!(rt.intervals(), &[(3, 5)]);
        assert_eq!(range_tree_uint_copy(&rt), rt);
    }

    #[test]
    fn single_value_and_extremes() {
        let mut rt = RangeTreeUInt::alloc(u32::MAX, u32::MAX);
        assert_eq!(rt.take_any(), u32::MAX);
        rt.release(u32::MAX);
        assert!(rt.has(u32::MAX));
    }
}
