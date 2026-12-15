//! Rust port of upstream Blender file `source/blender/blenlib/BLI_array_utils_c.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_array_utils_c.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 69;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Generic array iteration utilities. Omission: exact upstream span/spiral
//! traversal order is defined in `array_utils_c.cc` (not in this batch);
//! behaviour here follows the documented contract.

/// Iterate contiguous runs of items passing `test_fn`.
/// `span_step` starts as `[len, len]`; each call advances to the next run
/// `[start, end)` and returns its length, or `None` when exhausted.
/// With `use_wrap`, a run crossing the array end wraps (end < start).
/// With `use_delimit_bounds == false` (and no wrap), runs touching the
/// start/end bounds are excluded.
pub struct ArrayIterSpan<'a, T> {
    arr: &'a [T],
    use_wrap: bool,
    use_delimit_bounds: bool,
    next: usize,
    done: bool,
}
impl<'a, T> ArrayIterSpan<'a, T> {
    pub fn new(arr: &'a [T], use_wrap: bool, use_delimit_bounds: bool) -> Self {
        Self { arr, use_wrap, use_delimit_bounds, next: 0, done: arr.is_empty() }
    }
    /// Advance; returns `(span_step, span_len)` for the next run.
    pub fn next_span(&mut self, test_fn: impl Fn(&T) -> bool) -> Option<([usize; 2], usize)> {
        if self.done { return None; }
        let len = self.arr.len();
        let mut i = self.next;
        while i < len && !test_fn(&self.arr[i]) { i += 1; }
        if i >= len { self.done = true; return None; }
        let start = i;
        while i < len && test_fn(&self.arr[i]) { i += 1; }
        let mut end = i;
        let mut span_len = end - start;
        self.next = i;
        if self.use_wrap && start == 0 && end == len {
            self.done = true; // whole array is one wrapped run
        } else if self.use_wrap && end == len && test_fn(&self.arr[0]) && start != 0 {
            // Merge with the leading run.
            let mut lead = 0;
            while lead < start && test_fn(&self.arr[lead]) { lead += 1; }
            span_len += lead;
            end = lead;
            self.done = true;
            return Some(([start, end], span_len));
        }
        if !self.use_wrap && !self.use_delimit_bounds
            && (start == 0 || end == len) {
            return self.next_span(test_fn);
        }
        if self.next >= len { self.done = true; }
        Some(([start, end], span_len))
    }
}
/// Convenience wrapper matching the C signature shape.
pub fn bli_array_iter_span<T>(arr: &[T], use_wrap: bool, use_delimit_bounds: bool,
                              test_fn: impl Fn(&T) -> bool) -> Vec<([usize; 2], usize)> {
    let mut iter = ArrayIterSpan::new(arr, use_wrap, use_delimit_bounds);
    let mut out = Vec::new();
    while let Some(span) = iter.next_span(&test_fn) { out.push(span); }
    out
}
/// Spiral outward from `center` over a `[w, h]` grid; returns the first
/// coordinate whose item passes `test_fn` (nice for selection IDs).
pub fn bli_array_iter_spiral_square<T>(arr: &[T], shape: [i32; 2], center: [i32; 2],
                                       test_fn: impl Fn(&T) -> bool) -> Option<[i32; 2]> {
    let [w, h] = shape;
    let max_radius = w.max(h);
    for radius in 0..=max_radius {
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx.abs().max(dy.abs()) != radius { continue; }
                let (x, y) = (center[0] + dx, center[1] + dy);
                if x < 0 || y < 0 || x >= w || y >= h { continue; }
                if test_fn(&arr[(y * w + x) as usize]) { return Some([x, y]); }
            }
        }
    }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn spans_and_spiral() {
        let arr = [1, 1, 0, 1, 0, 1, 1];
        let spans = bli_array_iter_span(&arr, false, true, |v| *v == 1);
        assert_eq!(spans, vec![([0, 2], 2), ([3, 4], 1), ([5, 7], 2)]);
        let wrapped = bli_array_iter_span(&arr, true, true, |v| *v == 1);
        assert!(wrapped.iter().any(|(s, l)| *s == [5, 2] && *l == 4));
        let grid = [0, 0, 0, 0, 0, 1, 0, 0, 0];
        assert_eq!(bli_array_iter_spiral_square(&grid, [3, 3], [1, 1], |v| *v == 1),
                   Some([2, 1]));
    }
}
