//! Rust port of upstream Blender file `source/blender/blenlib/intern/length_parameterize.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/length_parameterize.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 96;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Uniform/at-length sampling over accumulated segment lengths.
//! Upstream runs these with `threading::parallel_for` (grain 512) and a
//! per-range hint; the serial version here produces identical results.

/// Hint for consecutive samples (mirrors the header's `SampleSegmentHint`).
#[derive(Clone, Copy, Debug)]
pub struct SampleSegmentHint {
    pub segment_index: i64,
    pub segment_start: f32,
    pub segment_length_inv: f32,
}
impl Default for SampleSegmentHint {
    fn default() -> Self {
        Self { segment_index: -1, segment_start: 0.0, segment_length_inv: 0.0 }
    }
}

/// Segment index + factor for one sample length (header `sample_at_length`).
pub fn sample_at_length(
    lengths: &[f32],
    sample_length: f32,
    hint: Option<&mut SampleSegmentHint>,
) -> (usize, f32) {
    debug_assert!(!lengths.is_empty() && sample_length >= 0.0);
    if let Some(h) = hint.as_deref() {
        if h.segment_index >= 0 {
            let factor = (sample_length - h.segment_start) * h.segment_length_inv;
            if (0.0..1.0).contains(&factor) {
                return (h.segment_index as usize, factor);
            }
        }
    }
    let total = *lengths.last().unwrap();
    if sample_length >= total {
        return (lengths.len() - 1, 1.0);
    }
    let index = lengths.partition_point(|&l| l <= sample_length);
    let start = if index == 0 { 0.0 } else { lengths[index - 1] };
    let inv = if lengths[index] == start { 0.0 } else { 1.0 / (lengths[index] - start) };
    let factor = (sample_length - start) * inv;
    if let Some(h) = hint {
        h.segment_index = index as i64;
        h.segment_start = start;
        h.segment_length_inv = inv;
    }
    (index, factor)
}

fn check(lengths: &[f32]) {
    debug_assert!(!lengths.is_empty());
    debug_assert!(lengths.windows(2).all(|w| w[0] <= w[1]));
}

/// Evenly spaced samples from the start.
pub fn sample_uniform(
    lengths: &[f32],
    include_last_point: bool,
    segment_indices: &mut [usize],
    factors: &mut [f32],
) {
    check(lengths);
    let count = segment_indices.len();
    debug_assert!(count > 0);
    if count == 1 {
        segment_indices[0] = 0;
        factors[0] = 0.0;
        return;
    }
    let total = *lengths.last().unwrap();
    let step = total / (count - include_last_point as usize) as f32;
    let mut hint = SampleSegmentHint::default();
    for i in 0..count {
        let sample = total.min(i as f32 * step);
        (segment_indices[i], factors[i]) = sample_at_length(lengths, sample, Some(&mut hint));
    }
}

/// Evenly spaced samples from the end.
pub fn sample_uniform_reverse(
    lengths: &[f32],
    include_first_point: bool,
    segment_indices: &mut [usize],
    factors: &mut [f32],
) {
    check(lengths);
    let count = segment_indices.len();
    debug_assert!(count > 0);
    if count == 1 {
        segment_indices[0] = lengths.len() - 1;
        factors[0] = 1.0;
        return;
    }
    let total = *lengths.last().unwrap();
    let step = total / (count - include_first_point as usize) as f32;
    let mut hint = SampleSegmentHint::default();
    for i in 0..count {
        let sample = 0.0f32.max(total - i as f32 * step);
        (segment_indices[i], factors[i]) = sample_at_length(lengths, sample, Some(&mut hint));
    }
}

/// Segment/factor for each (sorted) sample length.
pub fn sample_at_lengths(
    lengths: &[f32],
    sample_lengths: &[f32],
    segment_indices: &mut [usize],
    factors: &mut [f32],
) {
    check(lengths);
    debug_assert!(sample_lengths.windows(2).all(|w| w[0] <= w[1]));
    debug_assert_eq!(sample_lengths.len(), segment_indices.len());
    debug_assert_eq!(sample_lengths.len(), factors.len());
    let mut hint = SampleSegmentHint::default();
    for (i, &sample) in sample_lengths.iter().enumerate() {
        (segment_indices[i], factors[i]) = sample_at_length(lengths, sample, Some(&mut hint));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uniform_both_directions() {
        let lengths = [2.0, 4.0, 6.0];
        let (mut idx, mut fac) = ([0usize; 4], [0.0f32; 4]);
        sample_uniform(&lengths, true, &mut idx, &mut fac);
        assert_eq!(idx, [0, 1, 2, 2]);
        assert_eq!(fac, [0.0, 0.0, 0.0, 1.0]);
        sample_uniform_reverse(&lengths, true, &mut idx, &mut fac);
        assert_eq!(idx, [2, 2, 1, 0]);
        assert_eq!(fac, [1.0, 0.0, 0.0, 0.0]);
        let (mut i1, mut f1) = ([0usize; 1], [0.0f32; 1]);
        sample_uniform(&lengths, false, &mut i1, &mut f1);
        assert_eq!((i1[0], f1[0]), (0, 0.0));
        sample_uniform_reverse(&lengths, false, &mut i1, &mut f1);
        assert_eq!((i1[0], f1[0]), (2, 1.0));
    }
}
