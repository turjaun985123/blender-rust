// Rust port of upstream Blender file `source/blender/blenlib/BLI_unique_sorted_indices.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_unique_sorted_indices.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 169;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// Helpers for sorted, duplicate-free index arrays used as masks:
// detecting consecutive runs that can be encoded as a range, slicing by
// content range, and splitting into range/span segments. Index values
// are generic over integer types convertible to `i64`.

/// Consecutive index range (`IndexRange`: start + size).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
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
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }
    pub fn first(&self) -> i64 {
        self.start
    }
    pub fn last(&self) -> i64 {
        self.start + self.size - 1
    }
    pub fn one_after_last(&self) -> i64 {
        self.start + self.size
    }
}

fn v<T: Copy + Into<i64>>(indices: &[T], i: usize) -> i64 {
    indices[i].into()
}

/// True when non-empty indices are consecutive.
pub fn non_empty_is_range<T: Copy + Into<i64>>(indices: &[T]) -> bool {
    debug_assert!(!indices.is_empty());
    v(indices, indices.len() - 1) - v(indices, 0) == indices.len() as i64 - 1
}

/// Range encoded by consecutive indices.
pub fn non_empty_as_range<T: Copy + Into<i64>>(indices: &[T]) -> IndexRange {
    debug_assert!(!indices.is_empty() && non_empty_is_range(indices));
    IndexRange::new(v(indices, 0), indices.len() as i64)
}

pub fn non_empty_as_range_try<T: Copy + Into<i64>>(indices: &[T]) -> Option<IndexRange> {
    if non_empty_is_range(indices) {
        Some(non_empty_as_range(indices))
    } else {
        None
    }
}

/// Amount of consecutive indices at the start, in O(log n).
pub fn find_size_of_next_range<T: Copy + Into<i64>>(indices: &[T]) -> i64 {
    debug_assert!(!indices.is_empty());
    let offset = v(indices, 0);
    // First position where value - offset > index (binary search).
    let mut lo = 0usize;
    let mut hi = indices.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if v(indices, mid) - offset > mid as i64 {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo as i64
}

/// Slice (as a range over positions) of indices whose values lie in
/// `range`.
pub fn find_content_range<T: Copy + Into<i64>>(indices: &[T], range: IndexRange) -> IndexRange {
    if indices.is_empty() || range.is_empty() {
        return IndexRange::default();
    }
    let begin = indices.partition_point(|&x| x.into() < range.first());
    let end = begin + indices[begin..].partition_point(|&x| x.into() <= range.last());
    IndexRange::from_begin_end(begin as i64, end as i64)
}

/// Amount of indices before the next run of at least `min_range_size`
/// consecutive indices starts (or the whole span).
pub fn find_size_until_next_range<T: Copy + Into<i64>>(indices: &[T], min_range_size: i64) -> i64 {
    debug_assert!(!indices.is_empty());
    let mut current_range_size = 1i64;
    let mut last_value = v(indices, 0);
    for i in 1..indices.len() {
        let current_value = v(indices, i);
        if current_value == last_value + 1 {
            current_range_size += 1;
            if current_range_size >= min_range_size {
                return i as i64 - min_range_size + 1;
            }
        } else {
            current_range_size = 1;
        }
        last_value = current_value;
    }
    indices.len() as i64
}

/// One segment of [`split_to_ranges_and_spans`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Segment<'a, T> {
    Range(IndexRange),
    Span(&'a [T]),
}

/// Split indices into range/span segments; runs of at least
/// `range_threshold` consecutive indices become ranges. Appends to
/// `segments` and returns how many were added.
pub fn split_to_ranges_and_spans<'a, T: Copy + Into<i64>>(
    indices: &'a [T],
    range_threshold: i64,
    segments: &mut Vec<Segment<'a, T>>,
) -> i64 {
    debug_assert!(range_threshold >= 1);
    let old_len = segments.len();
    let mut remaining = indices;
    while !remaining.is_empty() {
        if let Some(range) = non_empty_as_range_try(remaining) {
            segments.push(Segment::Range(range));
            break;
        }
        let head_len = (range_threshold as usize).min(remaining.len());
        if non_empty_is_range(&remaining[..head_len]) {
            let segment_size = find_size_of_next_range(remaining) as usize;
            segments.push(Segment::Range(IndexRange::new(v(remaining, 0), segment_size as i64)));
            remaining = &remaining[segment_size..];
            continue;
        }
        let segment_size = find_size_until_next_range(remaining, range_threshold) as usize;
        let segment = &remaining[..segment_size];
        match non_empty_as_range_try(segment) {
            Some(range) => segments.push(Segment::Range(range)),
            None => segments.push(Segment::Span(segment)),
        }
        remaining = &remaining[segment_size..];
    }
    (segments.len() - old_len) as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn range_detection() {
        assert!(non_empty_is_range(&[3, 4, 5, 6]));
        assert!(!non_empty_is_range(&[3, 4, 6]));
        assert_eq!(non_empty_as_range(&[3, 4, 5]), IndexRange::new(3, 3));
        assert_eq!(find_size_of_next_range(&[3, 4, 5, 6, 8, 9]), 4);
        assert_eq!(find_size_until_next_range(&[1, 2, 4, 6, 7, 8, 9, 10, 13], 4), 3);
    }
    #[test]
    fn content_range_and_split() {
        let indices = [1, 3, 4, 5, 9, 10];
        assert_eq!(
            find_content_range(&indices, IndexRange::new(3, 7)),
            IndexRange::from_begin_end(1, 5) // upstream excludes one_after_last (10)
        );
        assert_eq!(
            find_content_range(&indices, IndexRange::new(6, 3)),
            IndexRange::from_begin_end(4, 4)
        );
        let mut segments = Vec::new();
        let added = split_to_ranges_and_spans(&[1, 3, 4, 5, 6, 9, 11, 12, 13, 14], 4, &mut segments);
        assert_eq!(added, 4);
        // Upstream `split_to_ranges_and_spans` runs the pre-range segment
        // through `non_empty_as_range_try`, and a single index is trivially
        // consecutive, so the lone 1 (and lone 9 below) become size-1
        // ranges, not spans. (The implementation already matched upstream;
        // the previous Span expectations were wrong.)
        assert_eq!(segments[0], Segment::Range(IndexRange::new(1, 1)));
        assert_eq!(segments[1], Segment::Range(IndexRange::new(3, 4)));
        assert_eq!(segments[2], Segment::Range(IndexRange::new(9, 1)));
        assert_eq!(segments[3], Segment::Range(IndexRange::new(11, 4)));
    }
}
