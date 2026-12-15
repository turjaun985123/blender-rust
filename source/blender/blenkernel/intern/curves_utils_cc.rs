//! Selection / grouping utilities over curve offsets.
//! Omissions (written-partial): IndexMask/LinearAllocator internals
//! (selections are sorted Vec<usize>), GPointer typed fill (generic T),
//! attribute copying in copy_only_curve_domain (curve-domain arrays only),
//! threading.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/curves_utils.cc";
pub const ORIGINAL_LINES: u32 = 318;
pub const STATUS: &str = "written-partial";

use std::collections::BTreeMap;
use std::ops::Range;

pub const CURVE_TYPE_CATMULL_ROM: i8 = 0;
pub const CURVE_TYPE_POLY: i8 = 1;
pub const CURVE_TYPE_BEZIER: i8 = 2;
pub const CURVE_TYPE_NURBS: i8 = 3;
pub const CURVE_TYPES_NUM: usize = 4;
pub const NURBS_KNOT_MODE_NORMAL: i8 = 0;
pub const NURBS_KNOT_MODE_CUSTOM: i8 = 4;

pub type IndexMask = Vec<usize>;
pub fn mask_from_predicate(range: Range<usize>, pred: impl Fn(usize) -> bool) -> IndexMask {
    range.filter(|&i| pred(i)).collect()
}
pub fn mask_difference(a: &[usize], b: &[usize]) -> IndexMask {
    a.iter().copied().filter(|i| !b.contains(i)).collect()
}
pub fn mask_intersection(a: &[usize], b: &[usize]) -> IndexMask {
    a.iter().copied().filter(|i| b.contains(i)).collect()
}

/// Minimal curves container the utilities operate on.
#[derive(Clone, Debug, Default)]
pub struct Curves {
    pub offsets: Vec<usize>, // curves+1
    pub positions: Vec<[f32;3]>,
    pub handle_left: Vec<[f32;3]>,
    pub handle_right: Vec<[f32;3]>,
    pub curve_types: Vec<i8>,
    pub cyclic: Vec<bool>,
    pub knots_mode: Vec<i8>,
    pub custom_knots: Vec<f32>,
    pub custom_knot_offsets: Vec<usize>,
    pub curve_domain: BTreeMap<String, Vec<f32>>,
    pub type_counts: [usize; CURVE_TYPES_NUM],
}
impl Curves {
    pub fn new(counts: &[usize]) -> Self {
        let mut offsets = vec![0; counts.len()+1];
        for (i,c) in counts.iter().enumerate() { offsets[i+1] = offsets[i] + c; }
        let points = *offsets.last().unwrap();
        let mut g = Self {
            offsets,
            positions: vec![[0.0;3]; points],
            handle_left: vec![[0.0;3]; points],
            handle_right: vec![[0.0;3]; points],
            curve_types: vec![CURVE_TYPE_CATMULL_ROM; counts.len()],
            cyclic: vec![false; counts.len()],
            knots_mode: vec![NURBS_KNOT_MODE_NORMAL; counts.len()],
            custom_knot_offsets: vec![0; counts.len()+1],
            ..Default::default()
        };
        g.update_type_counts();
        g
    }
    pub fn curves_num(&self) -> usize { self.curve_types.len() }
    pub fn points_num(&self) -> usize { self.positions.len() }
    pub fn is_empty(&self) -> bool { self.curves_num() == 0 && self.points_num() == 0 }
    pub fn curve_range(&self, i: usize) -> Range<usize> { self.offsets[i]..self.offsets[i+1] }
    pub fn update_type_counts(&mut self) {
        self.type_counts = [0; CURVE_TYPES_NUM];
        for t in &self.curve_types {
            if (0..4).contains(t) { self.type_counts[*t as usize] += 1; }
        }
    }
    pub fn has_curve_with_type(&self, ty: i8) -> bool {
        (0..4).contains(&ty) && self.type_counts[ty as usize] > 0
    }
    pub fn nurbs_has_custom_knots(&self) -> bool {
        self.knots_mode.iter().any(|m| *m == NURBS_KNOT_MODE_CUSTOM)
    }
    pub fn nurbs_custom_knot_curves(&self) -> IndexMask {
        mask_from_predicate(0..self.curves_num(),
            |i| self.knots_mode[i] == NURBS_KNOT_MODE_CUSTOM)
    }
    /// Rebuild custom knot offsets: custom curves keep their knots,
    /// others get empty ranges (size update after mode changes).
    pub fn nurbs_custom_knots_update_size(&mut self) {
        if self.custom_knot_offsets.len() != self.curves_num() + 1 {
            self.custom_knot_offsets = vec![0; self.curves_num()+1];
            return;
        }
        let old_offsets = self.custom_knot_offsets.clone();
        let old_knots = self.custom_knots.clone();
        self.custom_knots.clear();
        self.custom_knot_offsets = vec![0; self.curves_num()+1];
        for i in 0..self.curves_num() {
            if self.knots_mode[i] == NURBS_KNOT_MODE_CUSTOM {
                let (a,b) = (old_offsets[i], old_offsets[i+1]);
                if b <= old_knots.len() && b >= a {
                    self.custom_knots.extend_from_slice(&old_knots[a..b]);
                }
            }
            self.custom_knot_offsets[i+1] = self.custom_knots.len();
        }
    }
}

