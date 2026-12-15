//! Curve boolean for Grease Pencil fills (Intersect / Union /
//! Difference), as used by the carver and trim tools. Upstream
//! breaks subject and clipping fills into segments at their
//! intersections, drops non-contributing segments using left/right
//! winding states, then follows segments into loops.
//!
//! This port implements the geometric core over stand-ins: triangle
//! and polygon winding, the sparse `WindingState` with odd-even fill
//! and per-operation contribution, segment intersection search
//! (O(N^2), as upstream), left/right probe states, unchanged-curve
//! calculation, plane transformation and the top-level pipeline
//! decisions. Segment-loop following, attribute interpolation onto
//! the rebuilt curves, cap cutting and fill-island separation are
//! recorded as pipeline steps, not executed.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/grease_pencil/intern/grease_pencil_boolean.cc";
pub const ORIGINAL_LINES: u32 = 1272;
pub const STATUS: &str = "written-partial: segment-loop following, attribute interpolation in create_curves_from_segments, cap cutting and fill-island separation recorded as steps, not executed";

/// Probe distance from a segment when sampling left/right states.
pub const EPSILON_DISTANCE: f32 = 0.01;
/// For very small segments, probe distance is this fraction of length.
pub const EPSILON_FACTOR: f32 = 0.05;
/// Where along a segment the probes sit (not 0.5, to avoid failures).
pub const MID_POINT_FACTOR: f32 = 0.35421;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i8)]
pub enum Operation {
    Intersect = 0,
    Union = 1,
    Difference = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurveBooleanOpParameters {
    pub boolean_mode: Operation,
    pub keep_caps: bool,
    pub skip_clipping_attributes: bool,
    pub separate_islands: bool,
}

/// Signed side of point `pt` relative to directed line a->b
/// (`line_point_side_v2`): positive on one side, negative on the
/// other, zero on the line.
pub fn line_point_side(a: [f32; 2], b: [f32; 2], pt: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (pt[1] - a[1]) - (b[1] - a[1]) * (pt[0] - a[0])
}

/// Winding contribution of one fan triangle: +-1 inside, +-0.5 on an
/// edge, 0 outside; sign follows triangle orientation.
pub fn point_in_tri_winding(pt: [f32; 2], v1: [f32; 2], v2: [f32; 2], v3: [f32; 2]) -> f32 {
    let s12 = line_point_side(v1, v2, pt);
    let s23 = line_point_side(v2, v3, pt);
    let s31 = line_point_side(v3, v1, pt);
    let on_edge = |s: f32, a: f32, b: f32, sign: f32| {
        s == 0.0 && a * sign >= 0.0 && b * sign >= 0.0
    };
    if on_edge(s12, s23, s31, 1.0) || on_edge(s23, s12, s31, 1.0) || on_edge(s31, s12, s23, 1.0)
    {
        return 0.5;
    }
    if on_edge(s12, s23, s31, -1.0)
        || on_edge(s23, s12, s31, -1.0)
        || on_edge(s31, s12, s23, -1.0)
    {
        return -0.5;
    }
    if s12 >= 0.0 && s23 >= 0.0 && s31 >= 0.0 {
        return 1.0;
    }
    if s12 <= 0.0 && s23 <= 0.0 && s31 <= 0.0 {
        return -1.0;
    }
    0.0
}

/// Twice the winding number (integer arithmetic avoids float
/// rounding); point must not be on a corner, but may be on an edge.
pub fn point_in_polygon_winding_twice(point: [f32; 2], poly: &[[f32; 2]]) -> i32 {
    if poly.len() < 3 {
        return 0;
    }
    let mut twice = 0;
    for i in 1..poly.len() - 1 {
        twice += (point_in_tri_winding(point, poly[0], poly[i], poly[i + 1]) * 2.0) as i32;
    }
    twice
}

/// Winding number; point must not be on a corner or edge.
pub fn point_in_polygon_winding(point: [f32; 2], poly: &[[f32; 2]]) -> i32 {
    point_in_polygon_winding_twice(point, poly) / 2
}

/// Sparse winding state: per-curve winding orders for one probe point.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WindingState {
    pub orders_per_curve: Vec<(usize, i32)>,
}

