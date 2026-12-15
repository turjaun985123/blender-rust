//! Structural editing of curves geometry: remove/duplicate/split/
//! separate/add/resize/reorder, built on selected-range pieces.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curves/intern/curves_edit.cc";
pub const ORIGINAL_LINES: u32 = 736;
pub const STATUS: &str = "written-partial: generic attribute gathering modeled for f32 point/curve attributes; custom-knot copying simplified";

use std::ops::Range;
pub type Vec3 = [f32; 3];

#[derive(Clone, Debug, Default)]
pub struct CurvesGeometry {
    pub offsets: Vec<usize>,
    pub positions: Vec<Vec3>,
    pub point_attributes: Vec<(String, Vec<f32>)>,
    pub curve_attributes: Vec<(String, Vec<f32>)>,
    pub selection: Vec<bool>,
    pub cyclic: Vec<bool>,
    pub curve_types: Vec<u8>,
    pub topology_changed: bool,
}
impl CurvesGeometry {
    pub fn new(sizes: &[usize]) -> Self {
        let mut offsets = vec![0];
        for &s in sizes { offsets.push(offsets.last().unwrap() + s); }
        let n = *offsets.last().unwrap();
        Self { offsets, positions: vec![[0.0; 3]; n], selection: vec![false; n],
               cyclic: vec![false; sizes.len()], curve_types: vec![0; sizes.len()],
               ..Default::default() }
    }
    pub fn curves_num(&self) -> usize { self.offsets.len().saturating_sub(1) }
    pub fn points_num(&self) -> usize { *self.offsets.last().unwrap_or(&0) }
    pub fn is_empty(&self) -> bool { self.curves_num() == 0 }
    pub fn points_by_curve(&self, c: usize) -> Range<usize> {
        self.offsets[c]..self.offsets[c + 1]
    }
    pub fn curve_sizes(&self) -> Vec<usize> {
        (0..self.curves_num()).map(|c| self.points_by_curve(c).len()).collect()
    }
}

/// One output curve assembled from one or two source ranges (two when a
/// cyclic loop merge joins the tail range with the head range).
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub src_curve: usize,
    pub ranges: Vec<Range<usize>>,
    pub cyclic: bool,
}
impl Piece { pub fn size(&self) -> usize { self.ranges.iter().map(Range::len).sum() } }

pub fn selected_ranges(mask: &[bool], range: Range<usize>) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut i = range.start;
    while i < range.end {
        if mask.get(i).copied().unwrap_or(false) {
            let start = i;
            while i + 1 < range.end && mask.get(i + 1).copied().unwrap_or(false) { i += 1; }
            out.push(start..i + 1);
        }
        i += 1;
    }
    out
}

/// `curve_offsets_from_selection`: each selected range becomes a curve;
/// on a cyclic curve whose first and last ranges touch both ends, they
/// merge into one curve (tail first, then head). Result is cyclic only
/// when the whole original curve was selected as one range.
pub fn pieces_from_selection(ranges: &[Range<usize>], points: Range<usize>,
                             curve: usize, cyclic: bool) -> Vec<Piece> {
    if ranges.is_empty() { return Vec::new(); }
    let merge_loop = cyclic && ranges[0].len() < points.len()
        && ranges[0].start == points.start && ranges[ranges.len() - 1].end == points.end
        && ranges.len() > 1;
    let new_cyclic = cyclic && ranges[0].len() == points.len();
    let mut pieces: Vec<Piece> = ranges.iter().skip(usize::from(merge_loop))
        .map(|r| Piece { src_curve: curve, ranges: vec![r.clone()], cyclic: new_cyclic })
        .collect();
    if merge_loop {
        pieces.last_mut().unwrap().ranges.push(ranges[0].clone());
    }
    pieces
}

/// `invert_ranges`: complement of `ranges` inside `universe`.
pub fn invert_ranges(universe: Range<usize>, ranges: &[Range<usize>]) -> Vec<Range<usize>> {
    if ranges.is_empty() { return vec![universe]; }
    let mut out = Vec::new();
    let mut start = universe.start;
    for r in ranges {
        if start < r.start { out.push(start..r.start); }
        start = r.end;
    }
    if start < universe.end { out.push(start..universe.end); }
    out
}

