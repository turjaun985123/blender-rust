//! End-point masks for curves geometry.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curves/intern/curves_masks.cc";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";

/// Stand-in for `bke::CurvesGeometry` offsets (`points_by_curve`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CurvesGeometry { pub offsets: Vec<usize> }
impl CurvesGeometry {
    pub fn new(sizes: &[usize]) -> Self {
        let mut offsets = vec![0];
        for &s in sizes { offsets.push(offsets.last().unwrap() + s); }
        Self { offsets }
    }
    pub fn points_num(&self) -> usize { *self.offsets.last().unwrap_or(&0) }
    pub fn curves_num(&self) -> usize { self.offsets.len().saturating_sub(1) }
    pub fn points_by_curve(&self, curve: usize) -> std::ops::Range<usize> {
        self.offsets[curve]..self.offsets[curve + 1]
    }
}

/// Mask of the `amount_start` first and `amount_end` last points of each
/// curve in `curves_mask`; `inverted` flips the result. Points of curves
/// outside the mask count as end points unless inverted (matching upstream:
/// the buffer starts filled with `!inverted` and only masked curves clear
/// their interior). Amounts are clamped saturatingly (upstream asserts they fit).
pub fn end_points(curves: &CurvesGeometry, curves_mask: &[usize],
                  amount_start: usize, amount_end: usize, inverted: bool) -> Vec<usize> {
    let mut flags = vec![!inverted; curves.points_num()];
    for &curve_i in curves_mask {
        if curve_i >= curves.curves_num() { continue; }
        let range = curves.points_by_curve(curve_i);
        // drop_front(amount_start).drop_back(amount_end), saturating.
        let start = (range.start + amount_start).min(range.end);
        let end = range.end.saturating_sub(amount_end).max(start);
        for f in &mut flags[start..end] { *f = inverted; }
    }
    flags.iter().enumerate().filter_map(|(i, &f)| f.then_some(i)).collect()
}

/// Overload applying to every curve.
pub fn end_points_all(curves: &CurvesGeometry, amount_start: usize,
                      amount_end: usize, inverted: bool) -> Vec<usize> {
    let all: Vec<usize> = (0..curves.curves_num()).collect();
    end_points(curves, &all, amount_start, amount_end, inverted)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ends_and_inversion() {
        let c = CurvesGeometry::new(&[5, 3]);
        assert_eq!(end_points_all(&c, 1, 1, false), vec![0, 4, 5, 7]);
        assert_eq!(end_points_all(&c, 1, 1, true), vec![1, 2, 3, 6]);
        assert_eq!(end_points_all(&c, 2, 0, false), vec![0, 1, 5, 6]);
        // Unmasked curve keeps all points (non-inverted).
        assert_eq!(end_points(&c, &[0], 1, 1, false), vec![0, 4, 5, 6, 7]);
        // Over-large amounts: interior swallows the curve.
        assert_eq!(end_points_all(&c, 99, 99, false), (0..8).collect::<Vec<_>>());
        assert_eq!(end_points_all(&CurvesGeometry::default(), 1, 1, false).len(), 0);
    }
}
