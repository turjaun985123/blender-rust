//! Rust port of upstream Blender file `source/blender/blenlib/BLI_task_size_hints.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_task_size_hints.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 182;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! Relative task-size hints for the parallel scheduler: static (all equal),
//! individual lookup, or accumulated-range lookup.

use std::ops::Range;

/// Index range (upstream `IndexRange`): start + size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndexRange {
    pub start: i64,
    pub size: i64,
}
impl IndexRange {
    pub fn new(start: i64, size: i64) -> Self {
        Self { start, size }
    }
    pub fn from_begin_end(begin: i64, end: i64) -> Self {
        Self { start: begin, size: end - begin }
    }
    pub fn first(&self) -> i64 { self.start }
    pub fn one_after_last(&self) -> i64 { self.start + self.size }
    pub fn is_empty(&self) -> bool { self.size <= 0 }
    pub fn iter(&self) -> Range<i64> { self.start..self.one_after_last() }
    pub fn take_front(&self, n: i64) -> Self { Self::new(self.start, n) }
    pub fn drop_front(&self, n: i64) -> Self { Self::new(self.start + n, self.size - n) }
    pub fn shift(&self, offset: i64) -> Self { Self::new(self.start + offset, self.size) }
}
impl From<Range<i64>> for IndexRange {
    fn from(r: Range<i64>) -> Self {
        Self::from_begin_end(r.start, r.end)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskSizeHintsType {
    Static,
    IndividualLookup,
    AccumulatedLookup,
}

/// Type-erased hints (upstream class hierarchy + virtual lookups).
pub enum TaskSizeHints<'a> {
    Static { size: i64 },
    IndividualLookup {
        full_size: Option<i64>,
        lookup: &'a dyn Fn(IndexRange, &mut [i64]),
    },
    AccumulatedLookup {
        lookup: &'a dyn Fn(IndexRange) -> i64,
    },
}
impl TaskSizeHints<'_> {
    pub fn hint_type(&self) -> TaskSizeHintsType {
        match self {
            Self::Static { .. } => TaskSizeHintsType::Static,
            Self::IndividualLookup { .. } => TaskSizeHintsType::IndividualLookup,
            Self::AccumulatedLookup { .. } => TaskSizeHintsType::AccumulatedLookup,
        }
    }
    pub fn static_size(size: i64) -> Self {
        Self::Static { size }
    }
}

/// Whether the whole range is small enough for one thread.
pub fn use_single_thread(hints: &TaskSizeHints<'_>, range: IndexRange, threshold: i64) -> bool {
    match hints {
        TaskSizeHints::Static { size } => size * range.size <= threshold,
        TaskSizeHints::IndividualLookup { full_size, .. } => {
            full_size.map_or(false, |full| full <= threshold)
        }
        TaskSizeHints::AccumulatedLookup { lookup } => lookup(range) <= threshold,
    }
}

/// Hints from a per-index size function `(index) -> size`.
pub fn individual_task_sizes<F: Fn(i64) -> i64>(
    f: &F,
    full_size: Option<i64>,
) -> impl Fn(IndexRange, &mut [i64]) + '_ {
    let _ = full_size;
    move |range: IndexRange, sizes: &mut [i64]| {
        for (i, slot) in sizes.iter_mut().enumerate() {
            *slot = f(range.start + i as i64);
        }
    }
}

/// Hints from an O(1) accumulated-size function over a range.
pub fn accumulated_task_sizes<F: Fn(IndexRange) -> i64>(f: F) -> F {
    f
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn single_thread_decisions() {
        let range = IndexRange::new(0, 10);
        assert!(use_single_thread(&TaskSizeHints::static_size(2), range, 20));
        assert!(!use_single_thread(&TaskSizeHints::static_size(3), range, 20));
        let lookup = |r: IndexRange| r.size * 5;
        let hints = TaskSizeHints::AccumulatedLookup { lookup: &lookup };
        assert!(use_single_thread(&hints, range, 50));
        let ind = TaskSizeHints::IndividualLookup { full_size: Some(5), lookup: &|_, _| {} };
        assert!(use_single_thread(&ind, range, 10));
        let ind2 = TaskSizeHints::IndividualLookup { full_size: None, lookup: &|_, _| {} };
        assert!(!use_single_thread(&ind2, range, 10));
    }
}