/// `extend_range_by_1_within_bounds`: grow each range by one point on
/// both sides (clamped, wrapping single points for cyclic curves),
/// merging overlaps.
pub fn extend_ranges_by_1(universe: Range<usize>, cyclic: bool,
                          ranges: &[Range<usize>]) -> Vec<Range<usize>> {
    if ranges.is_empty() { return Vec::new(); }
    let first_match = ranges[0].start == universe.start;
    let last_match = ranges[ranges.len() - 1].end == universe.end;
    let add_first = cyclic && last_match && !first_match;
    let add_last = cyclic && first_match && !last_match;
    let extend = |r: &Range<usize>| {
        r.start.saturating_sub(1).max(universe.start)..(r.end + 1).min(universe.end)
    };
    let mut out: Vec<Range<usize>> = Vec::new();
    let mut current = if add_first { universe.start..universe.start + 1 }
                      else { extend(&ranges[0]) };
    for r in ranges.iter().skip(usize::from(!add_first)) {
        let extended = extend(r);
        if extended.start < current.end {
            current.end = current.end.max(extended.end);
        } else {
            out.push(current);
            current = extended;
        }
    }
    out.push(current);
    if add_last { out.push(universe.end - 1..universe.end); }
    out
}

/// `copy_data_to_geometry`: gather curve/point data for `pieces`.
pub fn copy_data_to_geometry(src: &CurvesGeometry, pieces: &[Piece]) -> CurvesGeometry {
    let mut out = CurvesGeometry::new(&pieces.iter().map(Piece::size).collect::<Vec<_>>());
    out.cyclic = pieces.iter().map(|p| p.cyclic).collect();
    out.curve_types = pieces.iter().map(|p| src.curve_types[p.src_curve]).collect();
    out.curve_attributes = src.curve_attributes.iter().map(|(name, values)| {
        (name.clone(), pieces.iter().map(|p| values[p.src_curve]).collect())
    }).collect();
    out.point_attributes = src.point_attributes.iter()
        .map(|(name, _)| (name.clone(), vec![0.0; out.points_num()])).collect();
    let mut dst = 0;
    for piece in pieces {
        for range in &piece.ranges {
            for p in range.clone() {
                out.positions[dst] = src.positions[p];
                out.selection[dst] = src.selection.get(p).copied().unwrap_or(false);
                for (i, (_, values)) in src.point_attributes.iter().enumerate() {
                    out.point_attributes[i].1[dst] = values[p];
                }
                dst += 1;
            }
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain { Point, Curve }

/// `remove_selection`: delete selected points or curves; returns whether
/// the domain size changed. Missing selection attribute means all selected
/// upstream (default true) — pass `selection: None` for that.
pub fn remove_selection(curves: &mut CurvesGeometry, domain: AttrDomain,
                        selection: Option<&[bool]>) -> bool {
    let orig = match domain { AttrDomain::Point => curves.points_num(),
                              AttrDomain::Curve => curves.curves_num() };
    match domain {
        AttrDomain::Point => {
            let keep: Vec<bool> = (0..curves.points_num())
                .map(|i| !selection.map(|s| s.get(i).copied().unwrap_or(false)).unwrap_or(true))
                .collect();
            let pieces: Vec<Piece> = (0..curves.curves_num()).map(|c| Piece {
                src_curve: c, cyclic: curves.cyclic[c],
                ranges: selected_ranges(&keep, curves.points_by_curve(c)),
            }).collect();
            // Pieces above split kept ranges; rebuild preserving curve count
            // by gathering kept points per curve directly.
            let mut out = CurvesGeometry::new(&pieces.iter().map(Piece::size).collect::<Vec<_>>());
            out.cyclic.clone_from(&curves.cyclic);
            out.curve_types.clone_from(&curves.curve_types);
            out.curve_attributes.clone_from(&curves.curve_attributes);
            out.point_attributes = curves.point_attributes.iter()
                .map(|(n, _)| (n.clone(), vec![0.0; out.points_num()])).collect();
            let mut dst = 0;
            for piece in &pieces {
                for range in &piece.ranges {
                    for p in range.clone() {
                        out.positions[dst] = curves.positions[p];
                        for (i, (_, v)) in curves.point_attributes.iter().enumerate() {
                            out.point_attributes[i].1[dst] = v[p];
                        }
                        dst += 1;
                    }
                }
            }
            *curves = out;
        }
        AttrDomain::Curve => {
            let pieces: Vec<Piece> = (0..curves.curves_num())
                .filter(|&c| !selection.map(|s| s.get(c).copied().unwrap_or(false)).unwrap_or(true))
                .map(|c| Piece { src_curve: c, cyclic: curves.cyclic[c],
                                 ranges: vec![curves.points_by_curve(c)] })
                .collect();
            *curves = copy_data_to_geometry(curves, &pieces);
        }
    }
    let now = match domain { AttrDomain::Point => curves.points_num(),
                             AttrDomain::Curve => curves.curves_num() };
    now != orig
}

/// Append `pieces` (from the same geometry) as new curves; new points
/// become the selection, old points are deselected.
fn append_pieces(curves: &mut CurvesGeometry, pieces: &[Piece]) {
    if pieces.is_empty() { return; }
    let old_points = curves.points_num();
    let appended = copy_data_to_geometry(curves, pieces);
    curves.offsets.pop();
    curves.offsets.extend(appended.offsets.iter().skip(1).map(|o| o + old_points));
    curves.positions.extend(appended.positions);
    for (i, (_, values)) in appended.point_attributes.into_iter().enumerate() {
        curves.point_attributes[i].1.extend(values);
    }
    for (i, (_, values)) in appended.curve_attributes.into_iter().enumerate() {
        curves.curve_attributes[i].1.extend(values);
    }
    curves.cyclic.extend(appended.cyclic);
    curves.curve_types.extend(appended.curve_types);
    curves.selection = vec![false; old_points];
    curves.selection.extend(vec![true; curves.points_num() - old_points]);
}

/// `duplicate_points`: selected ranges become new curves.
pub fn duplicate_points(curves: &mut CurvesGeometry, mask: &[bool]) {
    if curves.is_empty() { return; }
    let mut pieces = Vec::new();
    for c in 0..curves.curves_num() {
        let points = curves.points_by_curve(c);
        let ranges = selected_ranges(mask, points.clone());
        pieces.extend(pieces_from_selection(&ranges, points, c, curves.cyclic[c]));
    }
    append_pieces(curves, &pieces);
}

/// `duplicate_curves`: whole curves in `mask` are appended.
pub fn duplicate_curves(curves: &mut CurvesGeometry, mask: &[usize]) {
    let pieces: Vec<Piece> = mask.iter().filter(|&&c| c < curves.curves_num())
        .map(|&c| Piece { src_curve: c, cyclic: curves.cyclic[c],
                          ranges: vec![curves.points_by_curve(c)] })
        .collect();
    append_pieces(curves, &pieces);
}

/// Shared split/separate core. For each curve with selection: selected
/// pieces first, then the preserved remainder (unselected ranges extended
/// by one point each side so segments keep their endpoints).
fn split_pieces(curves: &CurvesGeometry, mask: &[bool])
    -> (Vec<Piece>, Vec<Piece>, Vec<bool>) {
    let (mut selected, mut retained, mut retained_is_whole) = (Vec::new(), Vec::new(), Vec::new());
    for c in 0..curves.curves_num() {
        let points = curves.points_by_curve(c);
        let ranges = selected_ranges(mask, points.clone());
        if ranges.is_empty() {
            retained.push(Piece { src_curve: c, cyclic: curves.cyclic[c],
                                  ranges: vec![points] });
            retained_is_whole.push(true);
            continue;
        }
        selected.extend(pieces_from_selection(&ranges, points.clone(), c, curves.cyclic[c]));
        let unselected = invert_ranges(points.clone(), &ranges);
        let preserve = extend_ranges_by_1(points.clone(), curves.cyclic[c], &unselected);
        let can_merge_loop = !unselected.is_empty()
            && (unselected[0].start == points.start
                || unselected[unselected.len() - 1].end == points.end);
        let pieces = pieces_from_selection(&preserve, points, c,
                                           curves.cyclic[c] && can_merge_loop);
        retained_is_whole.extend(vec![false; pieces.len()]);
        retained.extend(pieces);
    }
    (selected, retained, retained_is_whole)
}

/// `split_points`: selected pieces and preserved remainder in one geometry;
/// remainder (and untouched curves) are deselected.
pub fn split_points(curves: &CurvesGeometry, mask: &[bool]) -> CurvesGeometry {
    // Upstream interleaves per curve: selected pieces, then remainder.
    let mut pieces = Vec::new();
    let mut deselect = Vec::new();
    for c in 0..curves.curves_num() {
        let points = curves.points_by_curve(c);
        let ranges = selected_ranges(mask, points.clone());
        if ranges.is_empty() {
            deselect.push(pieces.len());
            pieces.push(Piece { src_curve: c, cyclic: curves.cyclic[c], ranges: vec![points] });
            continue;
        }
        pieces.extend(pieces_from_selection(&ranges, points.clone(), c, curves.cyclic[c]));
        let unselected = invert_ranges(points.clone(), &ranges);
        let preserve = extend_ranges_by_1(points.clone(), curves.cyclic[c], &unselected);
        let can_merge_loop = !unselected.is_empty()
            && (unselected[0].start == points.start
                || unselected[unselected.len() - 1].end == points.end);
        let rest = pieces_from_selection(&preserve, points, c,
                                         curves.cyclic[c] && can_merge_loop);
        deselect.extend(pieces.len()..pieces.len() + rest.len());
        pieces.extend(rest);
    }
    let mut out = copy_data_to_geometry(curves, &pieces);
    for c in deselect {
        for p in out.points_by_curve(c) { out.selection[p] = false; }
    }
    out
}

/// `separate_points`: selected pieces go to `separated`, remainder stays
/// in `retained` with selection cleared.
pub fn separate_points(curves: &CurvesGeometry, mask: &[bool])
    -> (CurvesGeometry, CurvesGeometry) {
    let (selected, retained, _) = split_pieces(curves, mask);
    let separated = copy_data_to_geometry(curves, &selected);
    let mut retained_geo = copy_data_to_geometry(curves, &retained);
    retained_geo.selection.iter_mut().for_each(|s| *s = false);
    (separated, retained_geo)
}

/// `add_curves`: append empty curves of the given sizes, default-filled.
pub fn add_curves(curves: &mut CurvesGeometry, new_sizes: &[usize]) {
    let orig_points = curves.points_num();
    let mut offset = orig_points;
    for &size in new_sizes {
        offset += size;
        curves.offsets.push(offset);
        curves.cyclic.push(false);
        curves.curve_types.push(0);
        for (_, values) in &mut curves.curve_attributes { values.push(0.0); }
    }
    let added = offset - orig_points;
    curves.positions.extend(vec![[0.0; 3]; added]);
    curves.selection.extend(vec![false; added]);
    for (_, values) in &mut curves.point_attributes {
        values.extend(vec![0.0; added]);
    }
}

/// `resize_curves`: resize listed curves, truncating or default-padding
/// point data; unlisted curves copy over. Tags topology changed.
pub fn resize_curves(curves: &mut CurvesGeometry, curves_to_resize: &[usize],
                     new_sizes: &[usize]) {
    if curves_to_resize.is_empty() { return; }
    debug_assert_eq!(curves_to_resize.len(), new_sizes.len());
    let mut sizes = curves.curve_sizes();
    for (&c, &size) in curves_to_resize.iter().zip(new_sizes) {
        if c < sizes.len() { sizes[c] = size; }
    }
    let mut out = CurvesGeometry::new(&sizes);
    out.cyclic.clone_from(&curves.cyclic);
    out.curve_types.clone_from(&curves.curve_types);
    out.curve_attributes.clone_from(&curves.curve_attributes);
    out.point_attributes = curves.point_attributes.iter()
        .map(|(n, _)| (n.clone(), vec![0.0; out.points_num()])).collect();
    for c in 0..curves.curves_num() {
        let src = curves.points_by_curve(c);
        let dst = out.points_by_curve(c);
        let copy = src.len().min(dst.len());
        out.positions[dst.start..dst.start + copy]
            .copy_from_slice(&curves.positions[src.start..src.start + copy]);
        out.selection[dst.start..dst.start + copy]
            .copy_from_slice(&curves.selection[src.start..src.start + copy]);
        for (i, (_, values)) in curves.point_attributes.iter().enumerate() {
            out.point_attributes[i].1[dst.start..dst.start + copy]
                .copy_from_slice(&values[src.start..src.start + copy]);
        }
    }
    out.topology_changed = true;
    *curves = out;
}

/// `reorder_curves`: `old_by_new[i]` is the source curve for new index `i`.
pub fn reorder_curves(curves: &mut CurvesGeometry, old_by_new: &[usize]) {
    let pieces: Vec<Piece> = old_by_new.iter()
        .map(|&c| Piece { src_curve: c, cyclic: curves.cyclic[c],
                          ranges: vec![curves.points_by_curve(c)] })
        .collect();
    *curves = copy_data_to_geometry(curves, &pieces);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn geo() -> CurvesGeometry {
        let mut c = CurvesGeometry::new(&[5, 3]);
        c.positions = (0..8).map(|i| [i as f32, 0.0, 0.0]).collect();
        c
    }
    #[test]
    fn duplicate_and_remove() {
        let mut c = geo();
        duplicate_points(&mut c, &[false, true, true, false, false,
                                   false, false, false]);
        assert_eq!(c.curve_sizes(), vec![5, 3, 2]);
        assert_eq!(c.selection.iter().filter(|&&b| b).count(), 2);
        let mut c2 = geo();
        assert!(remove_selection(&mut c2, AttrDomain::Point,
                                 Some(&[true, false, false, false, false,
                                        false, false, false])));
        assert_eq!(c2.curve_sizes(), vec![4, 3]);
        assert!(remove_selection(&mut c2, AttrDomain::Curve, Some(&[true, false])));
        assert_eq!(c2.curve_sizes(), vec![3]);
    }
    #[test]
    fn split_keeps_endpoints() {
        let c = geo();
        let mask = [false, true, true, false, false, false, false, false];
        let out = split_points(&c, &mask);
        // Selected [1,2]; remainder extended: [0..2] and [2..5].
        assert_eq!(out.curve_sizes(), vec![2, 2, 3, 3]);
        let (sep, ret) = separate_points(&c, &mask);
        assert_eq!(sep.curve_sizes(), vec![2]);
        assert_eq!(ret.curve_sizes(), vec![2, 3, 3]);
        assert!(ret.selection.iter().all(|&b| !b));
    }
    #[test]
    fn add_resize_reorder() {
        let mut c = geo();
        add_curves(&mut c, &[2]);
        assert_eq!(c.curve_sizes(), vec![5, 3, 2]);
        resize_curves(&mut c, &[0, 2], &[3, 4]);
        assert_eq!(c.curve_sizes(), vec![3, 3, 4]);
        assert!(c.topology_changed);
        reorder_curves(&mut c, &[2, 0, 1]);
        assert_eq!(c.curve_sizes(), vec![4, 3, 3]);
        let mut c2 = geo();
        duplicate_curves(&mut c2, &[1]);
        assert_eq!(c2.curve_sizes(), vec![5, 3, 3]);
    }
    #[test]
    fn cyclic_merge_loop() {
        let pieces = pieces_from_selection(&[0..1, 4..5], 0..5, 0, true);
        assert_eq!(pieces.len(), 1);
        assert_eq!(pieces[0].ranges, vec![4..5, 0..1]);
    }
}
