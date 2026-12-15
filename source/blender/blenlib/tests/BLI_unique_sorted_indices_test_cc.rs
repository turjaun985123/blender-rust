// Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_unique_sorted_indices_test.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.
// Self-contained minimal local subject (unique-sorted-indices helpers) below the header consts.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_unique_sorted_indices_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 89;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject: IndexRange + unique_sorted_indices helpers ----

#[derive(Debug, Clone, Copy, Eq, Default)]
pub struct IndexRange {
    pub start: i64,
    pub size: i64,
}

/// Upstream `IndexRange::operator==` (BLI_index_range.hh):
/// `a.size_ == b.size_ && (a.start_ == b.start_ || a.size_ == 0)`.
/// All empty ranges are equal regardless of their start. This matters
/// for `find_content_range`, which returns
/// `IndexRange::from_begin_end(begin, end_exclusive)` verbatim: for
/// data entirely below the queried range that is e.g. `(4, 0)`, which
/// upstream compares equal to the default `IndexRange()` `(0, 0)`.
/// A derived structural `PartialEq` made that comparison fail.
impl PartialEq for IndexRange {
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size && (self.start == other.start || self.size == 0)
    }
}
impl IndexRange {
    pub fn new(start: i64, size: i64) -> Self {
        Self { start, size }
    }
    /// C++ `IndexRange(size)` constructor: starts at 0.
    pub fn from_size(size: i64) -> Self {
        Self { start: 0, size }
    }
    pub fn from_begin_size(begin: i64, size: i64) -> Self {
        Self::new(begin, size)
    }
    pub fn from_begin_end(begin: i64, end: i64) -> Self {
        Self::new(begin, end - begin)
    }
    pub fn from_begin_end_inclusive(begin: i64, end: i64) -> Self {
        Self::new(begin, end - begin + 1)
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
}

pub fn non_empty_is_range(indices: &[i32]) -> bool {
    assert!(!indices.is_empty());
    i64::from(indices[indices.len() - 1] - indices[0]) == indices.len() as i64 - 1
}

pub fn non_empty_as_range(indices: &[i32]) -> IndexRange {
    assert!(!indices.is_empty());
    assert!(non_empty_is_range(indices));
    IndexRange::new(i64::from(indices[0]), indices.len() as i64)
}

fn non_empty_as_range_try(indices: &[i32]) -> Option<IndexRange> {
    if non_empty_is_range(indices) {
        Some(non_empty_as_range(indices))
    } else {
        None
    }
}

pub fn find_size_of_next_range(indices: &[i32]) -> i64 {
    assert!(!indices.is_empty());
    let mut size = 1i64;
    while (size as usize) < indices.len()
        && indices[size as usize] == indices[0] + size as i32
    {
        size += 1;
    }
    size
}

pub fn find_size_until_next_range(indices: &[i32], min_range_size: i64) -> i64 {
    assert!(!indices.is_empty());
    let mut current_range_size = 1i64;
    let mut last_value = i64::from(indices[0]);
    for i in 1..indices.len() {
        let current_value = i64::from(indices[i]);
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RangeOrSpan {
    Range(IndexRange),
    Span(Vec<i32>),
}

pub fn split_to_ranges_and_spans(
    indices: &[i32],
    range_threshold: i64,
    segments: &mut Vec<RangeOrSpan>,
) -> i64 {
    assert!(range_threshold >= 1);
    let old_segments_num = segments.len() as i64;
    let mut remaining = indices;
    while !remaining.is_empty() {
        if let Some(range) = non_empty_as_range_try(remaining) {
            segments.push(RangeOrSpan::Range(range));
            break;
        }
        // Upstream `remaining_indices.take_front(range_threshold)`
        // clamps to the span size; slicing unclamped would panic on a
        // non-range remainder shorter than the threshold (e.g. [7, 9]
        // with threshold 3).
        let front_len = (range_threshold as usize).min(remaining.len());
        if non_empty_is_range(&remaining[..front_len]) {
            let segment_size = find_size_of_next_range(remaining);
            segments.push(RangeOrSpan::Range(IndexRange::new(
                i64::from(remaining[0]),
                segment_size,
            )));
            remaining = &remaining[segment_size as usize..];
            continue;
        }
        let segment_size = find_size_until_next_range(remaining, range_threshold);
        let segment_indices = &remaining[..segment_size as usize];
        if let Some(range) = non_empty_as_range_try(segment_indices) {
            segments.push(RangeOrSpan::Range(range));
        } else {
            segments.push(RangeOrSpan::Span(segment_indices.to_vec()));
        }
        remaining = &remaining[segment_size as usize..];
    }
    segments.len() as i64 - old_segments_num
}

pub fn find_content_range(indices: &[i32], range: IndexRange) -> IndexRange {
    if indices.is_empty() || range.is_empty() {
        return IndexRange::default();
    }
    let begin = indices
        .iter()
        .position(|&v| i64::from(v) >= range.first())
        .unwrap_or(indices.len()) as i64;
    let rest = &indices[begin as usize..];
    let end_exclusive = begin
        + rest
            .iter()
            .position(|&v| i64::from(v) > range.last())
            .unwrap_or(rest.len()) as i64;
    IndexRange::from_begin_end(begin, end_exclusive)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_range_end() {
        assert_eq!(find_size_of_next_range(&[4]), 1);
        assert_eq!(find_size_of_next_range(&[4, 5, 6, 7]), 4);
        assert_eq!(find_size_of_next_range(&[4, 5, 6, 8, 9]), 3);
    }

    #[test]
    fn non_empty_is_range_test() {
        assert!(non_empty_is_range(&[0, 1, 2]));
        assert!(non_empty_is_range(&[5]));
        assert!(non_empty_is_range(&[7, 8, 9, 10]));
        assert!(!non_empty_is_range(&[3, 5]));
        assert!(!non_empty_is_range(&[3, 4, 5, 6, 8, 9]));
    }

    #[test]
    fn non_empty_as_range_test() {
        assert_eq!(non_empty_as_range(&[0, 1, 2]), IndexRange::new(0, 3));
        assert_eq!(non_empty_as_range(&[5]), IndexRange::new(5, 1));
        assert_eq!(non_empty_as_range(&[10, 11]), IndexRange::new(10, 2));
    }

    #[test]
    fn find_size_of_next_range_test() {
        assert_eq!(find_size_of_next_range(&[0, 3, 4]), 1);
        assert_eq!(find_size_of_next_range(&[4, 5, 6, 7]), 4);
        assert_eq!(find_size_of_next_range(&[4]), 1);
        assert_eq!(find_size_of_next_range(&[5, 6, 7, 10, 11, 100]), 3);
    }

    #[test]
    fn find_start_of_next_range() {
        assert_eq!(find_size_until_next_range(&[4], 3), 1);
        assert_eq!(find_size_until_next_range(&[4, 5], 3), 2);
        assert_eq!(find_size_until_next_range(&[4, 5, 6], 3), 0);
        assert_eq!(find_size_until_next_range(&[4, 5, 6, 7], 3), 0);
        assert_eq!(
            find_size_until_next_range(&[0, 1, 3, 5, 10, 11, 12, 20], 3),
            4
        );
    }

    #[test]
    fn split_to_ranges_and_spans_test() {
        let data = [1, 2, 3, 4, 7, 9, 10, 13, 14, 15, 20, 21, 22, 23, 24];
        let mut parts: Vec<RangeOrSpan> = Vec::new();
        let parts_num = split_to_ranges_and_spans(&data, 3, &mut parts);

        assert_eq!(parts_num, 4);
        assert_eq!(parts.len(), 4);
        assert_eq!(parts[0], RangeOrSpan::Range(IndexRange::new(1, 4)));
        assert_eq!(parts[1], RangeOrSpan::Span(vec![7, 9, 10]));
        assert_eq!(parts[2], RangeOrSpan::Range(IndexRange::new(13, 3)));
        assert_eq!(parts[3], RangeOrSpan::Range(IndexRange::new(20, 5)));
    }

    #[test]
    fn find_content_range_test() {
        {
            let data = [1, 2, 3, 4, 5];
            assert_eq!(
                find_content_range(&data, IndexRange::default()),
                IndexRange::default()
            );
            assert_eq!(
                find_content_range(&data, IndexRange::from_begin_end_inclusive(2, 3)),
                IndexRange::from_begin_end_inclusive(1, 2)
            );
            // C++ `IndexRange(100)` is size 100 starting at 0; data.index_range() is (0, 5).
            assert_eq!(
                find_content_range(&data, IndexRange::from_size(100)),
                IndexRange::new(0, data.len() as i64)
            );
        }
        {
            let data = [5, 100, 101, 1000];
            assert_eq!(
                find_content_range(&data, IndexRange::from_begin_end_inclusive(0, 4)),
                IndexRange::default()
            );
            assert_eq!(
                find_content_range(&data, IndexRange::from_begin_end_inclusive(0, 5)),
                IndexRange::from_begin_end_inclusive(0, 0)
            );
            assert_eq!(
                find_content_range(&data, IndexRange::from_begin_end_inclusive(5, 100)),
                IndexRange::from_begin_end_inclusive(0, 1)
            );
            assert_eq!(
                find_content_range(&data, IndexRange::from_begin_end_inclusive(101, 1000)),
                IndexRange::from_begin_end_inclusive(2, 3)
            );
            assert_eq!(
                find_content_range(&data, IndexRange::new(10000, 5)),
                IndexRange::default()
            );
        }
    }
}