pub fn point_to_curve_selection(offsets: &[usize], point_mask: &[usize]) -> IndexMask {
    let curves = offsets.len().saturating_sub(1);
    mask_from_predicate(0..curves, |ci| {
        point_mask.iter().any(|&p| p >= offsets[ci] && p < offsets[ci+1])
    })
}
pub fn curve_to_point_selection(offsets: &[usize], curve_selection: &[usize]) -> IndexMask {
    let mut out = Vec::new();
    for &ci in curve_selection {
        if ci + 1 < offsets.len() { out.extend(offsets[ci]..offsets[ci+1]); }
    }
    out.sort_unstable();
    out.dedup();
    out
}
pub fn indices_for_type(types: &[i8], type_counts: [usize; CURVE_TYPES_NUM],
                        ty: i8, selection: &[usize]) -> IndexMask {
    if (0..4).contains(&ty) && type_counts[ty as usize] == types.len() {
        return selection.to_vec();
    }
    selection.iter().copied()
        .filter(|&i| types.get(i) == Some(&ty)).collect()
}
pub fn curve_type_point_selection(curves: &Curves, ty: i8) -> IndexMask {
    let all: Vec<usize> = (0..curves.curves_num()).collect();
    let curve_sel = indices_for_type(&curves.curve_types, curves.type_counts, ty, &all);
    curve_to_point_selection(&curves.offsets, &curve_sel)
}
pub fn fill_points<T: Clone>(offsets: &[usize], curve_selection: &[usize],
                             value: &T, dst: &mut [T]) {
    for &ci in curve_selection {
        if ci + 1 >= offsets.len() { continue; }
        for slot in dst.iter_mut().take(offsets[ci+1]).skip(offsets[ci]) {
            *slot = value.clone();
        }
    }
}
/// New curves with 0 points but same curve count / curve-domain data.
pub fn copy_only_curve_domain(src: &Curves) -> Curves {
    let mut dst = Curves::new(&vec![0; src.curves_num()]);
    dst.curve_types = src.curve_types.clone();
    dst.cyclic = src.cyclic.clone();
    dst.knots_mode = src.knots_mode.clone();
    dst.curve_domain = src.curve_domain.clone();
    dst.type_counts = src.type_counts;
    dst
}
pub fn foreach_curve_by_type<F>(types: &[i8], counts: [usize; CURVE_TYPES_NUM],
                                selection: &[usize], mut f: F)
where F: FnMut(i8, IndexMask) {
    for ty in [CURVE_TYPE_CATMULL_ROM, CURVE_TYPE_POLY, CURVE_TYPE_BEZIER, CURVE_TYPE_NURBS] {
        let mask = indices_for_type(types, counts, ty, selection);
        if !mask.is_empty() { f(ty, mask); }
    }
}

/// For each curve with selected points: (curve, curve point range,
/// selected sub-ranges). Unselected callback gets contiguous blocks of
/// curves with no selection: (curve range, point range).
pub fn foreach_selected_point_ranges_per_curve<S, U>(
    mask: &[usize], offsets: &[usize], mut selected_fn: S, mut unselected_fn: Option<U>)
where S: FnMut(usize, Range<usize>, &[Range<usize>]),
      U: FnMut(Range<usize>, Range<usize>) {
    let curves_num = offsets.len().saturating_sub(1);
    let mut sorted: Vec<usize> = mask.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    let mut next_unselected_start = 0usize;
    let mut i = 0usize;
    while i < sorted.len() {
        let point = sorted[i];
        // Find owning curve.
        let ci = match (0..curves_num).find(|&c| point >= offsets[c] && point < offsets[c+1]) {
            Some(c) => c,
            None => { i += 1; continue; }
        };
        if ci > next_unselected_start {
            if let Some(u) = unselected_fn.as_mut() {
                u(next_unselected_start..ci, offsets[next_unselected_start]..offsets[ci]);
            }
        }
        // Collect selected ranges within this curve.
        let mut ranges: Vec<Range<usize>> = Vec::new();
        while i < sorted.len() && sorted[i] < offsets[ci+1] {
            let start = sorted[i];
            let mut end = start + 1;
            i += 1;
            while i < sorted.len() && sorted[i] == end && end < offsets[ci+1] {
                end += 1; i += 1;
            }
            ranges.push(start..end);
        }
        selected_fn(ci, offsets[ci]..offsets[ci+1], &ranges);
        next_unselected_start = ci + 1;
    }
    if next_unselected_start < curves_num {
        if let Some(u) = unselected_fn.as_mut() {
            u(next_unselected_start..curves_num,
              offsets[next_unselected_start]..offsets[curves_num]);
        }
    }
}

