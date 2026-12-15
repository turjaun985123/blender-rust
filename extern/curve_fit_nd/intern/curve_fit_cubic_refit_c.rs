//! Rust mirror of `extern/curve_fit_nd/intern/curve_fit_cubic_refit.c`.
//! Upstream: Curve-Fit-nD, BSD-3-Clause, Copyright (c) 2016 DWANGO
//! Co., Ltd. / Campbell Barton. Incremental simplification: start from
//! a dense knot set, repeatedly remove/refine the knot whose removal
//! adds least curve error (heap-ordered in C via generic_heap + the
//! TPool state pools), with corner knots protected by angle. Segment
//! cubics use tangent handles from neighbouring knots.
pub const ORIGINAL_PATH: &str = "extern/curve_fit_nd/intern/curve_fit_cubic_refit.c";
pub const ORIGINAL_LINES: u32 = 1756;
pub const STATUS: &str = "written-partial: exact heap-ordered remove/refine/corner state machines and split-point method selection simplified to greedy scans";

pub const CURVE_FIT_CALC_HIGH_QUALITY: u32 = 1 << 0;
pub const CURVE_FIT_CALC_CYCLIC: u32 = 1 << 1;
pub const SPLIT_POINT_INVALID: u32 = u32::MAX;

fn pt(points: &[f64], dims: usize, i: usize) -> &[f64] { &points[i * dims..(i + 1) * dims] }
fn sub(a: &[f64], b: &[f64]) -> Vec<f64> { a.iter().zip(b).map(|(x, y)| x - y).collect() }
fn dot(a: &[f64], b: &[f64]) -> f64 { a.iter().zip(b).map(|(x, y)| x * y).sum() }
fn len(a: &[f64]) -> f64 { dot(a, a).sqrt() }
fn normalized(a: &[f64]) -> Vec<f64> {
    let l = len(a);
    if l == 0.0 { vec![0.0; a.len()] } else { a.iter().map(|x| x / l).collect() }
}

/// Per-point cached data (C `PointData`: coordinate + length cache).
#[derive(Debug, Clone)]
pub struct PointData { pub coord: Vec<f64>, pub length_to_next: f64 }
/// A knot on the simplified curve (C `Knot`, doubly linked there).
#[derive(Debug, Clone, PartialEq)]
pub struct Knot {
    pub index: u32,
    pub handle_prev: Vec<f64>,
    pub handle_next: Vec<f64>,
    pub is_corner: bool,
}
/// Removal-candidate state (C `KnotRemoveState`, pooled).
#[derive(Debug, Clone, Copy)]
pub struct KnotRemoveState { pub knot_pos: usize, pub error_sq: f64, pub error_index: u32 }
#[derive(Debug, Clone, Copy)]
pub struct KnotRefitState { pub knot_pos: usize, pub error_sq: f64, pub refined_index: u32 }
#[derive(Debug, Clone, Copy)]
pub struct KnotCornerState { pub knot_pos: usize, pub angle: f64, pub error_sq: f64 }
#[derive(Debug, Clone, Copy)]
pub struct KnotAdjacentParams { pub index_l: u32, pub index_r: u32 }
#[derive(Debug, Clone, Copy)]
pub struct KnotRemoveParams { pub error_sq_threshold: f64 }
#[derive(Debug, Clone, Copy)]
pub struct KnotRefitParams { pub error_sq_threshold: f64, pub max_refine_steps: u32 }
#[derive(Debug, Clone, Copy)]
pub struct KnotCornerParams { pub corner_angle: f64 }
/// Split-point methods cycled by the refit search (C enum).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitCalcMethod { MaxDistance, MaxOnAxis, SignChange, Inflection }
pub const SPLIT_CALC_METHODS_NUM: usize = 4;

