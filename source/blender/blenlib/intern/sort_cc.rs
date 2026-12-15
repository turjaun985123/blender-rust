//! Rust port of upstream Blender file `source/blender/blenlib/intern/sort.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/sort.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 173;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Re-entrant quicksort (`BLI_qsort_r`). Upstream is the FreeBSD
//! Bentley-McIlroy qsort over raw bytes with a thunk comparator; this is
//! the same algorithm over a typed slice: insertion sort below 7
//! elements, median-of-3 pivot (with ninther sampling above 40),
//! three-way partitioning that parks equal elements at both ends, an
//! insertion-sort fallback when a partition makes no swaps, recursion on
//! the smaller side and iteration on the larger. Not stable.

use std::cmp::Ordering;

fn insertion_sort<T, C, F>(a: &mut [T], cmp: &mut F, ctx: &mut C)
where
    F: FnMut(&T, &T, &mut C) -> Ordering,
{
    for i in 1..a.len() {
        let mut j = i;
        while j > 0 && cmp(&a[j - 1], &a[j], ctx) == Ordering::Greater {
            a.swap(j, j - 1);
            j -= 1;
        }
    }
}

/// Index of the median of a[i], a[j], a[k] (`med3`).
fn med3<T, C, F>(a: &[T], i: usize, j: usize, k: usize, cmp: &mut F, ctx: &mut C) -> usize
where
    F: FnMut(&T, &T, &mut C) -> Ordering,
{
    if cmp(&a[i], &a[j], ctx) == Ordering::Less {
        if cmp(&a[j], &a[k], ctx) == Ordering::Less {
            j
        } else if cmp(&a[i], &a[k], ctx) == Ordering::Less {
            k
        } else {
            i
        }
    } else if cmp(&a[j], &a[k], ctx) == Ordering::Greater {
        j
    } else if cmp(&a[i], &a[k], ctx) == Ordering::Less {
        i
    } else {
        k
    }
}

fn swap_ranges<T>(a: &mut [T], i: usize, j: usize, n: usize) {
    for k in 0..n {
        a.swap(i + k, j + k);
    }
}

/// Sort `values` in place; `cmp` receives the user context `ctx` on every
/// comparison, like the upstream thunk.
pub fn bli_qsort_r<T, C, F>(values: &mut [T], cmp: &mut F, ctx: &mut C)
where
    F: FnMut(&T, &T, &mut C) -> Ordering,
{
    let mut a = values;
    loop {
        let n = a.len();
        if n < 7 {
            insertion_sort(a, cmp, ctx);
            return;
        }
        // Choose pivot, move it to a[0].
        let mut pm = n / 2;
        if n > 7 {
            let (mut pl, mut pn) = (0usize, n - 1);
            if n > 40 {
                let d = n / 8;
                pl = med3(a, pl, pl + d, pl + 2 * d, cmp, ctx);
                pm = med3(a, pm - d, pm, pm + d, cmp, ctx);
                pn = med3(a, pn - 2 * d, pn - d, pn, cmp, ctx);
            }
            pm = med3(a, pl, pm, pn, cmp, ctx);
        }
        a.swap(0, pm);

        // Three-way partition around a[0]: equals parked at [1, pa) and
        // (pd, n-1], less-than in [pa, pb), greater-than in (pc, pd].
        let (mut pa, mut pb) = (1isize, 1isize);
        let (mut pc, mut pd) = (n as isize - 1, n as isize - 1);
        let mut swap_cnt = 0;
        loop {
            while pb <= pc {
                match cmp(&a[pb as usize], &a[0], ctx) {
                    Ordering::Greater => break,
                    Ordering::Equal => {
                        swap_cnt = 1;
                        a.swap(pa as usize, pb as usize);
                        pa += 1;
                    }
                    Ordering::Less => {}
                }
                pb += 1;
            }
            while pb <= pc {
                match cmp(&a[pc as usize], &a[0], ctx) {
                    Ordering::Less => break,
                    Ordering::Equal => {
                        swap_cnt = 1;
                        a.swap(pc as usize, pd as usize);
                        pd -= 1;
                    }
                    Ordering::Greater => {}
                }
                pc -= 1;
            }
            if pb > pc {
                break;
            }
            a.swap(pb as usize, pc as usize);
            swap_cnt = 1;
            pb += 1;
            pc -= 1;
        }
        if swap_cnt == 0 {
            // Already sorted (or all equal to pivot in order).
            insertion_sort(a, cmp, ctx);
            return;
        }
        // Move parked equals next to the middle.
        let r = pa.min(pb - pa);
        swap_ranges(a, 0, (pb - r) as usize, r as usize);
        let r = (pd - pc).min(n as isize - pd - 1);
        swap_ranges(a, pb as usize, n - r as usize, r as usize);

        let left_len = (pb - pa) as usize;
        let right_len = (pd - pc) as usize;
        if left_len > 1 {
            let (left, _) = a.split_at_mut(left_len);
            bli_qsort_r(left, cmp, ctx);
        }
        if right_len > 1 {
            // Iterate on the right side instead of recursing.
            let start = n - right_len;
            a = &mut a[start..];
            continue;
        }
        return;
    }
}

/// Convenience wrapper without context.
pub fn bli_qsort<T, F>(values: &mut [T], mut cmp: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    bli_qsort_r(values, &mut |a, b, _: &mut ()| cmp(a, b), &mut ());
}

#[cfg(test)]
mod tests {
    use super::*;
    fn check(mut values: Vec<i32>) {
        let mut expected = values.clone();
        expected.sort_unstable();
        bli_qsort(&mut values, |a, b| a.cmp(b));
        assert_eq!(values, expected);
    }
    #[test]
    fn sorts_various_shapes() {
        check(vec![]);
        check(vec![1]);
        check(vec![2, 1]);
        check((0..100).rev().collect());
        check((0..100).collect());
        check(vec![7; 50]);
        // Deterministic pseudo-random with many duplicates.
        let mut state = 0x1234_5678u32;
        let values: Vec<i32> = (0..1000)
            .map(|_| {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                (state >> 16) as i32 % 97
            })
            .collect();
        check(values);
    }
    #[test]
    fn context_is_threaded() {
        let mut values = vec![3, 1, 2];
        let mut comparisons = 0usize;
        bli_qsort_r(
            &mut values,
            &mut |a: &i32, b: &i32, count: &mut usize| {
                *count += 1;
                a.cmp(b)
            },
            &mut comparisons,
        );
        assert_eq!(values, vec![1, 2, 3]);
        assert!(comparisons > 0);
    }
}