pub mod bezier {
    use super::*;
    /// Interleaved [handle_left, position, handle_right] per point;
    /// empty when no Bezier curves. Unselected points stay zero.
    pub fn retrieve_all_positions(curves: &Curves, selection: &[usize]) -> Vec<[f32;3]> {
        if curves.is_empty() || !curves.has_curve_with_type(CURVE_TYPE_BEZIER) {
            return Vec::new();
        }
        let mut all = vec![[0.0;3]; curves.points_num() * 3];
        for &ci in selection {
            if ci >= curves.curves_num() { continue; }
            for p in curves.curve_range(ci) {
                all[p*3] = curves.handle_left[p];
                all[p*3+1] = curves.positions[p];
                all[p*3+2] = curves.handle_right[p];
            }
        }
        all
    }
    pub fn write_all_positions(curves: &mut Curves, selection: &[usize],
                               all_positions: &[[f32;3]]) {
        if selection.is_empty() || curves.is_empty()
            || !curves.has_curve_with_type(CURVE_TYPE_BEZIER) { return; }
        for &ci in selection {
            if ci >= curves.curves_num() { continue; }
            for p in curves.curve_range(ci) {
                if p*3+2 >= all_positions.len() { return; }
                curves.handle_left[p] = all_positions[p*3];
                curves.positions[p] = all_positions[p*3+1];
                curves.handle_right[p] = all_positions[p*3+2];
            }
        }
    }
}

