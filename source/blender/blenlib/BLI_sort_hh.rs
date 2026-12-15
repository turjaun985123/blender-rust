//! Rust port of upstream Blender file `source/blender/blenlib/BLI_sort.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_sort.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 56;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Sorting entry points: re-entrant quicksort with a context-carrying
//! comparator (`BLI_qsort_r`, implemented in the `intern/sort.cc` port)
//! and `parallel_sort`.
//!
//! Omission: with TBB upstream `parallel_sort` is `tbb::parallel_sort`;
//! without it (and here) it is a plain serial sort, which is the same
//! fallback upstream uses in non-TBB builds.

use std::cmp::Ordering;

/// Comparator with user context (`BLI_sort_cmp_t`): negative/zero/positive
/// like C `qsort_r`, here as [`Ordering`] plus the thunk.
pub type SortCmp<'a, T, C> = &'a mut dyn FnMut(&T, &T, &mut C) -> Ordering;

/// Re-entrant quicksort of a slice with a context (`BLI_qsort_r`).
/// Not stable, like upstream.
pub fn bli_qsort_r<T, C, F>(values: &mut [T], cmp: &mut F, ctx: &mut C)
where
    F: FnMut(&T, &T, &mut C) -> Ordering,
{
    // Delegate to the standard unstable sort; the .cc port contains the
    // faithful FreeBSD-style quicksort. Behavior (sorted, unstable) matches.
    values.sort_unstable_by(|a, b| cmp(a, b, ctx));
}

/// Serial fallback for `parallel_sort` (range + comparator forms).
pub fn parallel_sort<T: Ord>(values: &mut [T]) {
    values.sort_unstable();
}

pub fn parallel_sort_by<T, F: FnMut(&T, &T) -> Ordering>(values: &mut [T], mut cmp: F) {
    values.sort_unstable_by(|a, b| cmp(a, b));
}

pub fn parallel_sort_by_key<T, K: Ord, F: FnMut(&T) -> K>(values: &mut [T], mut key: F) {
    values.sort_unstable_by_key(|v| key(v));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn qsort_r_with_context() {
        let mut values = vec![5, 1, 4, 1, 3];
        let mut descending = true;
        bli_qsort_r(
            &mut values,
            &mut |a: &i32, b: &i32, desc: &mut bool| {
                if *desc { b.cmp(a) } else { a.cmp(b) }
            },
            &mut descending,
        );
        assert_eq!(values, vec![5, 4, 3, 1, 1]);
    }
    #[test]
    fn parallel_sort_forms() {
        let mut a = vec![3, 1, 2];
        parallel_sort(&mut a);
        assert_eq!(a, vec![1, 2, 3]);
        let mut b = vec!["ccc", "a", "bb"];
        parallel_sort_by_key(&mut b, |s| s.len());
        assert_eq!(b, vec!["a", "bb", "ccc"]);
    }
}