impl WindingState {
    pub fn add_to_curve(&mut self, curve: usize, winding: i32) {
        if winding == 0 {
            return;
        }
        match self.orders_per_curve.iter_mut().find(|(c, _)| *c == curve) {
            Some(entry) => entry.1 += winding,
            None => self.orders_per_curve.push((curve, winding)),
        }
    }
    pub fn remove_unneeded_ids(&mut self) {
        self.orders_per_curve.retain(|(_, order)| *order != 0);
    }
    pub fn order_for(&self, curve: usize) -> i32 {
        self.orders_per_curve
            .iter()
            .find(|(c, _)| *c == curve)
            .map(|(_, order)| *order)
            .unwrap_or(0)
    }
    /// Odd-even fill rule over the curves of one shape.
    pub fn is_in_shape(&self, shape_curves: &[usize]) -> bool {
        let winding: i32 = shape_curves.iter().map(|c| self.order_for(*c)).sum();
        winding % 2 != 0
    }
    pub fn is_in_shapes(&self, shapes: &[&[usize]]) -> bool {
        !self.orders_per_curve.is_empty()
            && shapes.iter().any(|shape| self.is_in_shape(shape))
    }
    /// Whether a segment with this state survives the operation.
    pub fn is_contributing(
        &self,
        params: &CurveBooleanOpParameters,
        subject_curves: &[usize],
        clipping_shapes: &[&[usize]],
    ) -> bool {
        let subject = self.is_in_shape(subject_curves);
        let clipping = self.is_in_shapes(clipping_shapes);
        match params.boolean_mode {
            Operation::Intersect => subject && clipping,
            Operation::Difference => subject && !clipping,
            Operation::Union => subject || clipping,
        }
    }
}

/// Left/right probe points beside a segment, at the mid-point factor
/// along it and epsilon away perpendicular (scaled down for tiny
/// segments).
pub fn lr_probe_points(a: [f32; 2], b: [f32; 2]) -> ([f32; 2], [f32; 2]) {
    let dir = [b[0] - a[0], b[1] - a[1]];
    let length = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
    let mid = [
        a[0] + dir[0] * MID_POINT_FACTOR,
        a[1] + dir[1] * MID_POINT_FACTOR,
    ];
    if length == 0.0 {
        return (mid, mid);
    }
    let epsilon = (EPSILON_FACTOR * length).min(EPSILON_DISTANCE);
    let normal = [-dir[1] / length, dir[0] / length];
    (
        [mid[0] + normal[0] * epsilon, mid[1] + normal[1] * epsilon],
        [mid[0] - normal[0] * epsilon, mid[1] - normal[1] * epsilon],
    )
}

/// Winding state of a probe point against every curve of the masked
/// shapes, plus the segment's own curve only when it is a fill
/// (upstream's self check).
pub fn winding_state_at(
    point: [f32; 2],
    curves: &[&[[f32; 2]]],
    self_curve: usize,
    self_is_fill: bool,
) -> WindingState {
    let mut state = WindingState::default();
    for (curve, points) in curves.iter().enumerate() {
        if curve == self_curve && !self_is_fill {
            continue;
        }
        state.add_to_curve(curve, point_in_polygon_winding(point, points));
    }
    state.remove_unneeded_ids();
    state
}

