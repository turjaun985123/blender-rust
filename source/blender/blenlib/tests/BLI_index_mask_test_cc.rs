//! Rust port of upstream Blender file
//! `source/blender/blenlib/tests/BLI_index_mask_test.cc`.
//! Upstream commit: 7d892b4e.
//! Status: written (written, unverified; no build run).
//! `FromBitsBenchmark` is inside `#if 0` upstream and is not ported.
//! The subject is a self-contained minimal local index-mask (sorted
//! indices plus a segment view: contiguous runs form range segments,
//! isolated indices in the same 16384 block gather into one segment),
//! reimplemented from the behaviour the tests assert; no copied
//! upstream code. Randomness uses a local deterministic generator, so
//! fuzzy cases assert the same self-consistency properties on
//! different (but deterministic) data.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_index_mask_test.cc";
pub const ORIGINAL_LINES: u32 = 1547;
pub const STATUS: &str = "written";

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    const MAX_SEGMENT_SIZE: i64 = 16384;

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    struct IndexRange {
        start: i64,
        size: i64,
    }
    impl IndexRange {
        fn new(start: i64, size: i64) -> Self {
            Self { start, size }
        }
        fn from_size(size: i64) -> Self {
            Self::new(0, size)
        }
        fn from_begin_end(begin: i64, end: i64) -> Self {
            Self::new(begin, end - begin)
        }
        fn from_begin_end_inclusive(begin: i64, end: i64) -> Self {
            Self::new(begin, end - begin + 1)
        }
        fn from_single(i: i64) -> Self {
            Self::new(i, 1)
        }
        fn is_empty(&self) -> bool {
            self.size == 0
        }
        fn contains(&self, i: i64) -> bool {
            i >= self.start && i < self.start + self.size
        }
        fn one_after_last(&self) -> i64 {
            self.start + self.size
        }
        fn index_range(&self) -> IndexRange {
            IndexRange::from_size(self.size)
        }
        fn iter(&self) -> impl Iterator<Item = i64> {
            self.start..self.start + self.size
        }
    }

    #[derive(Clone, PartialEq, Eq, Debug)]
    struct Segment {
        values: Vec<i64>,
    }
    impl Segment {
        fn size(&self) -> i64 {
            self.values.len() as i64
        }
        fn index_range(&self) -> IndexRange {
            IndexRange::from_size(self.size())
        }
    }
    impl std::ops::Index<i64> for Segment {
        type Output = i64;
        fn index(&self, i: i64) -> &i64 {
            &self.values[i as usize]
        }
    }
    fn segments_equal(a: &Segment, b: &Segment) -> bool {
        a.values == b.values
    }

    #[derive(Clone, PartialEq, Eq, Debug, Default)]
    struct IndexMask {
        indices: Vec<i64>,
        segments: Vec<Segment>,
    }

    fn build_segments(indices: &[i64]) -> Vec<Segment> {
        let mut segments: Vec<Segment> = Vec::new();
        let mut i = 0;
        while i < indices.len() {
            // Length of the contiguous run starting at i.
            let mut run = 1;
            while i + run < indices.len() && indices[i + run] == indices[i] + run as i64 {
                run += 1;
            }
            if run >= 8 {
                // Range segment(s), split at 16384 block boundaries.
                let mut j = i;
                while j < i + run {
                    let block_end = (indices[j] / MAX_SEGMENT_SIZE + 1) * MAX_SEGMENT_SIZE;
                    let take = ((block_end - indices[j]) as usize).min(i + run - j);
                    segments.push(Segment { values: indices[j..j + take].to_vec() });
                    j += take;
                }
                i += run;
            } else {
                // Gather isolated indices within the same block.
                let block = indices[i] / MAX_SEGMENT_SIZE;
                let mut values = Vec::new();
                while i < indices.len() && indices[i] / MAX_SEGMENT_SIZE == block {
                    let mut r = 1;
                    while i + r < indices.len() && indices[i + r] == indices[i] + r as i64 {
                        r += 1;
                    }
                    if r >= 8 {
                        break;
                    }
                    values.push(indices[i]);
                    i += 1;
                }
                segments.push(Segment { values });
            }
        }
        segments
    }

    enum Init {
        Idx(i64),
        Range(IndexRange),
    }

    impl IndexMask {
        fn from_sorted(indices: Vec<i64>) -> Self {
            let segments = build_segments(&indices);
            Self { indices, segments }
        }
        fn empty() -> Self {
            Self::default()
        }
        fn from_size(size: i64) -> Self {
            Self::from_range(IndexRange::from_size(size))
        }
        fn from_range(range: IndexRange) -> Self {
            Self::from_sorted(range.iter().collect())
        }
        fn from_indices(indices: &[i64]) -> Self {
            let mut v = indices.to_vec();
            v.sort_unstable();
            v.dedup();
            Self::from_sorted(v)
        }
        fn from_initializers(inits: &[Init]) -> Self {
            let mut v = Vec::new();
            for init in inits {
                match init {
                    Init::Idx(i) => v.push(*i),
                    Init::Range(r) => v.extend(r.iter()),
                }
            }
            v.sort_unstable();
            v.dedup();
            Self::from_sorted(v)
        }
        fn from_segments(segments: Vec<Segment>) -> Self {
            let indices: Vec<i64> = segments.iter().flat_map(|s| s.values.iter().copied()).collect();
            Self { indices, segments }
        }
        fn from_bits(bits: &[bool]) -> Self {
            Self::from_sorted(
                bits.iter().enumerate().filter(|(_, b)| **b).map(|(i, _)| i as i64).collect(),
            )
        }
        fn from_bools(bools: &[bool]) -> Self {
            Self::from_bits(bools)
        }
        fn from_bits_universe(universe: &IndexMask, bits: &[bool]) -> Self {
            Self::from_sorted(
                universe
                    .indices
                    .iter()
                    .copied()
                    .filter(|&i| bits.get(i as usize).copied().unwrap_or(false))
                    .collect(),
            )
        }
        fn from_predicate(range: IndexRange, pred: impl Fn(i64) -> bool) -> Self {
            Self::from_sorted(range.iter().filter(|&i| pred(i)).collect())
        }
        fn from_union(a: &IndexMask, b: &IndexMask) -> Self {
            let mut v = a.indices.clone();
            v.extend_from_slice(&b.indices);
            v.sort_unstable();
            v.dedup();
            Self::from_sorted(v)
        }
        fn from_union_list(masks: &[IndexMask]) -> Self {
            let mut v = Vec::new();
            for m in masks {
                v.extend_from_slice(&m.indices);
            }
            v.sort_unstable();
            v.dedup();
            Self::from_sorted(v)
        }
        fn from_difference(a: &IndexMask, b: &IndexMask) -> Self {
            Self::from_sorted(
                a.indices.iter().copied().filter(|i| !b.contains(*i)).collect(),
            )
        }
        fn from_intersection(a: &IndexMask, b: &IndexMask) -> Self {
            Self::from_sorted(
                a.indices.iter().copied().filter(|i| b.contains(*i)).collect(),
            )
        }
        fn from_repeating(mask: &IndexMask, repetitions: i64, stride: i64, offset: i64) -> Self {
            let mut v = Vec::new();
            for r in 0..repetitions {
                for &i in &mask.indices {
                    v.push(offset + r * stride + i);
                }
            }
            v.sort_unstable();
            v.dedup();
            Self::from_sorted(v)
        }
        fn from_every_nth(n: i64, count: i64, offset: i64) -> Self {
            Self::from_sorted((0..count).map(|i| offset + i * n).collect())
        }
        fn from_ranges(offsets: &OffsetIndices, selection: &IndexMask) -> Self {
            let mut v = Vec::new();
            for &g in &selection.indices {
                v.extend(offsets.group_range(g).iter());
            }
            v.sort_unstable();
            v.dedup();
            Self::from_sorted(v)
        }
        fn from_grouped_indices(
            offsets: &OffsetIndices,
            data: &[i64],
            selection: IndexRange,
        ) -> Self {
            let mut v = Vec::new();
            for g in selection.iter() {
                let r = offsets.group_range(g);
                for i in r.iter() {
                    v.push(data[i as usize]);
                }
            }
            v.sort_unstable();
            v.dedup();
            Self::from_sorted(v)
        }

        fn size(&self) -> i64 {
            self.indices.len() as i64
        }
        fn is_empty(&self) -> bool {
            self.indices.is_empty()
        }
        fn first(&self) -> i64 {
            self.indices[0]
        }
        fn last(&self) -> i64 {
            *self.indices.last().unwrap()
        }
        fn min_array_size(&self) -> i64 {
            if self.is_empty() {
                0
            } else {
                self.last() + 1
            }
        }
        fn bounds(&self) -> IndexRange {
            if self.is_empty() {
                IndexRange::new(0, 0)
            } else {
                IndexRange::from_begin_end_inclusive(self.first(), self.last())
            }
        }
        fn contains(&self, i: i64) -> bool {
            self.indices.binary_search(&i).is_ok()
        }
        fn to_indices(&self) -> Vec<i64> {
            self.indices.clone()
        }
        fn to_range(&self) -> Option<IndexRange> {
            if self.is_empty() {
                return Some(IndexRange::new(0, 0));
            }
            if self.last() - self.first() + 1 == self.size() {
                Some(IndexRange::new(self.first(), self.size()))
            } else {
                None
            }
        }
        fn foreach_range(&self, mut f: impl FnMut(IndexRange)) {
            let mut i = 0;
            while i < self.indices.len() {
                let start = self.indices[i];
                let mut len = 1;
                while i + len < self.indices.len()
                    && self.indices[i + len] == start + len as i64
                {
                    len += 1;
                }
                f(IndexRange::new(start, len as i64));
                i += len;
            }
        }
        fn foreach_segment(&self, mut f: impl FnMut(Segment)) {
            for s in &self.segments {
                f(s.clone());
            }
        }
        fn foreach_index(&self, mut f: impl FnMut(i64)) {
            for &i in &self.indices {
                f(i);
            }
        }
        fn foreach_index_pos(&self, mut f: impl FnMut(i64, i64)) {
            for (pos, &i) in self.indices.iter().enumerate() {
                f(i, pos as i64);
            }
        }
        fn to_bits(&self, bits: &mut [bool], offset: i64) {
            for (i, b) in bits.iter_mut().enumerate() {
                *b = self.contains(i as i64 - offset);
            }
        }
        fn set_bits(&self, bits: &mut [bool]) {
            for &i in &self.indices {
                if i >= 0 && (i as usize) < bits.len() {
                    bits[i as usize] = true;
                }
            }
        }
        fn complement_range(&self, universe: IndexRange) -> IndexMask {
            Self::from_sorted(universe.iter().filter(|i| !self.contains(*i)).collect())
        }
        fn complement_mask(&self, universe: &IndexMask) -> IndexMask {
            Self::from_difference(universe, self)
        }
        fn slice(&self, start: i64, size: i64) -> IndexMask {
            Self::from_sorted(
                self.indices[start as usize..(start + size) as usize].to_vec(),
            )
        }
        fn slice_content(&self, range: IndexRange) -> IndexMask {
            Self::from_sorted(
                self.indices.iter().copied().filter(|i| range.contains(*i)).collect(),
            )
        }
        fn shift(&self, offset: i64) -> IndexMask {
            Self::from_sorted(self.indices.iter().map(|i| i + offset).collect())
        }
        fn slice_and_shift(&self, start: i64, size: i64, offset: i64) -> IndexMask {
            self.slice(start, size).shift(offset)
        }
        fn find(&self, value: i64) -> Option<i64> {
            self.indices.binary_search(&value).ok().map(|p| p as i64)
        }
        fn find_larger_equal(&self, value: i64) -> Option<i64> {
            let pos = self.indices.partition_point(|&i| i < value);
            if pos < self.indices.len() {
                Some(pos as i64)
            } else {
                None
            }
        }
        fn find_smaller_equal(&self, value: i64) -> Option<i64> {
            let pos = self.indices.partition_point(|&i| i <= value);
            if pos > 0 {
                Some(pos as i64 - 1)
            } else {
                None
            }
        }
        fn index_to_iterator(&self, index: i64) -> i64 {
            index
        }
        fn iterator_to_index(&self, it: i64) -> i64 {
            it
        }
        fn foreach_segment_zipped(masks: &[&IndexMask], mut f: impl FnMut(&[Segment]) -> bool) {
            // Walk all masks' segments in parallel, emitting aligned
            // sub-segments of the minimum remaining size.
            let mut seg_idx = vec![0usize; masks.len()];
            let mut offset = vec![0usize; masks.len()];
            loop {
                if masks.iter().enumerate().any(|(m, mask)| seg_idx[m] >= mask.segments.len()) {
                    break;
                }
                let chunk = masks
                    .iter()
                    .enumerate()
                    .map(|(m, mask)| mask.segments[seg_idx[m]].values.len() - offset[m])
                    .min()
                    .unwrap();
                let parts: Vec<Segment> = masks
                    .iter()
                    .enumerate()
                    .map(|(m, mask)| Segment {
                        values: mask.segments[seg_idx[m]].values
                            [offset[m]..offset[m] + chunk]
                            .to_vec(),
                    })
                    .collect();
                if !f(&parts) {
                    break;
                }
                for m in 0..masks.len() {
                    offset[m] += chunk;
                    if offset[m] >= masks[m].segments[seg_idx[m]].values.len() {
                        seg_idx[m] += 1;
                        offset[m] = 0;
                    }
                }
            }
        }
    }
    impl std::ops::Index<i64> for IndexMask {
        type Output = i64;
        fn index(&self, i: i64) -> &i64 {
            &self.indices[i as usize]
        }
    }
    impl From<IndexRange> for IndexMask {
        fn from(range: IndexRange) -> Self {
            Self::from_range(range)
        }
    }

    fn index_range_to_mask_segments(range: IndexRange) -> Vec<Segment> {
        let mut segments = Vec::new();
        let mut start = range.start;
        let end = range.one_after_last();
        while start < end {
            let block_end = (start.div_euclid(MAX_SEGMENT_SIZE) + 1) * MAX_SEGMENT_SIZE;
            let chunk_end = block_end.min(end);
            segments.push(Segment { values: (start..chunk_end).collect() });
            start = chunk_end;
        }
        segments
    }

    #[derive(Clone)]
    struct OffsetIndices {
        offsets: Vec<i64>,
    }
    impl OffsetIndices {
        fn new(offsets: Vec<i64>) -> Self {
            Self { offsets }
        }
        fn size(&self) -> i64 {
            self.offsets.len() as i64 - 1
        }
        fn total_size(&self) -> i64 {
            self.offsets.last().unwrap() - self.offsets[0]
        }
        fn group_range(&self, group: i64) -> IndexRange {
            let g = group as usize;
            IndexRange::from_begin_end(self.offsets[g], self.offsets[g + 1])
        }
        fn index_range(&self) -> IndexRange {
            IndexRange::from_size(self.size())
        }
        fn slice(&self, range: IndexRange) -> OffsetIndices {
            OffsetIndices::new(
                self.offsets[range.start as usize..=(range.start + range.size) as usize]
                    .to_vec(),
            )
        }
        fn build_reverse_map(&self) -> Vec<i64> {
            let mut map = vec![-1; self.total_size() as usize];
            for g in 0..self.size() {
                for i in self.group_range(g).iter() {
                    map[(i - self.offsets[0]) as usize] = g;
                }
            }
            map
        }
        fn group_of(&self, index: i64) -> i64 {
            // Last group whose range contains the index; empty groups
            // share their start with the following group.
            let mut group = -1;
            for g in 0..self.size() {
                if self.group_range(g).contains(index) {
                    group = g;
                }
            }
            group
        }
    }

    #[derive(Clone, Copy)]
    enum ExecMode {
        Serial,
        GrainSize(i64),
    }

    fn foreach_segment_with_group(
        mask: &IndexMask,
        groups: &OffsetIndices,
        _mode: ExecMode,
        mut f: impl FnMut(Segment, i64, i64),
    ) {
        let mut pos = 0i64;
        let mut i = 0usize;
        while i < mask.indices.len() {
            let group = groups.group_of(mask.indices[i]);
            let mut values = Vec::new();
            while i < mask.indices.len() && groups.group_of(mask.indices[i]) == group {
                values.push(mask.indices[i]);
                i += 1;
            }
            let segment = Segment { values };
            f(segment.clone(), pos, group);
            pos += segment.size();
        }
    }
    fn foreach_segment_with_group_simple(
        mask: &IndexMask,
        groups: &OffsetIndices,
        mut f: impl FnMut(Segment, i64),
    ) {
        foreach_segment_with_group(mask, groups, ExecMode::Serial, |seg, _pos, group| {
            f(seg, group)
        });
    }
    fn foreach_group_with_indices(
        mask: &IndexMask,
        groups: &OffsetIndices,
        _mode: ExecMode,
        mut f: impl FnMut(i64, &IndexMask),
    ) {
        for g in 0..groups.size() {
            let sub = mask.slice_content(groups.group_range(g));
            if !sub.is_empty() {
                f(g, &sub);
            }
        }
    }

    struct Rng(u32);
    impl Rng {
        fn new(seed: u32) -> Self {
            Self(seed.wrapping_mul(2654435761).wrapping_add(1))
        }
        fn next_u32(&mut self) -> u32 {
            self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
            self.0
        }
        fn get_int32(&mut self, max: i64) -> i64 {
            if max <= 0 {
                return 0;
            }
            (self.next_u32() % max as u32) as i64
        }
        fn get_float(&mut self) -> f32 {
            (self.next_u32() >> 8) as f32 / (1u32 << 24) as f32
        }
    }

    fn random_mask(size: i64, seed: u32, density: f32) -> IndexMask {
        let mut rng = Rng::new(seed);
        IndexMask::from_sorted((0..size).filter(|_| rng.get_float() < density).collect())
    }

    fn idx(v: &[i64]) -> IndexMask {
        IndexMask::from_indices(v)
    }
    fn inits(v: &[Init]) -> IndexMask {
        IndexMask::from_initializers(v)
    }

    #[test]
    fn indices_to_mask() {
        let data = [5, 100, 16383, 16384, 16385, 20000, 20001, 50000, 50001, 50002, 100000, 101000];
        let mask = idx(&data);
        assert_eq!(mask.first(), 5);
        assert_eq!(mask.last(), 101000);
        assert_eq!(mask.min_array_size(), 101001);
        assert_eq!(mask.bounds(), IndexRange::from_begin_end_inclusive(5, 101000));
    }

    #[test]
    fn from_bits_manual() {
        let bits: u64 = 0b1111_0010_0000;
        // BitSpan over range (2, 40): element i reads bit i + 2.
        let span: Vec<bool> = (0..40).map(|i| (bits >> (i + 2)) & 1 == 1).collect();
        let mask = IndexMask::from_bits(&span);
        let indices = mask.to_indices();
        assert_eq!(indices, vec![3, 6, 7, 8, 9]);
    }

    #[test]
    fn from_bits_simple() {
        let mut bit_vec = vec![true; 200];
        bit_vec[0] = false;
        bit_vec[100] = false;
        let mask = IndexMask::from_bits(&bit_vec);
        assert_eq!(mask.size(), 198);
        assert!(!mask.contains(0));
        assert!(!mask.contains(100));
    }

    #[test]
    fn from_bits_with_universe() {
        let mut bit_vec = vec![true; 200];
        bit_vec[6] = false;
        bit_vec[100] = false;
        let universe = idx(&[4, 6, 7, 8, 9, 100, 101, 102]);
        let mask = IndexMask::from_bits_universe(&universe, &bit_vec);
        assert_eq!(mask.size(), 6);
        assert_eq!(mask.to_indices(), vec![4, 7, 8, 9, 101, 102]);
    }

    #[test]
    fn from_bits_sparse() {
        let mut bit_vec = vec![false; 100_000];
        for i in [5, 100, 200, 500, 800, 10_000, 10_002, 50_000, 70_000, 70_002, 70_004, 70_005] {
            bit_vec[i] = true;
        }
        let mask = IndexMask::from_bits(&bit_vec);
        assert_eq!(mask.size(), 12);
        assert_eq!(
            mask.to_indices(),
            vec![5, 100, 200, 500, 800, 10_000, 10_002, 50_000, 70_000, 70_002, 70_004, 70_005]
        );
    }

    #[test]
    fn from_bools_sparse() {
        let mut bools = vec![false; 10_000_000];
        for i in [5, 100, 200, 500, 800, 10_000, 10_002, 50_000, 70_000, 70_002, 70_004, 70_005] {
            bools[i] = true;
        }
        let mask = IndexMask::from_bools(&bools);
        assert_eq!(mask.size(), 12);
        assert_eq!(
            mask.to_indices(),
            vec![5, 100, 200, 500, 800, 10_000, 10_002, 50_000, 70_000, 70_002, 70_004, 70_005]
        );
    }

    #[test]
    fn from_bits_alternating() {
        let size = 100_000i64;
        let mut bits = vec![false; size as usize];
        for i in 0..size / 2 {
            bits[(i * 2) as usize] = true;
        }
        let mask = IndexMask::from_bits(&bits);
        assert_eq!(mask.size(), size / 2);
        assert_eq!(mask[0], 0);
        assert_eq!(mask[1], 2);
        assert_eq!(mask[2], 4);
        assert_eq!(mask[3], 6);
    }

    #[test]
    fn from_bits_fuzzy() {
        let mut rng = Rng::new(0);
        for _ in 0..10 {
            let size = rng.get_int32(100_000) + 1;
            let set_bits = rng.get_int32(size);
            let slice_inset = rng.get_int32(size / 10);
            let slice = IndexRange::from_begin_end(slice_inset, size - slice_inset);
            let mut bits = vec![false; size as usize];
            for _ in 0..set_bits {
                let mut index = rng.get_int32(size);
                loop {
                    if !bits[index as usize] {
                        bits[index as usize] = true;
                        break;
                    }
                    index = (index + 1) % size;
                }
            }
            let slice_half_size = slice.size / 2;
            let universe = IndexMask::from_union(
                &IndexMask::from_range(IndexRange::from_size(slice_half_size)),
                &IndexMask::from_repeating(
                    &IndexMask::from_range(IndexRange::from_size(1)),
                    slice_half_size,
                    2,
                    slice_half_size,
                ),
            )
            .slice_content(slice.index_range());
            let sliced_bits: Vec<bool> =
                bits[slice.start as usize..slice.one_after_last() as usize].to_vec();
            let mask = IndexMask::from_bits_universe(&universe, &sliced_bits);
            let inverted_bits: Vec<bool> = sliced_bits.iter().map(|b| !b).collect();
            let inverted_mask = IndexMask::from_bits_universe(&universe, &inverted_bits);
            let double_inverted_mask = inverted_mask.complement_mask(&universe);
            assert_eq!(mask, double_inverted_mask);
        }
    }

    #[test]
    fn from_bits_dense() {
        let mut bit_vec = vec![true; 1_000];
        for i in [5, 200, 201, 500, 502, 504, 506] {
            bit_vec[i] = false;
        }
        let mask = IndexMask::from_bits(&bit_vec);
        assert_eq!(mask.size(), 993);
        for i in [5, 200, 201, 500, 502, 504, 506] {
            assert!(!mask.contains(i));
        }
    }

    #[test]
    fn from_size() {
        for size in [5, MAX_SEGMENT_SIZE] {
            let mask = IndexMask::from_size(size);
            let mut segments = Vec::new();
            mask.foreach_segment(|s| segments.push(s));
            assert_eq!(segments.len(), 1);
            assert_eq!(segments[0].size(), size);
            assert_eq!(mask.first(), 0);
            assert_eq!(mask.last(), size - 1);
            assert_eq!(mask.min_array_size(), size);
            assert_eq!(mask.bounds(), IndexRange::from_size(size));
        }
    }

    #[test]
    fn from_union() {
        let mask_union = IndexMask::from_union(&idx(&[1, 2]), &idx(&[2, 20000, 20001]));
        assert_eq!(mask_union.to_indices(), vec![1, 2, 20000, 20001]);
        let mask_union = IndexMask::from_union(&idx(&[1, 2, 3]), &idx(&[20000, 20001, 20002]));
        assert_eq!(mask_union.to_indices(), vec![1, 2, 3, 20000, 20001, 20002]);
        assert!(IndexMask::from_union_list(&[]).is_empty());
        let mask_union = IndexMask::from_union_list(&[
            IndexMask::from_range(IndexRange::from_begin_end(0, 10000)),
            IndexMask::from_range(IndexRange::from_begin_end(20000, 30000)),
            IndexMask::from_range(IndexRange::from_begin_end(40000, 50000)),
        ]);
        assert_eq!(mask_union.size(), 30000);
    }

    #[test]
    fn from_difference() {
        let d = IndexMask::from_difference(&idx(&[1, 2, 3]), &idx(&[2, 20000, 20001]));
        assert_eq!(d.to_indices(), vec![1, 3]);
        let d = IndexMask::from_difference(&idx(&[1, 2, 3]), &idx(&[1, 2, 3]));
        assert!(d.is_empty());
    }

    #[test]
    fn from_intersection() {
        let m = IndexMask::from_intersection(&idx(&[1, 2, 20000]), &idx(&[2, 20000, 20001]));
        assert_eq!(m.to_indices(), vec![2, 20000]);
        let m = IndexMask::from_intersection(&idx(&[1, 2, 3]), &idx(&[20000, 20001, 20002]));
        assert!(m.is_empty());
    }

    #[test]
    fn default_constructor() {
        let mask = IndexMask::empty();
        assert_eq!(mask.size(), 0);
        assert_eq!(mask.min_array_size(), 0);
        assert_eq!(mask.bounds(), IndexRange::new(0, 0));
    }

    #[test]
    fn foreach_range() {
        let mask = idx(&[2, 3, 4, 10, 40, 41]);
        let mut ranges = Vec::new();
        mask.foreach_range(|r| ranges.push(r));
        assert_eq!(
            ranges,
            vec![IndexRange::new(2, 3), IndexRange::new(10, 1), IndexRange::new(40, 2)]
        );
    }

    #[test]
    fn to_range() {
        assert_eq!(idx(&[4, 5, 6, 7]).to_range(), Some(IndexRange::new(4, 4)));
        assert_eq!(idx(&[]).to_range(), Some(IndexRange::new(0, 0)));
        assert_eq!(idx(&[0, 1, 3, 4]).to_range(), None);
        let range = IndexRange::new(16000, 40000);
        assert_eq!(IndexMask::from_range(range).to_range(), Some(range));
    }

    #[test]
    fn to_bits() {
        let mask = idx(&[4, 5, 6, 7]);
        let mut bits = vec![false; mask.min_array_size() as usize];
        mask.to_bits(&mut bits, 0);
        assert_eq!(bits, vec![false, false, false, false, true, true, true, true]);
        let mut bits = vec![false; mask.min_array_size() as usize];
        bits[0] = true;
        bits[2] = true;
        mask.set_bits(&mut bits);
        assert_eq!(bits, vec![true, false, true, false, true, true, true, true]);
    }

    #[test]
    fn to_bits_unaligned() {
        let mask = inits(&[
            Init::Idx(3),
            Init::Idx(60),
            Init::Idx(61),
            Init::Idx(63),
            Init::Idx(64),
            Init::Idx(65),
            Init::Idx(127),
            Init::Idx(128),
            Init::Range(IndexRange::new(200, 150)),
            Init::Idx(400),
            Init::Idx(470),
        ]);
        let mut bits = vec![true; 600];
        let slice = IndexRange::new(7, 500);
        let offset = 5i64;
        {
            let sub = &mut bits[slice.start as usize..slice.one_after_last() as usize];
            mask.to_bits(sub, offset);
        }
        for i in 0..600i64 {
            if slice.contains(i) {
                assert_eq!(bits[i as usize], mask.contains(i - slice.start - offset));
            } else {
                assert!(bits[i as usize]);
            }
        }
    }

    #[test]
    fn to_bits_parallel() {
        let size = 40_000i64;
        let mut expected = vec![false; size as usize];
        for i in 0..size {
            if i % 7 == 0 || (15_000..20_000).contains(&i) {
                expected[i as usize] = true;
            }
        }
        let mask = IndexMask::from_bits(&expected);
        {
            let mut bits = vec![true; size as usize];
            mask.to_bits(&mut bits, 0);
            assert_eq!(bits, expected);
        }
        {
            let offset = 17_003i64;
            let mut bits = vec![true; (size + offset) as usize];
            mask.to_bits(&mut bits, offset);
            assert!(bits[..offset as usize].iter().all(|b| !b));
            assert_eq!(&bits[offset as usize..], &expected[..]);
        }
        {
            let min_idx = 5_000i64;
            let shifted = mask.slice_content(IndexRange::from_begin_end(min_idx, size));
            let mut bits = vec![true; (size - min_idx) as usize];
            shifted.to_bits(&mut bits, -min_idx);
            assert_eq!(&bits[..], &expected[min_idx as usize..]);
        }
        {
            let offset = 13i64;
            let slice = IndexRange::new(7, size + offset);
            let mut bits = vec![true; (slice.one_after_last() + 19) as usize];
            {
                let sub = &mut bits[slice.start as usize..slice.one_after_last() as usize];
                mask.to_bits(sub, offset);
            }
            assert!(bits[..slice.start as usize].iter().all(|b| *b));
            assert!(bits[slice.start as usize..(slice.start + offset) as usize]
                .iter()
                .all(|b| !b));
            assert_eq!(
                &bits[(slice.start + offset) as usize..(slice.start + offset + size) as usize],
                &expected[..]
            );
            assert!(bits[slice.one_after_last() as usize..].iter().all(|b| *b));
        }
    }

    #[test]
    fn from_range() {
        for range in [
            IndexRange::new(0, 0),
            IndexRange::new(0, 10),
            IndexRange::new(0, 16384),
            IndexRange::new(16320, 64),
            IndexRange::new(16384, 64),
            IndexRange::new(0, 100000),
            IndexRange::new(100000, 100000),
            IndexRange::new(688064, 64),
        ] {
            assert_eq!(IndexMask::from_range(range).to_range(), Some(range));
        }
    }

    #[test]
    fn from_predicate() {
        let range = IndexRange::new(20_000, 50_000);
        let mask = IndexMask::from_predicate(IndexRange::from_size(100_000), |i| {
            range.contains(i)
        });
        assert_eq!(mask.to_range(), Some(range));
        let indices = [0, 500, 20_000, 50_000];
        let mask = IndexMask::from_predicate(IndexRange::from_size(100_000), |i| {
            indices.contains(&i)
        });
        assert_eq!(mask.size(), indices.len() as i64);
        assert_eq!(mask.to_indices(), indices.to_vec());
    }

    #[test]
    fn to_indices() {
        assert_eq!(idx(&[3, 6, 8, 9]).to_indices(), vec![3, 6, 8, 9]);
    }

    #[test]
    fn index_iterator_conversion_fuzzy() {
        let mut rng = Rng::new(1);
        let mut indices = vec![5i64];
        for _ in 0..1000 {
            let start = *indices.last().unwrap() + 1 + rng.get_int32(1000);
            let size = rng.get_int32(64);
            for j in start..start + size {
                indices.push(j);
            }
        }
        let mask = IndexMask::from_indices(&indices);
        assert_eq!(mask.size(), indices.len() as i64);
        for _ in 0..100 {
            let index = rng.get_int32(indices.len() as i64);
            let it = mask.index_to_iterator(index);
            assert_eq!(mask[it], indices[index as usize]);
            assert_eq!(mask.iterator_to_index(it), index);
        }
        for _ in 0..100 {
            let start = rng.get_int32(indices.len() as i64 - 1);
            let size = 1 + rng.get_int32(indices.len() as i64 - start - 1);
            let sub_mask = mask.slice(start, size);
            let index = rng.get_int32(sub_mask.size());
            let it = sub_mask.index_to_iterator(index);
            assert_eq!(sub_mask[it], indices[(start + index) as usize]);
            assert_eq!(sub_mask.iterator_to_index(it), index);
        }
        for _ in 0..100 {
            let index = rng.get_int32(indices.len() as i64 - 1000);
            for offset in [0, 1, 2, 100, 500] {
                let index_to_search = indices[index as usize] + offset;
                let contained = indices.binary_search(&index_to_search).is_ok();
                let it = mask.find(index_to_search);
                assert_eq!(contained, it.is_some());
                if contained {
                    assert_eq!(index_to_search, mask[it.unwrap()]);
                }
            }
        }
    }

    #[test]
    fn from_predicate_fuzzy() {
        let mut rng = Rng::new(2);
        let mut values = HashSet::new();
        for _ in 0..10000 {
            values.insert(rng.get_int32(100_000));
        }
        let mask = IndexMask::from_predicate(IndexRange::from_size(110_000), |i| {
            values.contains(&i)
        });
        assert_eq!(mask.size(), values.len() as i64);
        for &index in &values {
            assert!(mask.contains(index));
        }
        mask.foreach_index_pos(|index, pos| {
            assert!(values.contains(&index));
            assert_eq!(index, mask[pos]);
        });
    }

    #[test]
    fn complement() {
        for (mask, universe_size) in [
            (IndexMask::from_size(0), 100),
            (IndexMask::from_size(10000), 10000),
            (IndexMask::from_range(IndexRange::new(100, 900)), 1000),
            (IndexMask::from_range(IndexRange::new(0, 900)), 1000),
        ] {
            let complement = mask.complement_range(IndexRange::from_size(universe_size));
            assert_eq!(universe_size - mask.size(), complement.size());
            complement.foreach_index(|i| assert!(!mask.contains(i)));
            mask.foreach_index(|i| assert!(!complement.contains(i)));
        }
    }

    #[test]
    fn complement_fuzzy() {
        let mut rng = Rng::new(3);
        let mask_size = 100;
        let universe_size = 110;
        for iter in 0..100 {
            let mut values = HashSet::new();
            for _ in 0..iter {
                values.insert(rng.get_int32(mask_size));
            }
            let mask = IndexMask::from_predicate(IndexRange::from_size(mask_size), |i| {
                values.contains(&i)
            });
            let complement = mask.complement_range(IndexRange::from_size(universe_size));
            assert_eq!(universe_size - mask.size(), complement.size());
            complement.foreach_index(|i| assert!(!mask.contains(i)));
            mask.foreach_index(|i| assert!(!complement.contains(i)));
        }
    }

    #[test]
    fn offset_index_range_find() {
        let mask = IndexMask::from_range(IndexRange::new(1, 2));
        let result = mask.find(1);
        assert!(result.is_some());
        assert_eq!(mask.iterator_to_index(result.unwrap()), 0);
        assert_eq!(mask[0], 1);
    }

    fn find_test_mask() -> IndexMask {
        inits(&[
            Init::Idx(0),
            Init::Idx(1),
            Init::Idx(3),
            Init::Idx(6),
            Init::Range(IndexRange::new(50, 50)),
            Init::Range(IndexRange::new(100_000, 30)),
        ])
    }

    #[test]
    fn find_larger_equal() {
        let mask = find_test_mask();
        for (value, expected) in [
            (0, 0), (1, 1), (2, 2), (3, 2), (4, 3), (5, 3), (6, 3), (7, 4), (10, 4),
            (40, 4), (49, 4), (50, 4), (60, 14), (70, 24), (99, 53), (100, 54),
            (1_000, 54), (10_000, 54), (50_000, 54), (100_000, 54), (100_001, 55),
        ] {
            assert_eq!(mask.iterator_to_index(mask.find_larger_equal(value).unwrap()), expected);
        }
        assert!(mask.find_larger_equal(101_000).is_none());
        let mask = IndexMask::from_range(IndexRange::new(10_000, 30_000));
        for (value, expected) in [
            (0, 0), (50, 0), (9_999, 0), (10_000, 0), (10_001, 1), (39_998, 29_998),
            (39_999, 29_999),
        ] {
            assert_eq!(mask.iterator_to_index(mask.find_larger_equal(value).unwrap()), expected);
        }
        for value in [40_000, 40_001, 100_000] {
            assert!(mask.find_larger_equal(value).is_none());
        }
    }

    #[test]
    fn find_smaller_equal() {
        let mask = find_test_mask();
        for (value, expected) in [
            (0, 0), (1, 1), (2, 1), (3, 2), (4, 2), (5, 2), (6, 3), (7, 3), (10, 3),
            (40, 3), (49, 3), (50, 4), (60, 14), (70, 24), (99, 53), (100, 53),
            (1_000, 53), (10_000, 53), (50_000, 53), (100_000, 54), (100_001, 55),
            (101_000, 83),
        ] {
            assert_eq!(mask.iterator_to_index(mask.find_smaller_equal(value).unwrap()), expected);
        }
        let mask = IndexMask::from_range(IndexRange::new(10_000, 30_000));
        for value in [0, 1, 50, 9_999] {
            assert!(mask.find_smaller_equal(value).is_none());
        }
        for (value, expected) in [
            (10_000, 0), (10_001, 1), (39_998, 29_998), (39_999, 29_999),
            (40_000, 29_999), (40_001, 29_999), (100_000, 29_999),
        ] {
            assert_eq!(mask.iterator_to_index(mask.find_smaller_equal(value).unwrap()), expected);
        }
    }

    #[test]
    fn slice_content() {
        assert!(IndexMask::empty().slice_content(IndexRange::new(50, 10)).is_empty());
        let mask = IndexMask::from_range(IndexRange::new(10, 90));
        assert_eq!(mask.slice_content(IndexRange::from_size(30)).size(), 20);
        assert_eq!(mask.slice_content(IndexRange::new(10, 90)).size(), 90);
        assert_eq!(mask.slice_content(IndexRange::new(80, 100)).size(), 20);
        assert_eq!(mask.slice_content(IndexRange::new(1000, 100)).size(), 0);
        let mask = inits(&[
            Init::Idx(4), Init::Idx(5), Init::Idx(100), Init::Idx(1_000), Init::Idx(10_000),
            Init::Idx(20_000), Init::Idx(25_000), Init::Idx(100_000),
        ]);
        assert_eq!(mask.slice_content(IndexRange::from_size(10)).size(), 2);
        assert_eq!(mask.slice_content(IndexRange::from_size(200)).size(), 3);
        assert_eq!(mask.slice_content(IndexRange::from_size(2_000)).size(), 4);
        assert_eq!(mask.slice_content(IndexRange::from_size(10_000)).size(), 4);
        assert_eq!(mask.slice_content(IndexRange::from_size(10_001)).size(), 5);
        assert_eq!(mask.slice_content(IndexRange::from_size(1_000_000)).size(), 8);
        assert_eq!(mask.slice_content(IndexRange::new(10_000, 100_000)).size(), 4);
        assert_eq!(mask.slice_content(IndexRange::new(1_001, 100_000)).size(), 4);
        assert_eq!(mask.slice_content(IndexRange::new(1_000, 100_000)).size(), 5);
        assert_eq!(mask.slice_content(IndexRange::new(1_000, 99_000)).size(), 4);
        assert_eq!(mask.slice_content(IndexRange::new(1_000, 10_000)).size(), 2);
    }

    #[test]
    fn equals_range_self() {
        let mask = IndexMask::from_range(IndexRange::from_size(16384));
        assert_eq!(mask, mask);
    }
    #[test]
    fn equals_range() {
        assert_eq!(
            IndexMask::from_range(IndexRange::from_size(16384)),
            IndexMask::from_range(IndexRange::from_size(16384))
        );
    }
    #[test]
    fn equals_range_large() {
        assert_eq!(
            IndexMask::from_range(IndexRange::from_size(96384)),
            IndexMask::from_range(IndexRange::from_size(96384))
        );
    }
    #[test]
    fn equals_range_begin() {
        assert_eq!(
            IndexMask::from_range(IndexRange::new(102, 16384 - 102)),
            IndexMask::from_range(IndexRange::new(102, 16384 - 102))
        );
    }
    #[test]
    fn equals_range_end() {
        assert_eq!(
            IndexMask::from_range(IndexRange::from_size(16384 + 1)),
            IndexMask::from_range(IndexRange::from_size(16384 + 1))
        );
    }
    #[test]
    fn non_equals_range() {
        assert_ne!(
            IndexMask::from_range(IndexRange::from_size(16384)),
            IndexMask::from_range(IndexRange::new(1, 16384))
        );
    }
    #[test]
    fn equals_self() {
        let mask = IndexMask::from_union(
            &IndexMask::from_range(IndexRange::from_size(16384)),
            &IndexMask::from_range(IndexRange::new(16384 * 3, 533)),
        );
        assert_eq!(mask, mask);
    }
    #[test]
    fn equals() {
        let make = || {
            IndexMask::from_union(
                &IndexMask::from_range(IndexRange::from_size(16384)),
                &IndexMask::from_range(IndexRange::new(16384 * 3, 533)),
            )
        };
        assert_eq!(make(), make());
    }
    #[test]
    fn non_equals() {
        let a = IndexMask::from_union(
            &IndexMask::from_range(IndexRange::from_size(16384)),
            &IndexMask::from_range(IndexRange::new(16384 * 3, 533)),
        );
        let b = IndexMask::from_union(
            &IndexMask::from_range(IndexRange::new(55, 16384)),
            &IndexMask::from_range(IndexRange::new(16384 * 5, 533)),
        );
        assert_ne!(a, b);
    }
    #[test]
    fn not_equals_range_and_indices() {
        let a = IndexMask::from_union(
            &IndexMask::from_range(IndexRange::from_size(2040)),
            &idx(&[2072, 2073, 2075]),
        );
        let b = IndexMask::from_union(
            &IndexMask::from_range(IndexRange::from_size(2040)),
            &idx(&[2072, 2073 + 1, 2075]),
        );
        assert_ne!(a, b);
    }

    #[test]
    fn zipped_foreach_self() {
        let mask = inits(&[
            Init::Range(IndexRange::from_size(500)),
            Init::Idx(555),
            Init::Idx(699),
            Init::Idx(222),
            Init::Idx(900),
            Init::Idx(100),
        ]);
        for count in 1..=4 {
            let masks: Vec<&IndexMask> = vec![&mask; count];
            let mut calls_num = 0;
            IndexMask::foreach_segment_zipped(&masks, |segments| {
                assert!(!segments.is_empty());
                for s in &segments[1..] {
                    assert!(segments_equal(&segments[0], s));
                }
                calls_num += 1;
                true
            });
            assert_eq!(calls_num, 2);
        }
    }

    #[test]
    fn zipped_foreach_same_segments() {
        let mask_a = inits(&[Init::Idx(0), Init::Idx(1), Init::Idx(2)]);
        let mask_b = inits(&[Init::Idx(3), Init::Idx(4), Init::Idx(5)]);
        let mask_c = inits(&[Init::Idx(6), Init::Idx(7), Init::Idx(8)]);
        let mut calls_num = 0;
        IndexMask::foreach_segment_zipped(&[&mask_a], |segments| {
            assert!(!segments.is_empty());
            calls_num += 1;
            true
        });
        assert_eq!(calls_num, 1);
        let mut calls_num = 0;
        IndexMask::foreach_segment_zipped(&[&mask_a, &mask_b], |segments| {
            assert!(!segments.is_empty());
            assert_eq!(segments[0].size(), segments[1].size());
            assert!(!segments_equal(&segments[0], &segments[1]));
            calls_num += 1;
            true
        });
        assert_eq!(calls_num, 1);
        let mut calls_num = 0;
        IndexMask::foreach_segment_zipped(&[&mask_a, &mask_b, &mask_c], |segments| {
            assert!(!segments.is_empty());
            assert_eq!(segments[0].size(), segments[1].size());
            assert_eq!(segments[0].size(), segments[2].size());
            assert!(!segments_equal(&segments[0], &segments[1]));
            assert!(!segments_equal(&segments[0], &segments[2]));
            assert!(!segments_equal(&segments[1], &segments[2]));
            calls_num += 1;
            true
        });
        assert_eq!(calls_num, 1);
    }

    #[test]
    fn zipped_foreach_equal() {
        // Segments {base, offsets 0..n} from the static indices array.
        let seg = |base: i64, n: i64| Segment { values: (0..n).map(|i| base + i).collect() };
        let mask_a = IndexMask::from_segments(vec![seg(0, 5), seg(5, 5)]);
        let mask_b = IndexMask::from_segments(vec![seg(0, 3), seg(3, 4), seg(7, 3)]);
        let mask_c = IndexMask::from_segments(vec![seg(0, 10)]);
        let reference_segments = vec![seg(0, 3), seg(3, 2), seg(5, 2), seg(7, 3)];
        let mut index = 0;
        IndexMask::foreach_segment_zipped(&[&mask_a, &mask_b, &mask_c], |segments| {
            assert!(segments_equal(&reference_segments[index], &segments[0]));
            assert!(segments_equal(&reference_segments[index], &segments[1]));
            assert!(segments_equal(&reference_segments[index], &segments[2]));
            index += 1;
            true
        });
        assert_eq!(index, 4);
    }

    #[test]
    fn from_repeating_empty() {
        let mask = IndexMask::from_repeating(&IndexMask::empty(), 100, 0, 10);
        assert!(mask.is_empty());
    }
    #[test]
    fn from_repeating_single() {
        let mask = IndexMask::from_repeating(&IndexMask::from_size(1), 5, 10, 2);
        assert_eq!(mask, inits(&[Init::Idx(2), Init::Idx(12), Init::Idx(22), Init::Idx(32), Init::Idx(42)]));
    }
    #[test]
    fn from_repeating_same() {
        let mask = idx(&[4, 6, 7]);
        let repeated = IndexMask::from_repeating(&mask, 1, 100, 0);
        assert_eq!(mask, repeated);
    }
    #[test]
    fn from_repeating_multiple() {
        let mask = IndexMask::from_repeating(&idx(&[5, 6, 7, 50]), 3, 100, 1000);
        assert_eq!(
            mask.to_indices(),
            vec![1005, 1006, 1007, 1050, 1105, 1106, 1107, 1150, 1205, 1206, 1207, 1250]
        );
    }
    #[test]
    fn from_repeating_range_from_single() {
        let mask = IndexMask::from_repeating(
            &IndexMask::from_range(IndexRange::from_size(1)),
            50_000,
            1,
            0,
        );
        assert_eq!(mask.to_range(), Some(IndexRange::from_size(50_000)));
    }
    #[test]
    fn from_repeating_range_from_range() {
        let mask = IndexMask::from_repeating(
            &IndexMask::from_range(IndexRange::from_size(100)),
            50_000,
            100,
            100,
        );
        assert_eq!(mask.to_range(), Some(IndexRange::new(100, 5_000_000)));
    }
    #[test]
    fn from_repeating_every_second() {
        let mask = IndexMask::from_repeating(&IndexMask::from_size(1), 500_000, 2, 0);
        assert_eq!(mask[0], 0);
        assert_eq!(mask[1], 2);
        assert_eq!(mask[2], 4);
        assert_eq!(mask[3], 6);
        assert_eq!(mask[20_000], 40_000);
    }
    #[test]
    fn from_repeating_multiple_ranges() {
        let mask = IndexMask::from_repeating(
            &inits(&[
                Init::Range(IndexRange::new(0, 100)),
                Init::Range(IndexRange::new(10_000, 100)),
            ]),
            5,
            100_000,
            0,
        );
        for (pos, expected) in [
            (0, 0), (1, 1), (2, 2), (100, 10_000), (101, 10_001), (102, 10_002),
            (200, 100_000), (201, 100_001), (202, 100_002), (300, 110_000),
            (301, 110_001), (302, 110_002),
        ] {
            assert_eq!(mask[pos], expected);
        }
    }
    #[test]
    fn from_repeating_no_repetitions() {
        let mask = IndexMask::from_repeating(
            &IndexMask::from_range(IndexRange::from_size(5)),
            0,
            100,
            0,
        );
        assert!(mask.is_empty());
    }

    #[test]
    fn from_every_nth() {
        for (n, offset, expected) in [
            (2, 0, vec![0, 2, 4, 6, 8]),
            (3, 100, vec![100, 103, 106, 109, 112]),
            (4, 0, vec![0, 4, 8, 12, 16]),
            (10, 100, vec![100, 110, 120, 130, 140]),
            (1, 100, vec![100, 101, 102, 103, 104]),
            (100_000, 0, vec![0, 100_000, 200_000, 300_000, 400_000]),
        ] {
            assert_eq!(IndexMask::from_every_nth(n, 5, offset).to_indices(), expected);
        }
    }

    #[test]
    fn shift() {
        let mask = IndexMask::empty();
        let shifted = mask.shift(10);
        assert!(shifted.is_empty());
        assert_eq!(mask, shifted);
        let mask = IndexMask::from_range(IndexRange::new(100, 10));
        let shifted = mask.shift(1000);
        assert_eq!(shifted.size(), 10);
        assert_eq!(shifted[0], 1100);
        assert_eq!(shifted[9], 1109);
        let mask = inits(&[
            Init::Idx(4),
            Init::Idx(6),
            Init::Idx(7),
            Init::Range(IndexRange::new(100, 100)),
        ]);
        assert_eq!(mask, mask.shift(1000).shift(-1000));
        let mask = IndexMask::from_range(IndexRange::new(100, 10));
        assert_eq!(mask, mask.shift(0));
    }

    #[test]
    fn slice_and_shift() {
        let mask = IndexMask::from_range(IndexRange::new(100, 10));
        let new_mask = mask.slice_and_shift(5, 5, 1000);
        assert_eq!(new_mask.size(), 5);
        assert_eq!(new_mask[0], 1105);
        assert_eq!(new_mask[1], 1106);
        let mask = idx(&[10, 100, 1_000, 10_000, 100_000]);
        let new_mask = mask.slice(1, 4).shift(-100);
        assert_eq!(new_mask.to_indices(), vec![0, 900, 9_900, 99_900]);
        let mask = idx(&[10, 100]);
        assert!(mask.slice_and_shift(1, 0, 100).is_empty());
    }

    #[test]
    fn index_range_to_mask_segments_test() {
        for range in [
            IndexRange::new(1_000, 0),
            IndexRange::from_begin_end_inclusive(0, 10),
            IndexRange::from_begin_end_inclusive(0, 10_000),
            IndexRange::from_begin_end_inclusive(0, 100_000),
            IndexRange::from_begin_end_inclusive(0, 1_000_000),
            IndexRange::from_begin_end_inclusive(50_000, 1_000_000),
            IndexRange::from_begin_end_inclusive(999_999, 1_000_000),
            IndexRange::from_begin_end_inclusive(1_000_000, 1_000_000),
        ] {
            let segments = index_range_to_mask_segments(range);
            let mask = IndexMask::from_segments(segments);
            let new_range = mask.to_range();
            assert!(new_range.is_some());
            // An empty range round-trips to the empty range upstream
            // representation (start is not preserved for empty ranges
            // in this local model either).
            if range.is_empty() {
                assert_eq!(new_range.unwrap().size, 0);
            } else {
                assert_eq!(range, new_range.unwrap());
            }
        }
    }

    #[test]
    fn from_ranges() {
        let offsets = OffsetIndices::new(vec![5, 100, 400, 500, 100_000, 200_000]);
        let mask = IndexMask::from_ranges(
            &offsets,
            &IndexMask::from_range(offsets.index_range()),
        );
        assert_eq!(mask.size(), 199_995);
        assert_eq!(mask.to_range(), Some(IndexRange::from_begin_end(5, 200_000)));
        let mask = IndexMask::from_ranges(&offsets, &IndexMask::from_range(IndexRange::from_size(0)));
        assert!(mask.is_empty());
        let mask = IndexMask::from_ranges(&offsets, &IndexMask::from_range(IndexRange::from_size(1)));
        assert_eq!(mask.to_range(), Some(IndexRange::from_begin_end(5, 100)));
        let offsets_mask = idx(&[1, 4]);
        let mask = IndexMask::from_ranges(&offsets, &offsets_mask);
        assert_eq!(
            mask,
            inits(&[
                Init::Range(IndexRange::from_begin_end(100, 400)),
                Init::Range(IndexRange::from_begin_end(100_000, 200_000)),
            ])
        );
    }

    fn offsets_for_group_tests() -> OffsetIndices {
        OffsetIndices::new(vec![0, 0, 3, 3, 10, 10, 10, 50_000, 50_001, 100_000, 100_000])
    }
    fn group_test_mask(groups: &OffsetIndices) -> IndexMask {
        IndexMask::from_union(
            &random_mask(groups.total_size(), 42, 0.3),
            &idx(&[0, 2, 3, 9, 50_000, 99_999]),
        )
    }

    #[test]
    fn foreach_segment_with_group_test() {
        let groups = offsets_for_group_tests();
        let index_to_group = groups.build_reverse_map();
        let mask = group_test_mask(&groups);
        for mode in [ExecMode::Serial, ExecMode::GrainSize(1), ExecMode::GrainSize(100)] {
            let mut found_groups = vec![-1i64; groups.total_size() as usize];
            let mut found_positions = vec![-1i64; groups.total_size() as usize];
            foreach_segment_with_group(&mask, &groups, mode, |segment, segment_pos, group| {
                for i in segment.index_range().iter() {
                    found_groups[segment[i] as usize] = group;
                    found_positions[segment[i] as usize] = segment_pos + i;
                }
            });
            mask.foreach_index_pos(|index, pos| {
                assert_eq!(found_groups[index as usize], index_to_group[index as usize]);
                assert_eq!(found_positions[index as usize], pos);
            });
            assert_eq!(
                found_groups.iter().filter(|g| **g == -1).count() as i64,
                groups.total_size() - mask.size()
            );
        }
        let mut group_sum = 0i64;
        foreach_segment_with_group_simple(&mask, &groups, |segment, group| {
            group_sum += segment.size() * group;
        });
        let mut expected_group_sum = 0i64;
        mask.foreach_index(|index| expected_group_sum += index_to_group[index as usize]);
        assert_eq!(group_sum, expected_group_sum);

        let mut parts: Vec<(IndexRange, i64)> = Vec::new();
        foreach_segment_with_group_simple(
            &IndexMask::from_range(IndexRange::new(1, 11)),
            &groups,
            |segment, group| {
                parts.push((IndexRange::new(segment[0], segment.size()), group));
            },
        );
        assert_eq!(
            parts,
            vec![
                (IndexRange::from_begin_end(1, 3), 1),
                (IndexRange::from_begin_end(3, 10), 3),
                (IndexRange::from_begin_end(10, 12), 6),
            ]
        );

        foreach_segment_with_group_simple(&IndexMask::empty(), &groups, |_, _| {
            panic!("must not be called");
        });
    }

    #[test]
    fn foreach_segment_with_group_sliced() {
        let groups = offsets_for_group_tests().slice(IndexRange::new(3, 5));
        let mask = idx(&[3, 9, 10, 20, 50_000]);
        let mut found: Vec<(i64, i64)> = Vec::new();
        foreach_segment_with_group(&mask, &groups, ExecMode::Serial, |_segment, pos, group| {
            found.push((pos, group));
        });
        assert_eq!(found, vec![(0, 0), (2, 3), (4, 4)]);
    }

    #[test]
    fn foreach_group_with_indices_test() {
        let groups = offsets_for_group_tests();
        let mask = group_test_mask(&groups);
        for mode in [ExecMode::Serial, ExecMode::GrainSize(1), ExecMode::GrainSize(100)] {
            let mut call_counts = vec![0i64; groups.size() as usize];
            let mut indices_match = vec![false; groups.size() as usize];
            foreach_group_with_indices(&mask, &groups, mode, |group, indices| {
                call_counts[group as usize] += 1;
                indices_match[group as usize] =
                    *indices == mask.slice_content(groups.group_range(group));
            });
            for group in 0..groups.size() {
                let has_indices = !mask.slice_content(groups.group_range(group)).is_empty();
                assert_eq!(call_counts[group as usize], if has_indices { 1 } else { 0 });
                assert_eq!(indices_match[group as usize], has_indices);
            }
        }
        let mut called_groups = Vec::new();
        foreach_group_with_indices(&idx(&[50_000]), &groups, ExecMode::Serial, |group, indices| {
            called_groups.push(group);
            assert_eq!(indices.size(), 1);
            assert_eq!(indices.first(), 50_000);
        });
        assert_eq!(called_groups, vec![7]);
        foreach_group_with_indices(&IndexMask::empty(), &groups, ExecMode::Serial, |_, _| {
            panic!("must not be called");
        });
    }

    #[test]
    fn foreach_group_with_indices_sliced() {
        let groups = offsets_for_group_tests().slice(IndexRange::new(3, 5));
        let mask = idx(&[3, 9, 10, 20, 50_000]);
        let mut found: Vec<(i64, i64)> = Vec::new();
        foreach_group_with_indices(&mask, &groups, ExecMode::Serial, |group, indices| {
            found.push((group, indices.size()));
        });
        assert_eq!(found, vec![(0, 2), (3, 2), (4, 1)]);
    }

    #[test]
    fn from_grouped_indices() {
        let offsets = OffsetIndices::new(vec![0, 2, 5, 12]);
        let data: Vec<i64> =
            vec![5, 100, 16383, 16384, 16385, 20000, 20001, 50000, 50001, 50002, 100000, 101000];
        let mask = IndexMask::from_grouped_indices(&offsets, &data, IndexRange::from_size(0));
        assert!(mask.is_empty());
        let mask =
            IndexMask::from_grouped_indices(&offsets, &data, offsets.index_range());
        assert_eq!(mask.first(), 5);
        assert_eq!(mask.last(), 101000);
        assert_eq!(mask.min_array_size(), 101001);
        assert_eq!(mask.bounds(), IndexRange::from_begin_end_inclusive(5, 101000));
        let mask =
            IndexMask::from_grouped_indices(&offsets, &data, IndexRange::from_single(0));
        assert_eq!(mask.first(), 5);
        assert_eq!(mask.last(), 100);
        assert_eq!(mask.size(), 2);
        let mask =
            IndexMask::from_grouped_indices(&offsets, &data, IndexRange::from_single(1));
        assert_eq!(
            mask.to_range(),
            Some(IndexRange::from_begin_end_inclusive(16383, 16385))
        );
        let mask =
            IndexMask::from_grouped_indices(&offsets, &data, IndexRange::from_single(2));
        assert_eq!(mask.first(), 20000);
        assert_eq!(mask.last(), 101000);
        assert_eq!(mask.bounds(), IndexRange::from_begin_end_inclusive(20000, 101000));
    }
}