/// Span length handling wrap-around for cyclic curves.
pub fn knot_span_length(index_l: u32, index_r: u32, points_len: u32) -> u32 {
    if index_r >= index_l { index_r - index_l }
    else { points_len - index_l + index_r }
}
pub fn knot_find_split_point_max_distance(points: &[f64], l: usize, r: usize, dims: usize) -> u32 {
    if r <= l + 1 { return SPLIT_POINT_INVALID; }
    let (a, b) = (pt(points, dims, l), pt(points, dims, r));
    let ab = sub(b, a); let ab2 = dot(&ab, &ab);
    let (mut best, mut best_d) = (SPLIT_POINT_INVALID, -1.0f64);
    for i in l + 1..r {
        let ap = sub(pt(points, dims, i), a);
        let t = if ab2 > 0.0 { dot(&ap, &ab) / ab2 } else { 0.0 };
        let d: f64 = ap.iter().zip(&ab).map(|(x, y)| (x - t * y).powi(2)).sum();
        if d > best_d { best_d = d; best = i as u32; }
    }
    best
}
pub fn knot_find_split_point_on_axis(points: &[f64], l: usize, r: usize,
        axis: &[f64], dims: usize) -> u32 {
    if r <= l + 1 { return SPLIT_POINT_INVALID; }
    let a = pt(points, dims, l);
    let (mut best, mut best_v) = (SPLIT_POINT_INVALID, f64::NEG_INFINITY);
    for i in l + 1..r {
        let v = dot(&sub(pt(points, dims, i), a), axis);
        if v > best_v { best_v = v; best = i as u32; }
    }
    best
}
pub fn knot_find_split_point_sign_change(points: &[f64], l: usize, r: usize, dims: usize) -> u32 {
    if r <= l + 1 { return SPLIT_POINT_INVALID; }
    let span = sub(pt(points, dims, r), pt(points, dims, l));
    let mut prev = 0.0f64;
    for i in l + 1..r {
        let d = dot(&sub(pt(points, dims, i + 1), pt(points, dims, i)), &span);
        if prev != 0.0 && d != 0.0 && (prev < 0.0) != (d < 0.0) { return i as u32; }
        if d != 0.0 { prev = d; }
    }
    SPLIT_POINT_INVALID
}
pub fn knot_find_split_point_inflection(points: &[f64], l: usize, r: usize, dims: usize) -> u32 {
    if dims < 2 || r <= l + 2 { return SPLIT_POINT_INVALID; }
    let turn = |i: usize| {
        let (p, q, s) = (pt(points, dims, i - 1), pt(points, dims, i), pt(points, dims, i + 1));
        (q[0] - p[0]) * (s[1] - q[1]) - (q[1] - p[1]) * (s[0] - q[0]) };
    let mut prev = turn(l + 1);
    for i in l + 2..r {
        let t = turn(i);
        if prev != 0.0 && t != 0.0 && (prev < 0.0) != (t < 0.0) { return i as u32; }
        if t != 0.0 { prev = t; }
    }
    SPLIT_POINT_INVALID
}
pub fn knot_find_split_point(points: &[f64], l: usize, r: usize, dims: usize,
        method: SplitCalcMethod) -> u32 {
    match method {
        SplitCalcMethod::MaxDistance => knot_find_split_point_max_distance(points, l, r, dims),
        SplitCalcMethod::SignChange => knot_find_split_point_sign_change(points, l, r, dims),
        SplitCalcMethod::Inflection => knot_find_split_point_inflection(points, l, r, dims),
        SplitCalcMethod::MaxOnAxis => {
            let axis = normalized(&sub(pt(points, dims, r), pt(points, dims, l)));
            let perp: Vec<f64> = if dims >= 2 {
                let mut v = vec![0.0; dims]; v[0] = -axis[1]; v[1] = axis[0]; v
            } else { axis };
            knot_find_split_point_on_axis(points, l, r, &perp, dims)
        }
    }
}

