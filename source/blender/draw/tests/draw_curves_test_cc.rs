//! Rust conversion of `source/blender/draw/tests/draw_curves_test.cc`.
//!
//! Upstream these cases upload curve data to the GPU and run the draw
//! curves compute shaders — topology generation, position interpolation and
//! attribute interpolation — then read the buffers back and compare against
//! expected arrays. This module ports the underlying data model and math to
//! the CPU: curve topology from point offsets ([`CurvesTopology`]), segment
//! lookup with the same end-of-curve convention, and linear interpolation of
//! positions/attributes between control points. Every upstream case is
//! registered in [`TEST_CASES`]. What is not ported is GPU dispatch and
//! buffer read-back; the interpolation results are computed directly.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/tests/draw_curves_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1351;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: GPU compute dispatch and buffer read-back not ported; topology and interpolation math modelled on CPU";

/// Every upstream case registered with `DRAW_TEST`, in source order.
pub const TEST_CASES: &[&str] = &[
    "draw_curves_lib",
    "draw_curves_topology",
    "draw_curves_interpolate_position",
    "draw_curves_interpolate_attributes",
];

/// Curve topology derived from per-curve point counts, mirroring the
/// offsets the topology shader consumes and produces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurvesTopology {
    /// Start point index of each curve; length is `curve_count + 1`, the
    /// last entry being the total point count.
    pub offsets: Vec<u32>,
}

impl CurvesTopology {
    /// Build topology from the number of points in each curve.
    pub fn from_point_counts(counts: &[u32]) -> Self {
        let mut offsets = Vec::with_capacity(counts.len() + 1);
        let mut start = 0u32;
        for count in counts {
            offsets.push(start);
            start += count;
        }
        offsets.push(start);
        Self { offsets }
    }

    pub fn curve_count(&self) -> usize {
        self.offsets.len().saturating_sub(1)
    }

    pub fn point_count(&self) -> u32 {
        self.offsets.last().copied().unwrap_or(0)
    }

    /// Point range `[start, end)` of one curve.
    pub fn curve_range(&self, curve: usize) -> Option<(u32, u32)> {
        let start = *self.offsets.get(curve)?;
        let end = *self.offsets.get(curve + 1)?;
        Some((start, end))
    }

    /// Curve owning a point index, if the point exists.
    pub fn curve_of_point(&self, point: u32) -> Option<usize> {
        if point >= self.point_count() {
            return None;
        }
        // Last offset that is <= point, excluding the sentinel.
        let mut curve = 0;
        for (index, offset) in self.offsets[..self.curve_count()].iter().enumerate() {
            if *offset <= point {
                curve = index;
            }
        }
        Some(curve)
    }

    /// Segment index for a point: the point's index within its curve, with
    /// the final point of a curve mapping back to the last segment — the
    /// end-of-curve convention the upstream topology expectations encode.
    /// Returns `(curve, segment)` or `None` for an out-of-range point or a
    /// curve with fewer than two points.
    pub fn segment_of_point(&self, point: u32) -> Option<(usize, u32)> {
        let curve = self.curve_of_point(point)?;
        let (start, end) = self.curve_range(curve)?;
        let len = end - start;
        if len < 2 {
            return None;
        }
        let local = point - start;
        let segment = local.min(len - 2);
        Some((curve, segment))
    }

    /// Total segments across all curves (points minus curves, for curves
    /// with at least one point).
    pub fn segment_count(&self) -> u32 {
        (0..self.curve_count())
            .filter_map(|curve| self.curve_range(curve))
            .map(|(start, end)| (end - start).saturating_sub(1))
            .sum()
    }
}

/// Linear interpolation between two scalar attribute values.
pub fn interpolate_scalar(a: f32, b: f32, factor: f32) -> f32 {
    a + (b - a) * factor
}

/// Linear interpolation between two 3D positions (with radius in `w`-style
/// fourth component handled by [`interpolate_position_radius`]).
pub fn interpolate_position(a: [f32; 3], b: [f32; 3], factor: f32) -> [f32; 3] {
    [
        interpolate_scalar(a[0], b[0], factor),
        interpolate_scalar(a[1], b[1], factor),
        interpolate_scalar(a[2], b[2], factor),
    ]
}

/// Interpolate a packed position+radius attribute.
pub fn interpolate_position_radius(a: [f32; 4], b: [f32; 4], factor: f32) -> [f32; 4] {
    [
        interpolate_scalar(a[0], b[0], factor),
        interpolate_scalar(a[1], b[1], factor),
        interpolate_scalar(a[2], b[2], factor),
        interpolate_scalar(a[3], b[3], factor),
    ]
}

/// Sample a curve at a normalised parameter `t` in `[0, 1]` over its
/// control points, linearly between neighbouring points. `t` outside the
/// range clamps to the end points; an empty curve yields `None`.
pub fn sample_curve(points: &[[f32; 3]], t: f32) -> Option<[f32; 3]> {
    match points.len() {
        0 => None,
        1 => Some(points[0]),
        len => {
            let scaled = t.clamp(0.0, 1.0) * (len - 1) as f32;
            let index = (scaled.floor() as usize).min(len - 2);
            let factor = scaled - index as f32;
            Some(interpolate_position(points[index], points[index + 1], factor))
        }
    }
}

