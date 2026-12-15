//! Curves editor tests: duplicate_points / split_points semantics.
//! Helpers create_curves/validate_positions mirror the gtest fixture;
//! the algorithms under test are implemented over a stand-in geometry
//! (selected runs, cyclic wrap merging, extended remainder arcs).
pub const ORIGINAL_PATH: &str = "source/blender/editors/curves/tests/curves_edit_test.cc";
pub const ORIGINAL_LINES: u32 = 355;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvesGeometry {
    pub offsets: Vec<i32>,
    pub positions: Vec<[f32; 3]>,
    pub cyclic: Vec<bool>,
    pub nurbs_orders: Vec<i8>,
}
impl CurvesGeometry {
    pub fn curves_num(&self) -> usize { self.cyclic.len() }
    pub fn points_num(&self) -> usize { self.positions.len() }
    pub fn curve_range(&self, c: usize) -> (usize, usize) {
        (self.offsets[c] as usize, self.offsets[c + 1] as usize)
    }
    pub fn curve_positions(&self, c: usize) -> &[[f32; 3]] {
        let (s, e) = self.curve_range(c);
        &self.positions[s..e]
    }
}
pub fn create_curves(
    all_positions: &[Vec<[f32; 3]>], order: i8, is_cyclic: &[usize],
) -> CurvesGeometry {
    let mut geo = CurvesGeometry { offsets: vec![0], ..Default::default() };
    for (curve, positions) in all_positions.iter().enumerate() {
        geo.positions.extend_from_slice(positions);
        geo.offsets.push(geo.positions.len() as i32);
        geo.cyclic.push(is_cyclic.contains(&curve));
        geo.nurbs_orders.push(order);
    }
    geo
}
pub fn validate_positions(
    expected: &[Vec<[f32; 3]>], curves: &CurvesGeometry,
) -> bool {
    expected.len() == curves.curves_num()
        && expected.iter().enumerate()
            .all(|(c, exp)| curves.curve_positions(c) == exp.as_slice())
}
fn build(src: &CurvesGeometry, curves: &[(Vec<usize>, bool, usize)]) -> CurvesGeometry {
    let mut out = CurvesGeometry { offsets: vec![0], ..Default::default() };
    for (indices, cyclic, src_curve) in curves {
        for &i in indices { out.positions.push(src.positions[i]); }
        out.offsets.push(out.positions.len() as i32);
        out.cyclic.push(*cyclic);
        out.nurbs_orders.push(src.nurbs_orders.get(*src_curve).copied().unwrap_or(4));
    }
    out
}
/// Maximal runs of `want` points in a curve, as point-index lists.
/// Cyclic curves merge a run touching both ends (tail first).
fn runs(
    src: &CurvesGeometry, curve: usize, mask: &[usize], want_selected: bool,
) -> Vec<Vec<usize>> {
    let (s, e) = src.curve_range(curve);
    let selected = |p: usize| mask.contains(&p) == want_selected;
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut run: Vec<usize> = Vec::new();
    for p in s..e {
        if selected(p) { run.push(p); }
        else if !run.is_empty() { out.push(std::mem::take(&mut run)); }
    }
    if !run.is_empty() { out.push(run); }
    if src.cyclic[curve] && out.len() > 1 {
        let first_touches = out.first().is_some_and(|r| r.first() == Some(&s));
        let last_touches = out.last().is_some_and(|r| r.last() == Some(&(e - 1)));
        if first_touches && last_touches {
            let first = out.remove(0);
            out.last_mut().unwrap().extend(first);
        }
    }
    out
}
/// duplicate_points: append selected runs as new curves.
pub fn duplicate_points(curves: &mut CurvesGeometry, mask: &[usize]) {
    if curves.points_num() == 0 { return; }
    let src = curves.clone();
    let mut all: Vec<(Vec<usize>, bool, usize)> = (0..src.curves_num()).map(|c| {
        let (s, e) = src.curve_range(c);
        ((s..e).collect(), src.cyclic[c], c)
    }).collect();
    for c in 0..src.curves_num() {
        for run in runs(&src, c, mask, true) {
            // A run covering a whole cyclic curve stays cyclic.
            let (s, e) = src.curve_range(c);
            let cyclic = src.cyclic[c] && run.len() == e - s;
            all.push((run, cyclic, c));
        }
    }
    *curves = build(&src, &all);
}
/// split_points: per curve, selected runs become new curves, then
/// the unselected remainder (extended by one point on each side,
/// merged where extensions meet) becomes the remaining curve(s).
/// Curves without selection pass through unchanged.
pub fn split_points(curves: &CurvesGeometry, mask: &[usize]) -> CurvesGeometry {
    let mut all: Vec<(Vec<usize>, bool, usize)> = Vec::new();
    for c in 0..curves.curves_num() {
        let (s, e) = curves.curve_range(c);
        if !(s..e).any(|p| mask.contains(&p)) {
            all.push(((s..e).collect(), curves.cyclic[c], c));
            continue;
        }
        for run in runs(curves, c, mask, true) {
            all.push((run, false, c));
        }
        // Remainder: unselected points plus one neighbour each side.
        let n = e - s;
        let mut keep = vec![false; n];
        for i in 0..n {
            if !mask.contains(&(s + i)) {
                keep[i] = true;
                if i > 0 { keep[i - 1] = true; }
                else if curves.cyclic[c] && n > 1 { keep[n - 1] = true; }
                if i + 1 < n { keep[i + 1] = true; }
                else if curves.cyclic[c] && n > 1 { keep[0] = true; }
            }
        }
        // Maximal kept arcs; cyclic wrap arc starts at its tail.
        let mut arcs: Vec<Vec<usize>> = Vec::new();
        let mut arc: Vec<usize> = Vec::new();
        for i in 0..n {
            if keep[i] { arc.push(s + i); }
            else if !arc.is_empty() { arcs.push(std::mem::take(&mut arc)); }
        }
        if !arc.is_empty() { arcs.push(arc); }
        if curves.cyclic[c] && arcs.len() > 1
            && arcs.first().is_some_and(|a| a.first() == Some(&s))
            && arcs.last().is_some_and(|a| a.last() == Some(&(e - 1)))
        {
            let first = arcs.remove(0);
            arcs.last_mut().unwrap().extend(first);
        }
        for arc in arcs {
            all.push((arc, false, c));
        }
    }
    build(curves, &all)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn p(x: f32, y: f32) -> [f32; 3] { [x, y, 0.0] }
    fn four() -> Vec<[f32; 3]> { vec![p(-1.5, 0.0), p(-1.0, 1.0), p(1.0, 1.0), p(1.5, 0.0)] }
    fn three_curves() -> Vec<Vec<[f32; 3]>> {
        vec![four(), vec![p(0.0, 0.0)],
             vec![p(-1.5, 0.0), p(-1.0, 1.0), p(1.0, 1.0), p(1.5, 0.0), p(1.0, -1.0)]]
    }
    fn cyclic_curves() -> Vec<Vec<[f32; 3]>> {
        vec![four(), vec![p(0.0, 0.0)],
             vec![p(1.0, 1.0), p(1.0, -1.0), p(-1.0, -1.0), p(-1.0, 1.0)],
             vec![p(-1.5, 0.0), p(-1.0, 1.0), p(1.0, 1.0), p(1.5, 0.0), p(1.0, -1.0)]]
    }
    fn octagon() -> Vec<Vec<[f32; 3]>> {
        vec![vec![p(0.0, -1.0), p(-1.0, -1.0), p(-1.0, 0.0), p(-1.0, 1.0),
                  p(0.0, 1.0), p(1.0, 1.0), p(1.0, 0.0), p(1.0, -1.0)]]
    }
    #[test]
    fn duplicate_points_two_single() {
        let expected = four();
        let mut curves = create_curves(&[expected.clone()], 4, &[]);
        duplicate_points(&mut curves, &[1, 2]);
        assert_eq!(curves.curves_num(), 2);
        assert_eq!(curves.positions[4], expected[1]);
        assert_eq!(curves.positions[5], expected[2]);
    }
    #[test]
    fn duplicate_points_four_three() {
        let expected = three_curves();
        let mut curves = create_curves(&expected, 4, &[]);
        duplicate_points(&mut curves, &[0, 1, 4, 9]);
        assert_eq!(curves.curves_num(), expected.len() + 3);
        assert_eq!(curves.positions[10], expected[0][0]);
        assert_eq!(curves.positions[11], expected[0][1]);
        assert_eq!(curves.positions[12], expected[1][0]);
        assert_eq!(curves.positions[13], expected[2][4]);
    }
    #[test]
    fn duplicate_points_two_cyclic() {
        let expected = cyclic_curves();
        let mut curves = create_curves(&expected, 4, &[2]);
        duplicate_points(&mut curves, &[5, 8]);
        assert_eq!(curves.curves_num(), expected.len() + 1);
        assert_eq!(curves.positions[14], expected[2][3]);
        assert_eq!(curves.positions[15], expected[2][0]);
    }
    #[test]
    fn split_points_two_single() {
        let curves = create_curves(&[four()], 4, &[]);
        let new = split_points(&curves, &[1, 2]);
        let expected = vec![
            vec![p(-1.0, 1.0), p(1.0, 1.0)],
            vec![p(-1.5, 0.0), p(-1.0, 1.0)],
            vec![p(1.0, 1.0), p(1.5, 0.0)],
        ];
        assert!(validate_positions(&expected, &new));
    }
    #[test]
    fn split_points_four_three() {
        let curves = create_curves(&three_curves(), 4, &[]);
        let new = split_points(&curves, &[0, 1, 4, 9]);
        let expected = vec![
            vec![p(-1.5, 0.0), p(-1.0, 1.0)],
            vec![p(-1.0, 1.0), p(1.0, 1.0), p(1.5, 0.0)],
            vec![p(0.0, 0.0)],
            vec![p(1.0, -1.0)],
            three_curves()[2].clone(),
        ];
        assert!(validate_positions(&expected, &new));
    }
    #[test]
    fn split_points_two_cyclic() {
        let curves = create_curves(&cyclic_curves(), 4, &[2]);
        let new = split_points(&curves, &[5, 8]);
        assert_eq!(new.curves_num(), 5);
        assert_eq!(new.curve_positions(2), &[p(-1.0, 1.0), p(1.0, 1.0)]);
        assert_eq!(new.curve_positions(3), cyclic_curves()[2].as_slice());
        assert!(new.cyclic.iter().all(|c| !c));
    }
    #[test]
    fn split_points_two_touch_cyclic() {
        let curves = create_curves(&cyclic_curves(), 4, &[2]);
        let new = split_points(&curves, &[5, 6]);
        assert_eq!(new.curves_num(), 5);
        assert_eq!(new.curve_positions(2), &[p(1.0, 1.0), p(1.0, -1.0)]);
        assert_eq!(new.curve_positions(3),
                   &[p(1.0, -1.0), p(-1.0, -1.0), p(-1.0, 1.0), p(1.0, 1.0)]);
    }
    #[test]
    fn split_every_second_cyclic() {
        let curves = create_curves(&octagon(), 4, &[0]);
        let new = split_points(&curves, &[0, 2, 4, 6]);
        assert_eq!(new.curves_num(), 5);
        assert_eq!(new.curve_positions(0), &[p(0.0, -1.0)]);
        assert_eq!(new.curve_positions(4), octagon()[0].as_slice());
    }
    #[test]
    fn split_all_selected_but_first_cyclic() {
        let curves = create_curves(&octagon(), 4, &[0]);
        let new = split_points(&curves, &[1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(new.curves_num(), 2);
        assert_eq!(new.curve_positions(1), &[p(1.0, -1.0), p(0.0, -1.0), p(-1.0, -1.0)]);
        assert!(!new.cyclic[0] && !new.cyclic[1]);
    }
    #[test]
    fn split_two_on_seam_and_extra_cyclic() {
        let curves = create_curves(&octagon(), 4, &[0]);
        let new = split_points(&curves, &[0, 3, 4, 7]);
        let expected = vec![
            vec![p(-1.0, 1.0), p(0.0, 1.0)],
            vec![p(1.0, -1.0), p(0.0, -1.0)],
            vec![p(0.0, -1.0), p(-1.0, -1.0), p(-1.0, 0.0), p(-1.0, 1.0)],
            vec![p(0.0, 1.0), p(1.0, 1.0), p(1.0, 0.0), p(1.0, -1.0)],
        ];
        assert!(validate_positions(&expected, &new));
        assert!(new.cyclic.iter().all(|c| !c));
    }
}