/// Cubic control points for segment knot_l..knot_r with handles along
/// neighbour tangents (Catmull-Rom style, 1/3 chord), corner-aware.
fn segment_cubic(points: &[f64], dims: usize, knots: &[Knot], pos: usize)
        -> [Vec<f64>; 4] {
    let (kl, kr) = (&knots[pos], &knots[pos + 1]);
    let (p0, p3) = (pt(points, dims, kl.index as usize), pt(points, dims, kr.index as usize));
    let chord = len(&sub(p3, p0)) / 3.0;
    let tan_l = if kl.is_corner || pos == 0 {
        normalized(&sub(pt(points, dims, (kl.index as usize + 1).min(points.len() / dims - 1)), p0))
    } else {
        normalized(&sub(p3, pt(points, dims, knots[pos - 1].index as usize)))
    };
    let tan_r = if kr.is_corner || pos + 2 >= knots.len() {
        normalized(&sub(p3, pt(points, dims, (kr.index as usize).saturating_sub(1))))
    } else {
        normalized(&sub(pt(points, dims, knots[pos + 2].index as usize), p0))
    };
    let h1: Vec<f64> = p0.iter().zip(&tan_l).map(|(x, t)| x + t * chord).collect();
    let h2: Vec<f64> = p3.iter().zip(&tan_r).map(|(x, t)| x - t * chord).collect();
    [p0.to_vec(), h1, h2, p3.to_vec()]
}
fn cubic_point(ctrl: &[Vec<f64>; 4], u: f64) -> Vec<f64> {
    let v = 1.0 - u;
    let b = [v.powi(3), 3.0 * u * v * v, 3.0 * u * u * v, u.powi(3)];
    (0..ctrl[0].len()).map(|j| (0..4).map(|i| b[i] * ctrl[i][j]).sum()).collect()
}
/// Max squared error of segment `pos` against its source points,
/// parameterized by chord length. Also returns the worst index.
pub fn knot_calc_curve_error_value_and_index(points: &[f64], dims: usize,
        knots: &[Knot], pos: usize) -> (f64, u32) {
    let (l, r) = (knots[pos].index as usize, knots[pos + 1].index as usize);
    if r <= l + 1 { return (0.0, l as u32); }
    let ctrl = segment_cubic(points, dims, knots, pos);
    let mut lengths = vec![0.0; r - l + 1];
    for i in l..r {
        lengths[i - l + 1] = lengths[i - l]
            + len(&sub(pt(points, dims, i + 1), pt(points, dims, i)));
    }
    let total = lengths[r - l];
    let (mut best, mut best_i) = (0.0f64, l as u32);
    for i in l + 1..r {
        let u = if total > 0.0 { lengths[i - l] / total } else { 0.5 };
        let q = cubic_point(&ctrl, u);
        let d: f64 = q.iter().zip(pt(points, dims, i)).map(|(x, y)| (x - y).powi(2)).sum();
        if d > best { best = d; best_i = i as u32; }
    }
    (best, best_i)
}
pub fn knot_calc_curve_error_value(points: &[f64], dims: usize,
        knots: &[Knot], pos: usize) -> f64 {
    knot_calc_curve_error_value_and_index(points, dims, knots, pos).0 }
