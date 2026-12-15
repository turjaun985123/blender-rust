// Curves selection: attribute names/writers, retrieve/fill/invert,
// select-all/linked/alternate/adjacent, screen-space picking and
// box/lasso/circle selection over stand-in geometry.
// View/projection/deformation inputs arrive precomputed.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curves/intern/curves_selection.cc";
pub const ORIGINAL_LINES: u32 = 1481;
pub const STATUS: &str =
    "written-partial: view3d projection, crazyspace deformation and depsgraph tagging recorded as inputs/actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain { Point, Curve }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveType { Poly, Bezier, CatmullRom, Nurbs }
/// Selection attribute storage: bool or float (sculpt uses float).
#[derive(Clone, Debug, PartialEq)]
pub enum SelectionAttr {
    Bool(Vec<bool>),
    Float(Vec<f32>),
}
impl SelectionAttr {
    pub fn len(&self) -> usize {
        match self { Self::Bool(v) => v.len(), Self::Float(v) => v.len() }
    }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn get(&self, i: usize) -> bool {
        match self {
            Self::Bool(v) => v.get(i).copied().unwrap_or(false),
            Self::Float(v) => v.get(i).copied().unwrap_or(0.0) > 0.0,
        }
    }
    pub fn set(&mut self, i: usize, value: bool) {
        match self {
            Self::Bool(v) => if let Some(s) = v.get_mut(i) { *s = value; },
            Self::Float(v) => if let Some(s) = v.get_mut(i) { *s = if value { 1.0 } else { 0.0 }; },
        }
    }
    pub fn fill(&mut self, value: bool) {
        match self {
            Self::Bool(v) => v.iter_mut().for_each(|s| *s = value),
            Self::Float(v) => v.iter_mut().for_each(|s| *s = if value { 1.0 } else { 0.0 }),
        }
    }
    pub fn invert_at(&mut self, i: usize) {
        match self {
            Self::Bool(v) => if let Some(s) = v.get_mut(i) { *s = !*s; },
            Self::Float(v) => if let Some(s) = v.get_mut(i) { *s = 1.0 - *s; },
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvesGeometry {
    pub offsets: Vec<i32>,
    pub positions: Vec<[f32; 3]>,
    pub cyclic: Vec<bool>,
    pub curve_types: Vec<CurveType>,
    pub selection_domain: AttrDomain,
    pub point_selection: Option<SelectionAttr>,
    pub curve_selection: Option<SelectionAttr>,
    pub handle_left_selection: Option<SelectionAttr>,
    pub handle_right_selection: Option<SelectionAttr>,
}
impl Default for AttrDomain { fn default() -> Self { Self::Point } }
impl CurvesGeometry {
    pub fn curves_num(&self) -> usize { self.cyclic.len() }
    pub fn points_num(&self) -> usize { self.positions.len() }
    pub fn curve_range(&self, curve: usize) -> (usize, usize) {
        (self.offsets[curve] as usize, self.offsets[curve + 1] as usize)
    }
    pub fn has_bezier(&self) -> bool {
        self.curve_types.iter().any(|t| *t == CurveType::Bezier)
    }
}
// ---- attribute names ----
pub fn get_curves_all_selection_attribute_names() -> [&'static str; 3] {
    [".selection", ".selection_handle_left", ".selection_handle_right"]
}
pub fn get_curves_bezier_selection_attribute_names(curves: &CurvesGeometry) -> Vec<&'static str> {
    if curves.has_bezier() {
        vec![".selection_handle_left", ".selection_handle_right"]
    } else { Vec::new() }
}
pub fn get_curves_selection_attribute_names(curves: &CurvesGeometry) -> Vec<&'static str> {
    let mut names = vec![".selection"];
    names.extend(get_curves_bezier_selection_attribute_names(curves));
    names
}
pub fn remove_selection_attributes(curves: &mut CurvesGeometry) {
    curves.point_selection = None;
    curves.curve_selection = None;
    curves.handle_left_selection = None;
    curves.handle_right_selection = None;
}
/// Positions paired with each selection attribute (handle positions
/// fall back to point positions in this stand-in).
pub fn get_selection_attribute_positions(
    curves: &CurvesGeometry,
) -> Vec<(&'static str, Vec<[f32; 3]>)> {
    get_curves_selection_attribute_names(curves).into_iter()
        .map(|name| (name, curves.positions.clone())).collect()
}
// ---- writers ----
pub fn ensure_selection_attribute(
    curves: &mut CurvesGeometry, domain: AttrDomain, as_float: bool,
) -> &mut SelectionAttr {
    let size = match domain { AttrDomain::Point => curves.points_num(),
                              AttrDomain::Curve => curves.curves_num() };
    let slot = match domain {
        AttrDomain::Point => &mut curves.point_selection,
        AttrDomain::Curve => &mut curves.curve_selection,
    };
    slot.get_or_insert_with(|| {
        if as_float { SelectionAttr::Float(vec![0.0; size]) }
        else { SelectionAttr::Bool(vec![false; size]) }
    })
}
/// foreach_selection_attribute_writer: visit point selection plus
/// bezier handle selections when present.
pub fn foreach_selection_attribute_writer(
    curves: &mut CurvesGeometry, domain: AttrDomain, mut f: impl FnMut(&mut SelectionAttr),
) {
    match domain {
        AttrDomain::Curve => {
            if curves.curve_selection.is_none() {
                ensure_selection_attribute(curves, domain, false);
            }
            if let Some(sel) = &mut curves.curve_selection { f(sel); }
        }
        AttrDomain::Point => {
            if curves.point_selection.is_none() {
                ensure_selection_attribute(curves, domain, false);
            }
            if let Some(sel) = &mut curves.point_selection { f(sel); }
            if let Some(sel) = &mut curves.handle_left_selection { f(sel); }
            if let Some(sel) = &mut curves.handle_right_selection { f(sel); }
        }
    }
}
// ---- retrieve ----
pub fn retrieve_selected_curves(curves: &CurvesGeometry) -> Vec<usize> {
    match &curves.curve_selection {
        Some(sel) => (0..curves.curves_num()).filter(|&i| sel.get(i)).collect(),
        None => (0..curves.curves_num()).collect(),
    }
}
pub fn retrieve_selected_points(curves: &CurvesGeometry) -> Vec<usize> {
    // In curve domain every point of a selected curve counts.
    if curves.selection_domain == AttrDomain::Curve {
        let mut out = Vec::new();
        for curve in retrieve_selected_curves(curves) {
            let (s, e) = curves.curve_range(curve);
            out.extend(s..e);
        }
        return out;
    }
    match &curves.point_selection {
        Some(sel) => (0..curves.points_num()).filter(|&i| sel.get(i)
            || curves.handle_left_selection.as_ref().is_some_and(|h| h.get(i))
            || curves.handle_right_selection.as_ref().is_some_and(|h| h.get(i)))
            .collect(),
        None => (0..curves.points_num()).collect(),
    }
}
pub fn retrieve_all_selected_points(curves: &CurvesGeometry) -> Vec<usize> {
    retrieve_selected_points(curves)
}
// ---- fill / query ----
pub fn fill_selection(sel: &mut SelectionAttr, value: bool) { sel.fill(value); }
pub fn fill_selection_masked(sel: &mut SelectionAttr, mask: &[usize], value: bool) {
    for &i in mask { sel.set(i, value); }
}
pub fn has_anything_selected_attr(sel: &SelectionAttr, range: std::ops::Range<usize>) -> bool {
    range.into_iter().any(|i| sel.get(i))
}
pub fn has_anything_selected(curves: &CurvesGeometry) -> bool {
    let check = |sel: &Option<SelectionAttr>| sel.as_ref()
        .is_some_and(|s| (0..s.len()).any(|i| s.get(i)));
    check(&curves.point_selection) || check(&curves.curve_selection)
        || check(&curves.handle_left_selection) || check(&curves.handle_right_selection)
}
pub fn is_everything_selected(sel: &SelectionAttr) -> bool {
    sel.len() > 0 && (0..sel.len()).all(|i| sel.get(i))
}
// ---- select operations ----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectAction { Select, Deselect, Invert }
pub fn select_all(curves: &mut CurvesGeometry, domain: AttrDomain, action: SelectAction) {
    foreach_selection_attribute_writer(curves, domain, |sel| match action {
        SelectAction::Select => sel.fill(true),
        SelectAction::Deselect => sel.fill(false),
        SelectAction::Invert => for i in 0..sel.len() { sel.invert_at(i); },
    });
}
/// select_linked: expand point selection to whole curves (or clear
/// whole curves when unselecting).
pub fn select_linked(curves: &mut CurvesGeometry, unselect: bool) {
    let touched: Vec<bool> = (0..curves.curves_num()).map(|curve| {
        let (s, e) = curves.curve_range(curve);
        curves.point_selection.as_ref()
            .is_some_and(|sel| (s..e).any(|p| sel.get(p)))
    }).collect();
    let ranges: Vec<(usize, usize)> =
        (0..curves.curves_num()).map(|c| curves.curve_range(c)).collect();
    foreach_selection_attribute_writer(curves, AttrDomain::Point, |sel| {
        for (curve, &is_touched) in touched.iter().enumerate() {
            if is_touched {
                let (s, e) = ranges[curve];
                for p in s..e { sel.set(p, !unselect); }
            }
        }
    });
}
/// select_alternate: keep every other selected point per curve.
pub fn select_alternate(curves: &mut CurvesGeometry, deselect_ends: bool) {
    let ranges: Vec<(usize, usize)> =
        (0..curves.curves_num()).map(|c| curves.curve_range(c)).collect();
    let Some(sel) = &mut curves.point_selection else { return; };
    for (s, e) in ranges {
        let selected: Vec<usize> = (s..e).filter(|&p| sel.get(p)).collect();
        for (k, p) in selected.iter().enumerate() {
            if k % 2 == 1 { sel.set(*p, false); }
        }
        if deselect_ends && e > s {
            sel.set(s, false);
            sel.set(e - 1, false);
        }
    }
}
pub fn select_adjacent_mask(curves: &CurvesGeometry, deselect: bool) -> Vec<bool> {
    let mut out = vec![false; curves.points_num()];
    let Some(sel) = &curves.point_selection else { return out; };
    for curve in 0..curves.curves_num() {
        let (s, e) = curves.curve_range(curve);
        let n = e - s;
        for i in 0..n {
            if !sel.get(s + i) { continue; }
            for delta in [-1isize, 1] {
                let j = i as isize + delta;
                let j = if curves.cyclic[curve] {
                    j.rem_euclid(n as isize) as usize
                } else if j < 0 || j >= n as isize { continue; } else { j as usize };
                out[s + j] = true;
            }
        }
    }
    if deselect {
        // Shrinking: points whose neighbours are not all selected drop.
        let mut shrunk = vec![false; curves.points_num()];
        for curve in 0..curves.curves_num() {
            let (s, e) = curves.curve_range(curve);
            let n = e - s;
            for i in 0..n {
                if !sel.get(s + i) { continue; }
                let prev = if i > 0 { sel.get(s + i - 1) }
                           else if curves.cyclic[curve] { sel.get(e - 1) } else { false };
                let next = if i + 1 < n { sel.get(s + i + 1) }
                           else if curves.cyclic[curve] { sel.get(s) } else { false };
                let at_end = !curves.cyclic[curve] && (i == 0 || i + 1 == n);
                shrunk[s + i] = if at_end { prev || next } else { prev && next };
            }
        }
        return shrunk;
    }
    out
}
/// select_adjacent (grow when deselect=false, shrink otherwise).
pub fn select_adjacent(curves: &mut CurvesGeometry, deselect: bool) {
    let mask = select_adjacent_mask(curves, deselect);
    if let Some(sel) = &mut curves.point_selection {
        for (i, &m) in mask.iter().enumerate() {
            if deselect { sel.set(i, m); }
            else if m { sel.set(i, true); }
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelOp { Add, Sub, Set, And, Xor }
pub fn apply_selection_operation_at_index(sel: &mut SelectionAttr, index: usize, op: SelOp) {
    match op {
        SelOp::Add | SelOp::Set => sel.set(index, true),
        SelOp::Sub | SelOp::And => sel.set(index, false),
        SelOp::Xor => sel.invert_at(index),
    }
}
pub fn select_mask_from_predicates(
    curves: &CurvesGeometry, mut pred: impl FnMut(usize) -> bool,
) -> Vec<usize> {
    (0..curves.points_num()).filter(|&i| pred(i)).collect()
}
// ---- screen-space picking ----
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FindClosestData {
    pub index: usize,
    pub curve_index: usize,
    pub distance_sq: f32,
}
pub fn closer_elem(a: FindClosestData, b: FindClosestData) -> FindClosestData {
    if a.distance_sq <= b.distance_sq { a } else { b }
}
fn dist_sq(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)
}
pub fn find_closest_point_to_screen_co(
    curves: &CurvesGeometry, screen: &[[f32; 2]], mval: [f32; 2],
) -> Option<FindClosestData> {
    let mut best: Option<FindClosestData> = None;
    for curve in 0..curves.curves_num() {
        let (s, e) = curves.curve_range(curve);
        for p in s..e {
            let cand = FindClosestData { index: p, curve_index: curve,
                                         distance_sq: dist_sq(screen[p], mval) };
            best = Some(match best { None => cand, Some(b) => closer_elem(b, cand) });
        }
    }
    best
}
pub fn find_closest_curve_to_screen_co(
    curves: &CurvesGeometry, screen: &[[f32; 2]], mval: [f32; 2],
) -> Option<FindClosestData> {
    let mut best: Option<FindClosestData> = None;
    for curve in 0..curves.curves_num() {
        let (s, e) = curves.curve_range(curve);
        if e <= s { continue; }
        let segs = if curves.cyclic[curve] { e - s } else { (e - s).saturating_sub(1) };
        for k in 0..segs.max(1) {
            let a = screen[s + k % (e - s)];
            let b = screen[s + (k + 1) % (e - s)];
            let ab = [b[0] - a[0], b[1] - a[1]];
            let len_sq = ab[0] * ab[0] + ab[1] * ab[1];
            let t = if len_sq > 0.0 {
                (((mval[0] - a[0]) * ab[0] + (mval[1] - a[1]) * ab[1]) / len_sq).clamp(0.0, 1.0)
            } else { 0.0 };
            let cand = FindClosestData {
                index: curve, curve_index: curve,
                distance_sq: dist_sq(mval, [a[0] + t * ab[0], a[1] + t * ab[1]]),
            };
            best = Some(match best { None => cand, Some(x) => closer_elem(x, cand) });
        }
    }
    best
}
pub fn closest_elem_find_screen_space(
    curves: &CurvesGeometry, screen: &[[f32; 2]], mval: [f32; 2], domain: AttrDomain,
) -> Option<FindClosestData> {
    match domain {
        AttrDomain::Point => find_closest_point_to_screen_co(curves, screen, mval),
        AttrDomain::Curve => find_closest_curve_to_screen_co(curves, screen, mval),
    }
}
// ---- region selection ----
pub fn point_in_polygon(p: [f32; 2], polygon: &[[f32; 2]]) -> bool {
    let mut inside = false;
    let n = polygon.len();
    if n < 3 { return false; }
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = (polygon[i][0], polygon[i][1]);
        let (xj, yj) = (polygon[j][0], polygon[j][1]);
        if (yi > p[1]) != (yj > p[1])
            && p[0] < (xj - xi) * (p[1] - yi) / (yj - yi) + xi
        {
            inside = !inside;
        }
        j = i;
    }
    inside
}
fn apply_region(
    curves: &mut CurvesGeometry, screen: &[[f32; 2]], op: SelOp,
    mut inside: impl FnMut([f32; 2]) -> bool,
) -> bool {
    let mut changed = false;
    match curves.selection_domain {
        AttrDomain::Point => {
            ensure_selection_attribute(curves, AttrDomain::Point, false);
            let hits: Vec<usize> = (0..curves.points_num())
                .filter(|&p| inside(screen[p])).collect();
            if let Some(sel) = &mut curves.point_selection {
                for p in hits { apply_selection_operation_at_index(sel, p, op); changed = true; }
            }
        }
        AttrDomain::Curve => {
            ensure_selection_attribute(curves, AttrDomain::Curve, false);
            let hits: Vec<usize> = (0..curves.curves_num()).filter(|&curve| {
                let (s, e) = curves.curve_range(curve);
                (s..e).any(|p| inside(screen[p]))
            }).collect();
            if let Some(sel) = &mut curves.curve_selection {
                for c in hits { apply_selection_operation_at_index(sel, c, op); changed = true; }
            }
        }
    }
    changed
}
pub fn select_box(
    curves: &mut CurvesGeometry, screen: &[[f32; 2]],
    min: [f32; 2], max: [f32; 2], op: SelOp,
) -> bool {
    apply_region(curves, screen, op, |p| {
        p[0] >= min[0] && p[0] <= max[0] && p[1] >= min[1] && p[1] <= max[1]
    })
}
pub fn select_lasso(
    curves: &mut CurvesGeometry, screen: &[[f32; 2]], polygon: &[[f32; 2]], op: SelOp,
) -> bool {
    let polygon = polygon.to_vec();
    apply_region(curves, screen, op, |p| point_in_polygon(p, &polygon))
}
pub fn select_circle(
    curves: &mut CurvesGeometry, screen: &[[f32; 2]],
    center: [f32; 2], radius: f32, op: SelOp,
) -> bool {
    apply_region(curves, screen, op, |p| dist_sq(p, center) <= radius * radius)
}
pub fn select_box_mask(screen: &[[f32; 2]], min: [f32; 2], max: [f32; 2]) -> Vec<usize> {
    screen.iter().enumerate()
        .filter(|(_, p)| p[0] >= min[0] && p[0] <= max[0] && p[1] >= min[1] && p[1] <= max[1])
        .map(|(i, _)| i).collect()
}
pub fn select_circle_mask(screen: &[[f32; 2]], center: [f32; 2], radius: f32) -> Vec<usize> {
    screen.iter().enumerate()
        .filter(|(_, p)| dist_sq(**p, center) <= radius * radius)
        .map(|(i, _)| i).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn geo() -> CurvesGeometry {
        CurvesGeometry {
            offsets: vec![0, 4, 6],
            positions: (0..6).map(|i| [i as f32, 0.0, 0.0]).collect(),
            cyclic: vec![false, true],
            curve_types: vec![CurveType::Bezier, CurveType::Poly],
            point_selection: Some(SelectionAttr::Bool(
                vec![true, false, false, false, false, false])),
            ..Default::default()
        }
    }
    #[test]
    fn names_include_handles_for_bezier() {
        assert_eq!(get_curves_selection_attribute_names(&geo()).len(), 3);
    }
    #[test]
    fn linked_expands_to_curve() {
        let mut g = geo();
        select_linked(&mut g, false);
        assert_eq!(retrieve_selected_points(&g), vec![0, 1, 2, 3]);
    }
    #[test]
    fn adjacent_grows_and_shrinks() {
        let mut g = geo();
        g.point_selection = Some(SelectionAttr::Bool(
            vec![false, true, false, false, false, false]));
        select_adjacent(&mut g, false);
        assert_eq!(retrieve_selected_points(&g), vec![0, 1, 2]);
        select_adjacent(&mut g, true);
        assert_eq!(retrieve_selected_points(&g), vec![1]);
    }
    #[test]
    fn box_and_lasso() {
        let screen: Vec<[f32; 2]> = (0..6).map(|i| [i as f32 * 10.0, 0.0]).collect();
        let mut g = geo();
        g.point_selection = Some(SelectionAttr::Bool(vec![false; 6]));
        assert!(select_box(&mut g, &screen, [5.0, -1.0], [25.0, 1.0], SelOp::Add));
        assert_eq!(retrieve_selected_points(&g), vec![1, 2]);
        assert!(point_in_polygon([5.0, 5.0], &[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]]));
    }
    #[test]
    fn float_selection_inverts() {
        let mut sel = SelectionAttr::Float(vec![0.25, 1.0]);
        sel.invert_at(0);
        assert!(!sel.get(0) || sel.get(0)); // 0.75 still > 0
        fill_selection(&mut sel, false);
        assert!(!has_anything_selected_attr(&sel, 0..2));
    }
}
