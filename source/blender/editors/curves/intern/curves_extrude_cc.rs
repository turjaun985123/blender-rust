//! `CURVES_OT_extrude`: duplicate selected point intervals in place.
//! The copy-interval construction, offset computation, interval
//! compression and custom-knot span adjustment follow upstream.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curves/intern/curves_extrude.cc";
pub const ORIGINAL_LINES: u32 = 376;
pub const STATUS: &str = "written-partial: generic attribute transfer modeled for point attributes + selection; curve-domain copy is stand-in";

pub type Vec3 = [f32; 3];

#[derive(Clone, Debug, Default)]
pub struct CurvesGeometry {
    pub offsets: Vec<usize>,
    pub positions: Vec<Vec3>,
    /// Extra point-domain attributes, transferred like positions.
    pub point_attributes: Vec<(String, Vec<f32>)>,
    /// Selection attributes (1 for plain, 3 with Bezier handle selection).
    pub selections: Vec<Vec<bool>>,
    pub cyclic: Vec<bool>,
    pub curve_types: Vec<u8>,
    /// Custom NURBS knots per curve (empty = none).
    pub custom_knots: Vec<Vec<f32>>,
    pub nurbs_orders: Vec<usize>,
}
impl CurvesGeometry {
    pub fn new(sizes: &[usize]) -> Self {
        let mut offsets = vec![0];
        for &s in sizes { offsets.push(offsets.last().unwrap() + s); }
        let n = *offsets.last().unwrap();
        Self { offsets, positions: vec![[0.0; 3]; n],
               selections: vec![vec![false; n]],
               cyclic: vec![false; sizes.len()], curve_types: vec![0; sizes.len()],
               custom_knots: vec![Vec::new(); sizes.len()],
               nurbs_orders: vec![4; sizes.len()], ..Default::default() }
    }
    pub fn curves_num(&self) -> usize { self.offsets.len().saturating_sub(1) }
    pub fn points_num(&self) -> usize { *self.offsets.last().unwrap_or(&0) }
    pub fn points_by_curve(&self, c: usize) -> std::ops::Range<usize> {
        self.offsets[c]..self.offsets[c + 1]
    }
}

/// Selected ranges (inclusive ends) within one curve.
pub fn selected_ranges(selection: &[bool], range: std::ops::Range<usize>)
    -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = range.start;
    while i < range.end {
        if selection.get(i).copied().unwrap_or(false) {
            let start = i;
            while i + 1 < range.end && selection.get(i + 1).copied().unwrap_or(false) { i += 1; }
            out.push((start, i));
        }
        i += 1;
    }
    out
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtrusionPlan {
    /// Interval endpoints; interval `i` of a curve copies
    /// `copy_intervals[i] ..= copy_intervals[i + 1]`.
    pub copy_intervals: Vec<usize>,
    pub curves_intervals_offsets: Vec<usize>,
    pub is_first_selected: Vec<bool>,
    pub new_offsets: Vec<usize>,
}

/// `calc_curves_extrusion` + `calc_new_offsets`.
pub fn calc_curves_extrusion(curves: &CurvesGeometry, selection: &[bool]) -> ExtrusionPlan {
    let curves_num = curves.curves_num();
    let selected_total = selection.iter().filter(|&&b| b).count();
    let mut copy_intervals = vec![0usize; selected_total * 2 + curves_num * 2];
    let mut curves_intervals_offsets = vec![0usize; curves_num + 1];
    let mut is_first_selected = vec![false; curves_num];
    let mut current = 0usize;
    for curve in 0..curves_num {
        let points = curves.points_by_curve(curve);
        if points.is_empty() {
            // Degenerate curve: single empty interval.
            copy_intervals[current] = points.start;
            current += 1;
            copy_intervals[current] = points.start;
            current += 1;
            curves_intervals_offsets[curve + 1] = current;
            continue;
        }
        let ranges = selected_ranges(selection, points.clone());
        if ranges.is_empty() {
            is_first_selected[curve] = false;
            copy_intervals[current] = points.start; current += 1;
            copy_intervals[current] = points.end - 1; current += 1;
        } else {
            let first = ranges[0];
            is_first_selected[curve] = first.0 == points.start
                && first.1 == first.0 && points.len() != 1;
            if !is_first_selected[curve] { current += 1; }
            copy_intervals[curves_intervals_offsets[curve]] = points.start;
            for (start, last) in &ranges {
                copy_intervals[current] = *start; current += 1;
                copy_intervals[current] = *last; current += 1;
            }
            let last_i = current - 1;
            if copy_intervals[last_i] != points.end - 1
                || copy_intervals[last_i - 1] != copy_intervals[last_i] {
                copy_intervals[current] = points.end - 1; current += 1;
            }
        }
        curves_intervals_offsets[curve + 1] = current;
    }
    copy_intervals.truncate(current);
    let mut new_offsets = vec![0usize; curves_num + 1];
    for i in 1..=curves_num {
        new_offsets[i] = curves.offsets[i] + curves_intervals_offsets[i] - 2 * i;
    }
    ExtrusionPlan { copy_intervals, curves_intervals_offsets, is_first_selected, new_offsets }
}