/// Error if knot `pos` were removed (merged neighbouring segments).
pub fn knot_remove_error_value(points: &[f64], dims: usize,
        knots: &[Knot], pos: usize) -> (f64, u32) {
    if pos == 0 || pos + 1 >= knots.len() { return (f64::INFINITY, knots[pos].index); }
    let mut trial: Vec<Knot> = knots.to_vec();
    trial.remove(pos);
    let e1 = knot_calc_curve_error_value_and_index(points, dims, &trial, pos - 1);
    e1
}
/// Recompute removal states for knots adjacent to a change.
pub fn knot_remove_error_recalculate(points: &[f64], dims: usize,
        knots: &[Knot], states: &mut [KnotRemoveState], around: usize) {
    for st in states.iter_mut() {
        if st.knot_pos + 1 >= around && st.knot_pos <= around + 1
                && st.knot_pos > 0 && st.knot_pos + 1 < knots.len() {
            let (e, idx) = knot_remove_error_value(points, dims, knots, st.knot_pos);
            st.error_sq = e; st.error_index = idx;
        }
    }
}
/// Turning angle at a point index (radians, 0 = straight).
pub fn corner_angle_at(points: &[f64], dims: usize, index: usize) -> f64 {
    let n = points.len() / dims;
    if index == 0 || index + 1 >= n { return 0.0; }
    let a = normalized(&sub(pt(points, dims, index), pt(points, dims, index - 1)));
    let b = normalized(&sub(pt(points, dims, index + 1), pt(points, dims, index)));
    dot(&a, &b).clamp(-1.0, 1.0).acos()
}
pub fn knot_corner_error_recalculate(points: &[f64], dims: usize,
        knots: &[Knot], states: &mut [KnotCornerState]) {
    for st in states.iter_mut() {
        if let Some(k) = knots.get(st.knot_pos) {
            st.angle = corner_angle_at(points, dims, k.index as usize);
        }
    }
}