pub mod nurbs {
    use super::*;
    /// Copy custom knots of selected src curves into dst starting at
    /// dst curve `dst_curve_offset` (dst offsets must be pre-sized).
    pub fn gather_custom_knots(src: &Curves, src_curves: &[usize],
                               dst_curve_offset: usize, dst: &mut Curves) {
        if dst.custom_knot_offsets.len() != dst.curves_num() + 1 { return; }
        // Rebuild dst knots preserving curves before the offset block and
        // replacing the block for the gathered curves in order.
        let mut new_knots: Vec<f32> = Vec::new();
        let mut new_offsets = vec![0; dst.curves_num()+1];
        for ci in 0..dst.curves_num() {
            let gathered_index = if ci >= dst_curve_offset {
                src_curves.get(ci - dst_curve_offset)
            } else { None };
            match gathered_index {
                Some(&src_ci) if src_ci < src.curves_num()
                    && src.custom_knot_offsets.len() == src.curves_num()+1 => {
                    let (a,b) = (src.custom_knot_offsets[src_ci],
                                 src.custom_knot_offsets[src_ci+1]);
                    if b <= src.custom_knots.len() && b >= a {
                        new_knots.extend_from_slice(&src.custom_knots[a..b]);
                    }
                }
                _ => {
                    let (a,b) = (dst.custom_knot_offsets[ci], dst.custom_knot_offsets[ci+1]);
                    if b <= dst.custom_knots.len() && b >= a {
                        new_knots.extend_from_slice(&dst.custom_knots[a..b]);
                    }
                }
            }
            new_offsets[ci+1] = new_knots.len();
        }
        dst.custom_knots = new_knots;
        dst.custom_knot_offsets = new_offsets;
    }
    /// Curves in mask whose mode is CUSTOM get regular/cyclic mode instead.
    pub fn update_custom_knot_modes(mask: &[usize], mode_for_regular: i8,
                                    mode_for_cyclic: i8, curves: &mut Curves) {
        for &ci in mask {
            if ci < curves.curves_num() && curves.knots_mode[ci] == NURBS_KNOT_MODE_CUSTOM {
                curves.knots_mode[ci] = if curves.cyclic[ci] { mode_for_cyclic } else { mode_for_regular };
            }
        }
        curves.nurbs_custom_knots_update_size();
    }
    pub fn copy_custom_knots(src: &Curves, exclude_curves: &[usize], dst: &mut Curves) {
        assert_eq!(src.curves_num(), dst.curves_num());
        if src.nurbs_has_custom_knots() {
            update_custom_knot_modes(exclude_curves, NURBS_KNOT_MODE_NORMAL,
                                     NURBS_KNOT_MODE_NORMAL, dst);
            let keep = mask_difference(&src.nurbs_custom_knot_curves(), exclude_curves);
            // Gather each kept curve into its own dst slot.
            for &ci in &keep {
                dst.knots_mode[ci] = NURBS_KNOT_MODE_CUSTOM;
            }
            if keep.windows(2).all(|w| w[1] == w[0] + 1) {
                gather_custom_knots(src, &keep, keep.first().copied().unwrap_or(0), dst);
            } else {
                for &ci in &keep {
                    gather_custom_knots(src, &[ci], ci, dst);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selections() {
        let offsets = vec![0,3,5,9];
        assert_eq!(point_to_curve_selection(&offsets, &[4,8]), vec![1,2]);
        assert_eq!(curve_to_point_selection(&offsets, &[0,2]), vec![0,1,2,5,6,7,8]);
        let mut dst = vec![0;9];
        fill_points(&offsets, &[1], &7, &mut dst);
        assert_eq!(dst, vec![0,0,0,7,7,0,0,0,0]);
    }
    #[test]
    fn type_indices_and_foreach() {
        let types = vec![0,1,2,1,3];
        let counts = [1,2,1,1];
        assert_eq!(indices_for_type(&types, counts, 1, &[0,1,2,3,4]), vec![1,3]);
        let mut seen = Vec::new();
        foreach_curve_by_type(&types, counts, &[0,1,2,3,4], |ty,mask| seen.push((ty,mask)));
        assert_eq!(seen.len(), 4);
        assert_eq!(seen[1], (1, vec![1,3]));
    }
    #[test]
    fn selected_ranges() {
        let offsets = vec![0,4,7,10];
        let mut selected = Vec::new();
        let mut unselected = Vec::new();
        foreach_selected_point_ranges_per_curve(&[1,2,8], &offsets,
            |ci, range, ranges| selected.push((ci, range, ranges.to_vec())),
            Some(|c: Range<usize>, p: Range<usize>| unselected.push((c,p))));
        assert_eq!(selected, vec![(0, 0..4, vec![1..3]), (2, 7..10, vec![8..9])]);
        assert_eq!(unselected, vec![(1..2, 4..7)]);
    }
    #[test]
    fn bezier_all_positions_roundtrip() {
        let mut curves = Curves::new(&[2]);
        curves.curve_types[0] = CURVE_TYPE_BEZIER;
        curves.update_type_counts();
        curves.positions[0] = [1.0,0.0,0.0];
        curves.handle_left[0] = [0.0,0.0,0.0];
        curves.handle_right[0] = [2.0,0.0,0.0];
        let all = bezier::retrieve_all_positions(&curves, &[0]);
        assert_eq!(all.len(), 6);
        assert_eq!(all[1], [1.0,0.0,0.0]);
        let mut other = Curves::new(&[2]);
        other.curve_types[0] = CURVE_TYPE_BEZIER;
        other.update_type_counts();
        bezier::write_all_positions(&mut other, &[0], &all);
        assert_eq!(other.positions[0], [1.0,0.0,0.0]);
        assert_eq!(other.handle_right[0], [2.0,0.0,0.0]);
        // No bezier curves -> empty.
        let poly = Curves::new(&[2]);
        assert!(bezier::retrieve_all_positions(&poly, &[0]).is_empty());
    }
    #[test]
    fn custom_knots_copy_and_update() {
        let mut src = Curves::new(&[4,4]);
        src.knots_mode = vec![NURBS_KNOT_MODE_CUSTOM, NURBS_KNOT_MODE_CUSTOM];
        src.custom_knots = vec![0.0,0.0,1.0,1.0, 0.0,1.0,2.0,3.0];
        src.custom_knot_offsets = vec![0,4,8];
        let mut dst = Curves::new(&[4,4]);
        dst.knots_mode = vec![NURBS_KNOT_MODE_CUSTOM, NURBS_KNOT_MODE_CUSTOM];
        dst.custom_knot_offsets = vec![0,0,0];
        nurbs::copy_custom_knots(&src, &[1], &mut dst);
        assert_eq!(dst.knots_mode[1], NURBS_KNOT_MODE_NORMAL);
        assert_eq!(&dst.custom_knots[dst.custom_knot_offsets[0]..dst.custom_knot_offsets[1]],
                   &[0.0,0.0,1.0,1.0]);
        nurbs::update_custom_knot_modes(&[0], 1, 2, &mut dst);
        assert_eq!(dst.knots_mode[0], 1);
    }
    #[test]
    fn copy_only_curve_domain_keeps_curves() {
        let mut src = Curves::new(&[3,2]);
        src.curve_domain.insert("x".into(), vec![1.0,2.0]);
        let dst = copy_only_curve_domain(&src);
        assert_eq!(dst.curves_num(), 2);
        assert_eq!(dst.points_num(), 0);
        assert_eq!(dst.curve_domain["x"], vec![1.0,2.0]);
    }
}