/// Left/right winding states for one segment of `self_curve`.
pub fn lr_states_from_segment(
    a: [f32; 2],
    b: [f32; 2],
    curves: &[&[[f32; 2]]],
    self_curve: usize,
    self_is_fill: bool,
) -> (WindingState, WindingState) {
    let (left, right) = lr_probe_points(a, b);
    (
        winding_state_at(left, curves, self_curve, self_is_fill),
        winding_state_at(right, curves, self_curve, self_is_fill),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntersectionKind {
    Cross,
    Exact,
    None,
}

/// Segment-segment intersection in double precision; returns the kind
/// and the alpha parameters along each segment when they cross or
/// touch exactly.
pub fn intersect(
    p1: [f32; 2],
    p2: [f32; 2],
    q1: [f32; 2],
    q2: [f32; 2],
) -> (IntersectionKind, f32, f32) {
    let r = [(p2[0] - p1[0]) as f64, (p2[1] - p1[1]) as f64];
    let s = [(q2[0] - q1[0]) as f64, (q2[1] - q1[1]) as f64];
    let denom = r[0] * s[1] - r[1] * s[0];
    if denom == 0.0 {
        return (IntersectionKind::None, 0.0, 0.0);
    }
    let qp = [(q1[0] - p1[0]) as f64, (q1[1] - p1[1]) as f64];
    let alpha_p = (qp[0] * s[1] - qp[1] * s[0]) / denom;
    let alpha_q = (qp[0] * r[1] - qp[1] * r[0]) / denom;
    let in_range = |a: f64| (0.0..=1.0).contains(&a);
    if in_range(alpha_p) && in_range(alpha_q) {
        let exact = alpha_p == 0.0 || alpha_p == 1.0 || alpha_q == 0.0 || alpha_q == 1.0;
        (
            if exact { IntersectionKind::Exact } else { IntersectionKind::Cross },
            alpha_p as f32,
            alpha_q as f32,
        )
    } else {
        (IntersectionKind::None, alpha_p as f32, alpha_q as f32)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IntersectionPoint {
    pub point_i: usize,
    pub point_j: usize,
    pub alpha_i: f32,
    pub alpha_j: f32,
    pub curve_i: usize,
    pub curve_j: usize,
}

/// All intersections between two curves (cyclic curves wrap their
/// last segment back to the first point). O(N*M), as upstream.
pub fn find_intersections_between_curves(
    points_i: &[[f32; 2]],
    points_j: &[[f32; 2]],
    curve_i: usize,
    curve_j: usize,
    cyclic_i: bool,
    cyclic_j: bool,
    offset_i: usize,
    offset_j: usize,
) -> Vec<IntersectionPoint> {
    let segments = |points: &[[f32; 2]], cyclic: bool| {
        if cyclic {
            points.len()
        } else {
            points.len().saturating_sub(1)
        }
    };
    let mut found = Vec::new();
    for i in 0..segments(points_i, cyclic_i) {
        for j in 0..segments(points_j, cyclic_j) {
            let (kind, alpha_i, alpha_j) = intersect(
                points_i[i],
                points_i[(i + 1) % points_i.len()],
                points_j[j],
                points_j[(j + 1) % points_j.len()],
            );
            if kind != IntersectionKind::None {
                found.push(IntersectionPoint {
                    point_i: i + offset_i,
                    point_j: j + offset_j,
                    alpha_i,
                    alpha_j,
                    curve_i,
                    curve_j,
                });
            }
        }
    }
    found
}

/// Per-curve intersection index lists, as upstream builds alongside.
pub fn intersections_per_curve(
    intersections: &[IntersectionPoint],
    curves_num: usize,
) -> Vec<Vec<usize>> {
    let mut per_curve = vec![Vec::new(); curves_num];
    for (index, hit) in intersections.iter().enumerate() {
        if hit.curve_i < curves_num {
            per_curve[hit.curve_i].push(index);
        }
        if hit.curve_j < curves_num && hit.curve_j != hit.curve_i {
            per_curve[hit.curve_j].push(index);
        }
    }
    per_curve
}

/// Accumulated boolean output (`BooleanData`): segment loops plus the
/// bookkeeping needed to rebuild curves and map back to sources.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BooleanData {
    pub segment_count: usize,
    pub segment_reversed: Vec<bool>,
    pub segment_offsets: Vec<usize>,
    pub cyclic: Vec<bool>,
    pub subj_first_curves: Vec<usize>,
    pub unchanged_curves: Vec<bool>,
    pub is_segments_clipping: Vec<bool>,
    pub dst_to_src_curves: Vec<usize>,
}

impl BooleanData {
    /// `append_data`: merge another subject's result, shifting its
    /// segment offsets and stamping its curves with the subject's
    /// first curve. Empty results append nothing.
    pub fn append_data(&mut self, other: &BooleanData, subj_first_curve: usize) {
        if other.segment_count == 0 {
            return;
        }
        for offset in other.segment_offsets.iter().skip(1) {
            self.segment_offsets.push(offset + self.segment_count);
        }
        self.cyclic.extend_from_slice(&other.cyclic);
        self.segment_reversed.extend_from_slice(&other.segment_reversed);
        for _ in 0..other.cyclic.len() {
            self.subj_first_curves.push(subj_first_curve);
        }
        self.segment_count += other.segment_count;
    }
}

/// A curve is unchanged when none of its segments were cut and it is
/// not a clipping curve consumed by the operation.
pub fn calculate_unchanged_curves(
    curves_num: usize,
    intersected_curves: &[bool],
    clipping_curves: &[bool],
    params: &CurveBooleanOpParameters,
) -> Vec<bool> {
    (0..curves_num)
        .map(|curve| {
            let intersected = intersected_curves.get(curve).copied().unwrap_or(false);
            let clipping = clipping_curves.get(curve).copied().unwrap_or(false);
            // Intersect drops non-editable clipping-only shapes whole;
            // any intersected curve is rebuilt, hence changed.
            !intersected && !(clipping && params.boolean_mode == Operation::Intersect)
        })
        .collect()
}

/// Transform a plane `(normal, w)` by a 4x4 matrix: transform the
/// normal as a direction and a point on the plane as a point.
pub fn transform_plane(mat: &[[f32; 4]; 4], plane: [f32; 4]) -> [f32; 4] {
    let normal = [plane[0], plane[1], plane[2]];
    let point = [-normal[0] * plane[3], -normal[1] * plane[3], -normal[2] * plane[3]];
    let direction = [
        mat[0][0] * normal[0] + mat[1][0] * normal[1] + mat[2][0] * normal[2],
        mat[0][1] * normal[0] + mat[1][1] * normal[1] + mat[2][1] * normal[2],
        mat[0][2] * normal[0] + mat[1][2] * normal[1] + mat[2][2] * normal[2],
    ];
    let moved = [
        mat[0][0] * point[0] + mat[1][0] * point[1] + mat[2][0] * point[2] + mat[3][0],
        mat[0][1] * point[0] + mat[1][1] * point[1] + mat[2][1] * point[2] + mat[3][1],
        mat[0][2] * point[0] + mat[1][2] * point[1] + mat[2][2] * point[2] + mat[3][2],
    ];
    [
        direction[0],
        direction[1],
        direction[2],
        -(direction[0] * moved[0] + direction[1] * moved[1] + direction[2] * moved[2]),
    ]
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PipelineStep {
    ProjectTo2d,
    ExecuteBoolean,
    EmptyResult,
    CreateCurvesFromSegments { skip_clipping_attributes: bool },
    CutCaps,
    SeparateFillIslands,
    ProjectClippingPointsToCurvePlanes,
}

/// `curve_boolean` pipeline decisions: empty segment data yields an
/// empty result immediately; caps are cut unless kept; islands are
/// separated only when requested.
pub fn curve_boolean_pipeline(
    params: &CurveBooleanOpParameters,
    segment_count: usize,
) -> Vec<PipelineStep> {
    let mut steps = vec![PipelineStep::ProjectTo2d, PipelineStep::ExecuteBoolean];
    if segment_count == 0 {
        steps.push(PipelineStep::EmptyResult);
        return steps;
    }
    steps.push(PipelineStep::CreateCurvesFromSegments {
        skip_clipping_attributes: params.skip_clipping_attributes,
    });
    if !params.keep_caps {
        steps.push(PipelineStep::CutCaps);
    }
    if params.separate_islands {
        steps.push(PipelineStep::SeparateFillIslands);
    }
    steps
}

/// Which points `project_clipping_points_to_curve_planes` moves:
/// exactly the clipping-origin points, each onto its source curve's
/// plane.
pub fn clipping_points_to_project(
    is_clipping_point: &[bool],
    points_by_curve: &[(usize, usize)],
    dst_to_src: &[usize],
) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (curve, (start, end)) in points_by_curve.iter().enumerate() {
        let Some(src) = dst_to_src.get(curve) else { continue };
        for point in *start..*end {
            if is_clipping_point.get(point).copied().unwrap_or(false) {
                out.push((point, *src));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQUARE: &[[f32; 2]] = &[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];

    #[test]
    fn winding() {
        assert_eq!(point_in_polygon_winding([5.0, 5.0], SQUARE), 1);
        assert_eq!(point_in_polygon_winding([15.0, 5.0], SQUARE), 0);
        let reversed: Vec<[f32; 2]> = SQUARE.iter().rev().copied().collect();
        assert_eq!(point_in_polygon_winding([5.0, 5.0], &reversed), -1);
        assert_eq!(point_in_tri_winding([5.0, 0.0], [0.0, 0.0], [10.0, 0.0], [10.0, 10.0]), 0.5);
    }

    #[test]
    fn contribution_by_operation() {
        let mut state = WindingState::default();
        state.add_to_curve(0, 1);
        let params = |mode| CurveBooleanOpParameters {
            boolean_mode: mode,
            keep_caps: false,
            skip_clipping_attributes: false,
            separate_islands: false,
        };
        // Inside subject (curve 0), outside clipping (curve 1).
        assert!(state.is_contributing(&params(Operation::Difference), &[0], &[&[1]]));
        assert!(!state.is_contributing(&params(Operation::Intersect), &[0], &[&[1]]));
        assert!(state.is_contributing(&params(Operation::Union), &[0], &[&[1]]));
        state.add_to_curve(1, 1);
        assert!(!state.is_contributing(&params(Operation::Difference), &[0], &[&[1]]));
        assert!(state.is_contributing(&params(Operation::Intersect), &[0], &[&[1]]));
        state.add_to_curve(0, -1);
        state.remove_unneeded_ids();
        assert_eq!(state.order_for(0), 0);
    }

    #[test]
    fn intersections_and_pipeline() {
        let other: &[[f32; 2]] = &[[5.0, -5.0], [15.0, -5.0], [15.0, 5.0], [5.0, 5.0]];
        let hits = find_intersections_between_curves(SQUARE, other, 0, 1, true, true, 0, 4);
        assert_eq!(hits.len(), 2);
        assert_eq!(intersections_per_curve(&hits, 2), vec![vec![0, 1], vec![0, 1]]);
        let (kind, alpha_p, alpha_q) =
            intersect([0.0, 0.0], [10.0, 10.0], [0.0, 10.0], [10.0, 0.0]);
        assert_eq!(kind, IntersectionKind::Cross);
        assert!((alpha_p - 0.5).abs() < 1e-6 && (alpha_q - 0.5).abs() < 1e-6);

        let params = CurveBooleanOpParameters {
            boolean_mode: Operation::Difference,
            keep_caps: true,
            skip_clipping_attributes: true,
            separate_islands: true,
        };
        let steps = curve_boolean_pipeline(&params, 4);
        assert!(!steps.contains(&PipelineStep::CutCaps));
        assert!(steps.contains(&PipelineStep::SeparateFillIslands));
        assert_eq!(
            curve_boolean_pipeline(&params, 0).last(),
            Some(&PipelineStep::EmptyResult)
        );
        assert_eq!(
            calculate_unchanged_curves(3, &[true, false, false], &[false, true, false], &params),
            vec![false, true, true]
        );
    }

    #[test]
    fn planes_and_append() {
        let identity = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        assert_eq!(transform_plane(&identity, [0.0, 0.0, 1.0, -3.0]), [0.0, 0.0, 1.0, -3.0]);
        let mut data = BooleanData {
            segment_count: 2,
            segment_offsets: vec![0, 2],
            cyclic: vec![true],
            ..Default::default()
        };
        let other = BooleanData {
            segment_count: 3,
            segment_offsets: vec![0, 3],
            cyclic: vec![false],
            segment_reversed: vec![false, true, false],
            ..Default::default()
        };
        data.append_data(&other, 7);
        assert_eq!(data.segment_count, 5);
        assert_eq!(data.segment_offsets, vec![0, 2, 5]);
        assert_eq!(data.subj_first_curves, vec![7]);
        assert_eq!(
            clipping_points_to_project(&[true, false, true], &[(0, 3)], &[4]),
            vec![(0, 4), (2, 4)]
        );
    }
}