/// Resample every curve of a topology to `samples_per_curve` evenly spaced
/// positions — the CPU analogue of the position-interpolation dispatch.
pub fn resample_curves(
    topology: &CurvesTopology,
    positions: &[[f32; 3]],
    samples_per_curve: usize,
) -> Vec<[f32; 3]> {
    let mut out = Vec::new();
    if samples_per_curve == 0 {
        return out;
    }
    for curve in 0..topology.curve_count() {
        let Some((start, end)) = topology.curve_range(curve) else {
            continue;
        };
        let points = &positions[start as usize..end as usize];
        for sample in 0..samples_per_curve {
            let t = if samples_per_curve == 1 {
                0.0
            } else {
                sample as f32 / (samples_per_curve - 1) as f32
            };
            if let Some(position) = sample_curve(points, t) {
                out.push(position);
            }
        }
    }
    out
}

/// Interpolate a scalar attribute channel along one curve at parameter `t`,
/// the attribute-interpolation analogue of [`sample_curve`].
pub fn sample_attribute(values: &[f32], t: f32) -> Option<f32> {
    match values.len() {
        0 => None,
        1 => Some(values[0]),
        len => {
            let scaled = t.clamp(0.0, 1.0) * (len - 1) as f32;
            let index = (scaled.floor() as usize).min(len - 2);
            let factor = scaled - index as f32;
            Some(interpolate_scalar(values[index], values[index + 1], factor))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_upstream_cases_registered() {
        assert_eq!(TEST_CASES.len(), 4);
        assert!(TEST_CASES.contains(&"draw_curves_topology"));
    }

    #[test]
    fn topology_offsets_and_ranges() {
        // Two curves of 6 and 3 points, the shape of the upstream
        // library case's index expectations.
        let topology = CurvesTopology::from_point_counts(&[6, 3]);
        assert_eq!(topology.offsets, vec![0, 6, 9]);
        assert_eq!(topology.curve_count(), 2);
        assert_eq!(topology.point_count(), 9);
        assert_eq!(topology.curve_range(1), Some((6, 9)));
        assert_eq!(topology.curve_range(2), None);
        assert_eq!(topology.segment_count(), 7);
        assert_eq!(topology.curve_of_point(5), Some(0));
        assert_eq!(topology.curve_of_point(6), Some(1));
        assert_eq!(topology.curve_of_point(9), None);
    }

    #[test]
    fn end_of_curve_maps_to_last_segment() {
        let topology = CurvesTopology::from_point_counts(&[6, 3]);
        assert_eq!(topology.segment_of_point(0), Some((0, 0)));
        assert_eq!(topology.segment_of_point(4), Some((0, 4)));
        // Final point of the curve reuses the last segment.
        assert_eq!(topology.segment_of_point(5), Some((0, 4)));
        assert_eq!(topology.segment_of_point(8), Some((1, 1)));
        assert_eq!(topology.segment_of_point(9), None);
        let single = CurvesTopology::from_point_counts(&[1]);
        assert_eq!(single.segment_of_point(0), None);
    }

    #[test]
    fn interpolation_matches_linear_expectations() {
        // Descending 1.0 -> 0.0 ramp in quarter steps, as in the upstream
        // position expectations.
        let ramp: Vec<f32> = (0..=4)
            .map(|step| interpolate_scalar(1.0, 0.0, step as f32 / 4.0))
            .collect();
        assert_eq!(ramp, vec![1.0, 0.75, 0.5, 0.25, 0.0]);
        assert_eq!(
            interpolate_position_radius([0.0, 0.0, 0.0, 1.0], [2.0, 2.0, 2.0, 2.0], 0.5),
            [1.0, 1.0, 1.0, 1.5]
        );
    }

    #[test]
    fn sampling_and_resampling() {
        let points = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]];
        assert_eq!(sample_curve(&points, 0.0), Some([0.0, 0.0, 0.0]));
        assert_eq!(sample_curve(&points, 0.5), Some([1.0, 0.0, 0.0]));
        assert_eq!(sample_curve(&points, 1.0), Some([1.0, 1.0, 0.0]));
        assert_eq!(sample_curve(&points, 2.0), Some([1.0, 1.0, 0.0]));
        assert_eq!(sample_curve(&[], 0.5), None);

        let topology = CurvesTopology::from_point_counts(&[3]);
        let resampled = resample_curves(&topology, &points, 5);
        assert_eq!(resampled.len(), 5);
        assert_eq!(resampled[0], [0.0, 0.0, 0.0]);
        assert_eq!(resampled[4], [1.0, 1.0, 0.0]);
        assert_eq!(sample_attribute(&[0.0, 10.0], 0.25), Some(2.5));
    }
}
