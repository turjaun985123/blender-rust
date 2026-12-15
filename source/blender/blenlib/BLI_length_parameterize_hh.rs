//! Rust port of upstream Blender file `source/blender/blenlib/BLI_length_parameterize.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_length_parameterize.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 189;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Arc-length parameterization of point sequences (curves): accumulate
//! segment lengths, find the segment/factor for a sample length, and
//! interpolate values. `math::distance`/`math::interpolate` become the
//! [`LengthValue`] trait, implemented for scalars and 2/3/4-vectors.
//! The `sample_uniform*`/`sample_at_lengths` functions declared here are
//! implemented in the `intern/length_parameterize.cc` port and also
//! provided below (serially; upstream parallelizes over samples).

/// Values that can be measured and interpolated along a sequence.
pub trait LengthValue: Copy {
    fn distance(self, other: Self) -> f32;
    fn interpolate(self, other: Self, factor: f32) -> Self;
}
impl LengthValue for f32 {
    fn distance(self, other: Self) -> f32 {
        (self - other).abs()
    }
    fn interpolate(self, other: Self, factor: f32) -> Self {
        self + (other - self) * factor
    }
}
macro_rules! vec_value {
    ($n:expr) => {
        impl LengthValue for [f32; $n] {
            fn distance(self, other: Self) -> f32 {
                self.iter().zip(other).map(|(a, b)| (a - b) * (a - b)).sum::<f32>().sqrt()
            }
            fn interpolate(self, other: Self, factor: f32) -> Self {
                let mut out = [0.0; $n];
                for i in 0..$n {
                    out[i] = self[i] + (other[i] - self[i]) * factor;
                }
                out
            }
        }
    };
}
vec_value!(2);
vec_value!(3);
vec_value!(4);

/// Number of segments for `points_num` points.
pub fn segments_num(points_num: usize, cyclic: bool) -> usize {
    if cyclic { points_num } else { points_num.saturating_sub(1) }
}

/// Accumulate the length of each segment into `lengths`
/// (size must be `segments_num`, or 0 for a cyclic single point).
pub fn accumulate_lengths<T: LengthValue>(values: &[T], cyclic: bool, lengths: &mut [f32]) {
    debug_assert_eq!(
        lengths.len(),
        if cyclic && values.len() <= 1 { 0 } else { segments_num(values.len(), cyclic) }
    );
    let mut length = 0.0f32;
    for i in 0..values.len().saturating_sub(1) {
        length += values[i].distance(values[i + 1]);
        lengths[i] = length;
    }
    if cyclic && values.len() > 1 {
        let last = values.len() - 1;
        lengths[last] = length + values[last].distance(values[0]);
    }
}

/// Interpolate `src` at (`indices`, `factors`) into masked `dst` positions.
/// An index equal to the last source index wraps to the first (cyclic case).
pub fn interpolate_to_masked<T: LengthValue>(
    src: &[T],
    indices: &[usize],
    factors: &[f32],
    dst_mask: &[usize],
    dst: &mut [T],
) {
    debug_assert_eq!(indices.len(), factors.len());
    debug_assert_eq!(indices.len(), dst_mask.len());
    let last_src_index = src.len() - 1;
    for (k, &dst_index) in dst_mask.iter().enumerate() {
        let prev = indices[k];
        dst[dst_index] = if prev == last_src_index {
            src[last_src_index].interpolate(src[0], factors[k])
        } else {
            src[prev].interpolate(src[prev + 1], factors[k])
        };
    }
}

pub fn interpolate<T: LengthValue>(src: &[T], indices: &[usize], factors: &[f32], dst: &mut [T]) {
    let mask: Vec<usize> = (0..indices.len()).collect();
    interpolate_to_masked(src, indices, factors, &mask, dst);
}

/// Hint for consecutive [`sample_at_length`] calls.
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

fn safe_divide(a: f32, b: f32) -> f32 {
    if b == 0.0 { 0.0 } else { a / b }
}

/// Find segment index and factor for `sample_length` in accumulated lengths.
pub fn sample_at_length(
    lengths: &[f32],
    sample_length: f32,
    hint: Option<&mut SampleSegmentHint>,
) -> (usize, f32) {
    debug_assert!(!lengths.is_empty());
    debug_assert!(sample_length >= 0.0);
    if let Some(h) = hint.as_deref() {
        if h.segment_index >= 0 {
            let factor = (sample_length - h.segment_start) * h.segment_length_inv;
            if (0.0..1.0).contains(&factor) {
                return (h.segment_index as usize, factor);
            }
        }
    }
    let total_length = *lengths.last().unwrap();
    if sample_length >= total_length {
        return (lengths.len() - 1, 1.0);
    }
    // upper_bound: first accumulated length greater than the sample.
    let index = lengths.partition_point(|&l| l <= sample_length);
    let segment_start = if index == 0 { 0.0 } else { lengths[index - 1] };
    let segment_length = lengths[index] - segment_start;
    let segment_length_inv = safe_divide(1.0, segment_length);
    let factor = (sample_length - segment_start) * segment_length_inv;
    if let Some(h) = hint {
        h.segment_index = index as i64;
        h.segment_start = segment_start;
        h.segment_length_inv = segment_length_inv;
    }
    (index, factor)
}

/// Evenly spaced samples; see the `.cc` port for the same implementation.
pub fn sample_uniform(
    lengths: &[f32],
    include_last_point: bool,
    segment_indices: &mut [usize],
    factors: &mut [f32],
) {
    let count = segment_indices.len();
    debug_assert!(count > 0 && !lengths.is_empty());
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

pub fn sample_uniform_reverse(
    lengths: &[f32],
    include_first_point: bool,
    segment_indices: &mut [usize],
    factors: &mut [f32],
) {
    let count = segment_indices.len();
    debug_assert!(count > 0 && !lengths.is_empty());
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

pub fn sample_at_lengths(
    lengths: &[f32],
    sample_lengths: &[f32],
    segment_indices: &mut [usize],
    factors: &mut [f32],
) {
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
    fn accumulate_and_sample() {
        let pts = [[0.0, 0.0], [3.0, 0.0], [3.0, 4.0]];
        let mut lengths = [0.0; 2];
        accumulate_lengths(&pts, false, &mut lengths);
        assert_eq!(lengths, [3.0, 7.0]);
        assert_eq!(sample_at_length(&lengths, 1.5, None), (0, 0.5));
        assert_eq!(sample_at_length(&lengths, 5.0, None), (1, 0.5));
        assert_eq!(sample_at_length(&lengths, 99.0, None), (1, 1.0));
        let mut idx = [0usize; 3];
        let mut fac = [0.0f32; 3];
        sample_uniform(&lengths, true, &mut idx, &mut fac);
        assert_eq!(idx, [0, 1, 1]);
        assert_eq!(fac[2], 1.0);
    }
    #[test]
    fn cyclic_interpolate() {
        let pts = [[0.0, 0.0], [2.0, 0.0]];
        let mut lengths = [0.0; 2];
        accumulate_lengths(&pts, true, &mut lengths);
        assert_eq!(lengths, [2.0, 4.0]);
        let mut dst = [[0.0, 0.0]];
        interpolate(&pts, &[1], &[0.5], &mut dst);
        assert_eq!(dst[0], [1.0, 0.0]);
    }
}