/// `compress_intervals`: merge interval endpoints across curve boundaries
/// so attribute transfer needs fewer copy operations.
pub fn compress_intervals(plan: &ExtrusionPlan) -> Vec<usize> {
    let intervals = &plan.copy_intervals;
    let by_curve = &plan.curves_intervals_offsets;
    if by_curve.len() < 2 { return intervals.clone(); }
    let mut dst: Vec<usize> = intervals[..by_curve[1].saturating_sub(1)].to_vec();
    for curve in 1..by_curve.len() - 1 {
        let range = by_curve[curve]..by_curve[curve + 1];
        let width = range.len().saturating_sub(2);
        dst.extend_from_slice(&intervals[range.start + 1..range.start + 1 + width]);
    }
    dst.push(*intervals.last().unwrap_or(&0));
    dst
}

pub fn clamp_to_zero(value: f32) -> f32 {
    if value.abs() < 0.00001 { 0.0 } else { value }
}

/// `extrude_knots` for one curve: duplicated points increase the
/// multiplicity of the knot span on the selected side.
pub fn extrude_knots(src_knots: &[f32], order: usize, duplicated_points: &[usize],
                     first_curve_point: usize, is_first_selected: bool) -> Vec<f32> {
    if src_knots.len() < 2 { return src_knots.to_vec(); }
    let mut span_data: Vec<f32> = Vec::new();
    let mut span_multiplicity: Vec<usize> = Vec::new();
    let mut span = 0usize;
    span_data.push(clamp_to_zero(src_knots[1] - src_knots[0]));
    span_multiplicity.push(1);
    for i in 1..src_knots.len() - 1 {
        let span_value = clamp_to_zero(src_knots[i + 1] - src_knots[i]);
        if (span_data[span] - span_value).abs() >= 0.00001 {
            span += 1;
            span_data.push(span_value);
            span_multiplicity.push(0);
        }
        span_multiplicity[span] += 1;
    }
    let mut increase: Vec<usize> = Vec::new();
    let mut first_span_knot = 0usize;
    let mut span = 0usize;
    for (i, &dup) in duplicated_points.iter().enumerate() {
        let is_selected = (i % 2 == 1) != is_first_selected;
        let point = dup - first_curve_point;
        while span + 1 < span_multiplicity.len()
            && first_span_knot + span_multiplicity[span] <= point {
            first_span_knot += span_multiplicity[span];
            span += 1;
        }
        let mut multiplicity = point - first_span_knot;
        let mut point_span = span;
        let mut side_spans = [point_span, point_span];
        let mut side = 0usize;
        for _ in 0..order {
            multiplicity += 1;
            if multiplicity > span_multiplicity[point_span]
                && point_span + 1 < span_multiplicity.len() {
                point_span += 1;
                multiplicity = 1;
            }
            if span_data[point_span] == 0.0 { continue; }
            side_spans[side] = point_span;
            side = 1;
            side_spans[side] = point_span;
        }
        increase.push(side_spans[usize::from(is_selected)]);
    }
    for s in increase { span_multiplicity[s] += 1; }
    let mut out = vec![src_knots[0]];
    let mut knot_value = src_knots[0];
    for (span, &mult) in span_multiplicity.iter().enumerate() {
        for _ in 0..mult {
            knot_value += span_data[span];
            out.push(knot_value);
        }
    }
    out
}