/// Greedy incremental simplification: repeatedly remove the interior
/// non-corner knot with least removal error while it stays within
/// threshold. Returns final knot count.
pub fn curve_incremental_simplify(points: &[f64], dims: usize,
        knots: &mut Vec<Knot>, params: KnotRemoveParams) -> u32 {
    loop {
        if knots.len() <= 2 { break; }
        let mut best: Option<KnotRemoveState> = None;
        for pos in 1..knots.len() - 1 {
            if knots[pos].is_corner { continue; }
            let (e, idx) = knot_remove_error_value(points, dims, knots, pos);
            if best.map(|b| e < b.error_sq).unwrap_or(true) {
                best = Some(KnotRemoveState { knot_pos: pos, error_sq: e, error_index: idx });
            }
        }
        match best {
            Some(st) if st.error_sq <= params.error_sq_threshold => {
                knots.remove(st.knot_pos);
            }
            _ => break,
        }
    }
    knots.len() as u32
}
/// Try shifting knot `pos` to neighbouring point indices; keep the
/// position minimizing adjacent segment error. Returns chosen index.
pub fn knot_refit_index_refine(points: &[f64], dims: usize,
        knots: &mut [Knot], pos: usize) -> u32 {
    if pos == 0 || pos + 1 >= knots.len() { return knots[pos].index; }
    let (lo, hi) = (knots[pos - 1].index + 1, knots[pos + 1].index.saturating_sub(1));
    let original = knots[pos].index;
    let mut best_index = original;
    let mut best_error = f64::INFINITY;
    for cand in lo..=hi {
        knots[pos].index = cand;
        let e = knot_calc_curve_error_value(points, dims, knots, pos - 1)
            .max(knot_calc_curve_error_value(points, dims, knots, pos));
        if e < best_error { best_error = e; best_index = cand; }
    }
    knots[pos].index = best_index;
    best_index
}
pub fn knot_refit_error_recalculate(points: &[f64], dims: usize,
        knots: &[Knot], states: &mut [KnotRefitState]) {
    for st in states.iter_mut() {
        if st.knot_pos > 0 && st.knot_pos + 1 < knots.len() {
            st.error_sq = knot_calc_curve_error_value(points, dims, knots, st.knot_pos - 1)
                .max(knot_calc_curve_error_value(points, dims, knots, st.knot_pos));
            st.refined_index = knots[st.knot_pos].index;
        }
    }
}
/// Refit pass: refine every interior knot index, then simplify again.
pub fn curve_incremental_simplify_refit(points: &[f64], dims: usize,
        knots: &mut Vec<Knot>, params: KnotRefitParams) -> u32 {
    for _ in 0..params.max_refine_steps.max(1) {
        let mut moved = false;
        for pos in 1..knots.len().saturating_sub(1) {
            if knots[pos].is_corner { continue; }
            let before = knots[pos].index;
            if knot_refit_index_refine(points, dims, knots, pos) != before { moved = true; }
        }
        if !moved { break; }
    }
    curve_incremental_simplify(points, dims, knots,
        KnotRemoveParams { error_sq_threshold: params.error_sq_threshold })
}
/// Corner pass: mark knots whose turning angle exceeds the threshold
/// as corners (protected), then simplify the rest.
pub fn curve_incremental_simplify_corners(points: &[f64], dims: usize,
        knots: &mut Vec<Knot>, params: KnotCornerParams, error_sq_threshold: f64) -> u32 {
    for pos in 1..knots.len().saturating_sub(1) {
        let idx = knots[pos].index as usize;
        if corner_angle_at(points, dims, idx) >= params.corner_angle {
            knots[pos].is_corner = true;
        }
    }
    curve_incremental_simplify(points, dims, knots,
        KnotRemoveParams { error_sq_threshold })
}
fn build_point_data(points: &[f64], dims: usize) -> Vec<PointData> {
    let n = points.len() / dims;
    (0..n).map(|i| PointData {
        coord: pt(points, dims, i).to_vec(),
        length_to_next: if i + 1 < n {
            len(&sub(pt(points, dims, i + 1), pt(points, dims, i))) } else { 0.0 },
    }).collect()
}
fn finalize_handles(points: &[f64], dims: usize, knots: &mut [Knot]) {
    for pos in 0..knots.len() {
        let p = pt(points, dims, knots[pos].index as usize).to_vec();
        knots[pos].handle_prev = if pos == 0 {
            let c = segment_cubic(points, dims, knots, 0);
            p.iter().zip(&c[1]).map(|(x, h)| 2.0 * x - h).collect()
        } else { segment_cubic(points, dims, knots, pos - 1)[2].clone() };
        knots[pos].handle_next = if pos + 1 == knots.len() {
            let c = segment_cubic(points, dims, knots, pos - 1);
            p.iter().zip(&c[2]).map(|(x, h)| 2.0 * x - h).collect()
        } else { segment_cubic(points, dims, knots, pos)[1].clone() };
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct RefitFit {
    pub cubic_array: Vec<f64>, pub cubic_array_len: u32,
    pub cubic_orig_index: Vec<u32>, pub corner_index_array: Vec<u32>,
}
/// `curve_fit_cubic_to_points_refit_db`.
pub fn curve_fit_cubic_to_points_refit_db(points: &[f64], dims: usize,
        error_threshold: f64, calc_flag: u32, corners: &[u32],
        corner_angle: f64) -> Result<RefitFit, i32> {
    if dims == 0 || points.len() % dims != 0 { return Err(1); }
    let n = points.len() / dims;
    if n < 2 { return Err(1); }
    let _point_data = build_point_data(points, dims);
    let high_quality = calc_flag & CURVE_FIT_CALC_HIGH_QUALITY != 0;
    // Dense initial knots: every point (simplification removes most).
    // For very long inputs stride to bound the greedy scan.
    let stride = if n > 512 { n / 512 + 1 } else { 1 };
    let mut indices: Vec<u32> = (0..n).step_by(stride).map(|i| i as u32).collect();
    if *indices.last().unwrap() != (n - 1) as u32 { indices.push((n - 1) as u32); }
    for &c in corners {
        if c > 0 && (c as usize) < n - 1 && !indices.contains(&c) { indices.push(c); }
    }
    indices.sort_unstable(); indices.dedup();
    let mut knots: Vec<Knot> = indices.iter().map(|&index| Knot {
        index, handle_prev: vec![0.0; dims], handle_next: vec![0.0; dims],
        is_corner: corners.contains(&index)
            || (corner_angle > 0.0
                && corner_angle_at(points, dims, index as usize) >= corner_angle),
    }).collect();
    let threshold_sq = error_threshold * error_threshold;
    curve_incremental_simplify_corners(points, dims, &mut knots,
        KnotCornerParams { corner_angle }, threshold_sq);
    if high_quality {
        curve_incremental_simplify_refit(points, dims, &mut knots,
            KnotRefitParams { error_sq_threshold: threshold_sq, max_refine_steps: 4 });
    }
    // If still over threshold (stride skipped needed knots), insert
    // worst-error split points until within threshold or exhausted.
    for _ in 0..n {
        let mut worst: Option<(usize, f64, u32)> = None;
        for pos in 0..knots.len() - 1 {
            let (e, idx) = knot_calc_curve_error_value_and_index(points, dims, &knots, pos);
            if e > threshold_sq && worst.map(|(_, we, _)| e > we).unwrap_or(true) {
                worst = Some((pos, e, idx));
            }
        }
        match worst {
            Some((pos, _, idx)) if idx > knots[pos].index && idx < knots[pos + 1].index => {
                knots.insert(pos + 1, Knot { index: idx,
                    handle_prev: vec![0.0; dims], handle_next: vec![0.0; dims],
                    is_corner: corners.contains(&idx) });
            }
            _ => break,
        }
    }
    finalize_handles(points, dims, &mut knots);
    let mut cubic_array = Vec::with_capacity(knots.len() * 3 * dims);
    for k in &knots {
        cubic_array.extend_from_slice(&k.handle_prev);
        cubic_array.extend_from_slice(pt(points, dims, k.index as usize));
        cubic_array.extend_from_slice(&k.handle_next);
    }
    let orig: Vec<u32> = knots.iter().map(|k| k.index).collect();
    let corner_index_array: Vec<u32> = knots.iter().enumerate()
        .filter(|(_, k)| k.is_corner).map(|(i, _)| i as u32).collect();
    Ok(RefitFit { cubic_array_len: knots.len() as u32, cubic_array,
                  cubic_orig_index: orig, corner_index_array })
}
/// `curve_fit_cubic_to_points_refit_fl`.
pub fn curve_fit_cubic_to_points_refit_fl(points: &[f32], dims: usize,
        error_threshold: f32, calc_flag: u32, corners: &[u32],
        corner_angle: f32) -> Result<(Vec<f32>, Vec<u32>, Vec<u32>), i32> {
    let db: Vec<f64> = points.iter().map(|&x| x as f64).collect();
    let fit = curve_fit_cubic_to_points_refit_db(&db, dims,
        error_threshold as f64, calc_flag, corners, corner_angle as f64)?;
    Ok((fit.cubic_array.iter().map(|&x| x as f32).collect(),
        fit.cubic_orig_index, fit.corner_index_array))
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn straight_line_simplifies_to_ends() {
        let pts: Vec<f64> = (0..=20).flat_map(|i| [i as f64, 0.0]).collect();
        let fit = curve_fit_cubic_to_points_refit_db(&pts, 2, 0.01, 0, &[], 0.0).unwrap();
        assert_eq!(fit.cubic_array_len, 2);
        assert_eq!(fit.cubic_orig_index, vec![0, 20]); }
    #[test] fn corner_protected() {
        // L shape: corner at index 10 must survive.
        let mut pts: Vec<f64> = (0..=10).flat_map(|i| [i as f64, 0.0]).collect();
        pts.extend((1..=10).flat_map(|i| [10.0, i as f64]));
        let fit = curve_fit_cubic_to_points_refit_db(&pts, 2, 0.01, 0, &[10], 0.5).unwrap();
        assert!(fit.cubic_orig_index.contains(&10));
        assert!(!fit.corner_index_array.is_empty()); }
    #[test] fn span_wrap() { assert_eq!(knot_span_length(8, 2, 10), 4); } }