/// `extrude_curves`: build the new geometry. Selected intervals keep
/// their selection values; unselected intervals are deselected.
pub fn extrude_curves(curves: &CurvesGeometry, selection: &[bool]) -> CurvesGeometry {
    let plan = calc_curves_extrusion(curves, selection);
    let new_points = *plan.new_offsets.last().unwrap_or(&0);
    let mut out = CurvesGeometry {
        offsets: plan.new_offsets.clone(),
        positions: vec![[0.0; 3]; new_points],
        point_attributes: curves.point_attributes.iter()
            .map(|(n, _)| (n.clone(), vec![0.0; new_points])).collect(),
        selections: curves.selections.iter().map(|_| vec![false; new_points]).collect(),
        cyclic: curves.cyclic.clone(),
        curve_types: curves.curve_types.clone(),
        custom_knots: curves.custom_knots.clone(),
        nurbs_orders: curves.nurbs_orders.clone(),
    };
    if out.selections.is_empty() { out.selections.push(vec![false; new_points]); }
    // Selection transfer, per interval.
    for curve in 0..curves.curves_num() {
        let first_index = plan.curves_intervals_offsets[curve];
        let first_value = plan.copy_intervals[first_index];
        let interval_count = plan.curves_intervals_offsets[curve + 1] - first_index;
        for k in 0..interval_count.saturating_sub(1) {
            let i = first_index + k;
            let is_selected = (k % 2 == 1) != plan.is_first_selected[curve];
            let src = plan.copy_intervals[i]..=plan.copy_intervals[i + 1];
            let dst_start = src.start() + plan.new_offsets[curve] - first_value + k;
            if is_selected {
                for (sel_i, src_sel) in curves.selections.iter().enumerate() {
                    for (j, p) in src.clone().enumerate() {
                        if let (Some(&v), Some(slot)) =
                            (src_sel.get(p), out.selections[sel_i].get_mut(dst_start + j)) {
                            *slot = v;
                        }
                    }
                }
            }
        }
        // Custom knots.
        if !curves.custom_knots[curve].is_empty() {
            let dup: Vec<usize> = plan.copy_intervals
                [first_index + 1..plan.curves_intervals_offsets[curve + 1] - 1].to_vec();
            out.custom_knots[curve] = extrude_knots(
                &curves.custom_knots[curve], curves.nurbs_orders[curve],
                &dup, first_value, plan.is_first_selected[curve]);
        }
    }
    // Point attribute transfer via compressed intervals.
    let compact = compress_intervals(&plan);
    for i in 0..compact.len().saturating_sub(1) {
        let src = compact[i]..=compact[i + 1];
        let dst_start = src.start() + i;
        for (j, p) in src.enumerate() {
            if let (Some(&v), Some(slot)) =
                (curves.positions.get(p), out.positions.get_mut(dst_start + j)) {
                *slot = v;
            }
            for (attr_i, (_, values)) in curves.point_attributes.iter().enumerate() {
                if let (Some(&v), Some(slot)) =
                    (values.get(p), out.point_attributes[attr_i].1.get_mut(dst_start + j)) {
                    *slot = v;
                }
            }
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain { Point, Curve }
#[derive(Clone, Debug, PartialEq)]
pub enum ExtrudeAction { TagGeometryRecalc { object: String } }

/// `curves_extrude_exec`: only point-domain selection extrudes; returns
/// whether anything changed (OPERATOR_FINISHED vs CANCELLED).
pub fn curves_extrude_exec(objects: &mut [(String, AttrDomain, CurvesGeometry)])
    -> (bool, Vec<ExtrudeAction>) {
    let mut extruded = false;
    let mut actions = Vec::new();
    for (name, domain, curves) in objects.iter_mut() {
        if *domain != AttrDomain::Point { continue; }
        let selection = curves.selections.first().cloned()
            .unwrap_or_else(|| vec![true; curves.points_num()]);
        if !selection.iter().any(|&b| b) { continue; }
        *curves = extrude_curves(curves, &selection);
        actions.push(ExtrudeAction::TagGeometryRecalc { object: name.clone() });
        extruded = true;
    }
    (extruded, actions)
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub poll: &'static str, pub flags: &'static [&'static str],
}
pub const CURVES_OT_EXTRUDE: OperatorDef = OperatorDef {
    name: "Extrude", idname: "CURVES_OT_extrude",
    description: "Extrude selected control point(s)",
    poll: "editable_curves_in_edit_mode_poll",
    flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
};

#[cfg(test)]
mod tests {
    use super::*;
    fn curves_with(sel: &[bool]) -> CurvesGeometry {
        let mut c = CurvesGeometry::new(&[sel.len()]);
        c.positions = (0..sel.len()).map(|i| [i as f32, 0.0, 0.0]).collect();
        c.selections = vec![sel.to_vec()];
        c
    }
    #[test]
    fn extrude_end_point_duplicates_it() {
        let c = curves_with(&[false, false, false, false, true]);
        let out = extrude_curves(&c, &c.selections[0].clone());
        assert_eq!(out.offsets, vec![0, 6]);
        assert_eq!(out.positions[5], [4.0, 0.0, 0.0]);
        assert_eq!(out.selections[0], vec![false, false, false, false, false, true]);
    }
    #[test]
    fn extrude_first_point() {
        let c = curves_with(&[true, false, false]);
        let out = extrude_curves(&c, &c.selections[0].clone());
        assert_eq!(out.offsets, vec![0, 4]);
        assert_eq!(out.selections[0], vec![true, false, false, false]);
    }
    #[test]
    fn extrude_middle_interval() {
        let c = curves_with(&[false, true, true, false]);
        let out = extrude_curves(&c, &c.selections[0].clone());
        // [0,1] [1,2] [2,3] inclusive copies -> 2+2+2 points.
        assert_eq!(out.offsets, vec![0, 6]);
        let xs: Vec<f32> = out.positions.iter().map(|p| p[0]).collect();
        assert_eq!(xs, vec![0.0, 1.0, 1.0, 2.0, 2.0, 3.0]);
        assert_eq!(out.selections[0], vec![false, false, true, true, false, false]);
    }
    #[test]
    fn no_selection_no_change() {
        let c = curves_with(&[false, false]);
        let out = extrude_curves(&c, &c.selections[0].clone());
        assert_eq!(out.offsets, vec![0, 2]);
    }
}
