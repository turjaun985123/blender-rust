//! Rust mirror of `extern/curve_fit_nd/intern/curve_fit_intern.h`.
//! Upstream: Curve-Fit-nD, BSD-3-Clause, Copyright (c) 2016 Campbell
//! Barton. Shared declarations between curve_fit_cubic.c and
//! curve_fit_cubic_refit.c: split-point search over a flat point array
//! (`points_len` points of `dims` doubles). Reference implementations
//! of the four declared searches are included so the header is usable
//! standalone; `SPLIT_POINT_INVALID` replaces C's `(uint)-1`.
pub const ORIGINAL_PATH: &str = "extern/curve_fit_nd/intern/curve_fit_intern.h";
pub const ORIGINAL_LINES: u32 = 69;
pub const STATUS: &str = "written";
pub type Uint = u32;
pub const SPLIT_POINT_INVALID: Uint = u32::MAX;

fn pt(points: &[f64], dims: usize, i: usize) -> &[f64] {
    &points[i * dims..(i + 1) * dims] }
fn valid(points: &[f64], dims: usize, l: usize, r: usize) -> bool {
    dims > 0 && l < r && (r + 1) * dims <= points.len() && r - l >= 2 }

/// First interior index where direction to the next point reverses
/// sign relative to the span direction (dot product changes sign).
pub fn split_point_find_sign_change(points: &[f64], index_l: usize,
        index_r: usize, dims: usize) -> Uint {
    if !valid(points, dims, index_l, index_r) { return SPLIT_POINT_INVALID; }
    let (a, b) = (pt(points, dims, index_l), pt(points, dims, index_r));
    let span: Vec<f64> = a.iter().zip(b).map(|(x, y)| y - x).collect();
    let mut prev = 0.0f64;
    for i in index_l + 1..index_r {
        let (p, q) = (pt(points, dims, i), pt(points, dims, i + 1));
        let d: f64 = p.iter().zip(q).zip(&span).map(|((x, y), s)| (y - x) * s).sum();
        if prev != 0.0 && ((prev < 0.0) != (d < 0.0)) { return i as Uint; }
        if d != 0.0 { prev = d; }
    }
    SPLIT_POINT_INVALID
}
/// Interior index farthest (perpendicular) from segment l..r.
pub fn split_point_find_max_distance(points: &[f64], index_l: usize,
        index_r: usize, dims: usize) -> Uint {
    if !valid(points, dims, index_l, index_r) { return SPLIT_POINT_INVALID; }
    let (a, b) = (pt(points, dims, index_l), pt(points, dims, index_r));
    let ab: Vec<f64> = a.iter().zip(b).map(|(x, y)| y - x).collect();
    let ab_len2: f64 = ab.iter().map(|x| x * x).sum();
    let (mut best, mut best_d) = (SPLIT_POINT_INVALID, -1.0f64);
    for i in index_l + 1..index_r {
        let p = pt(points, dims, i);
        let ap: Vec<f64> = a.iter().zip(p).map(|(x, y)| y - x).collect();
        let t = if ab_len2 > 0.0 {
            ap.iter().zip(&ab).map(|(x, y)| x * y).sum::<f64>() / ab_len2
        } else { 0.0 };
        let d: f64 = ap.iter().zip(&ab).map(|(x, y)| (x - t * y).powi(2)).sum();
        if d > best_d { best_d = d; best = i as Uint; }
    }
    best
}
/// Interior index maximizing projection onto `axis` relative to chord.
pub fn split_point_find_max_on_axis(points: &[f64], index_l: usize,
        index_r: usize, axis: &[f64], dims: usize) -> Uint {
    if !valid(points, dims, index_l, index_r) || axis.len() < dims {
        return SPLIT_POINT_INVALID; }
    let a = pt(points, dims, index_l);
    let (mut best, mut best_v) = (SPLIT_POINT_INVALID, f64::NEG_INFINITY);
    for i in index_l + 1..index_r {
        let p = pt(points, dims, i);
        let v: f64 = p.iter().zip(a).zip(axis).map(|((x, y), s)| (x - y) * s).sum();
        if v > best_v { best_v = v; best = i as Uint; }
    }
    best
}
/// Interior index where curvature sign (cross/dot turn) flips.
pub fn split_point_find_inflection(points: &[f64], index_l: usize,
        index_r: usize, dims: usize) -> Uint {
    if !valid(points, dims, index_l, index_r) || index_r - index_l < 3 {
        return SPLIT_POINT_INVALID; }
    let turn = |i: usize| -> f64 {
        let (p, q, r) = (pt(points, dims, i - 1), pt(points, dims, i), pt(points, dims, i + 1));
        // Signed turn via first two dims (or dot-based fallback in 1D).
        if dims >= 2 {
            (q[0] - p[0]) * (r[1] - q[1]) - (q[1] - p[1]) * (r[0] - q[0])
        } else { (q[0] - p[0]) * (r[0] - q[0]) }
    };
    let mut prev = turn(index_l + 1);
    for i in index_l + 2..index_r {
        let t = turn(i);
        if prev != 0.0 && t != 0.0 && ((prev < 0.0) != (t < 0.0)) { return i as Uint; }
        if t != 0.0 { prev = t; }
    }
    SPLIT_POINT_INVALID
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn searches() {
        // Arch: middle point farthest from chord.
        let pts = [0.0,0.0, 1.0,1.0, 2.0,0.0];
        assert_eq!(split_point_find_max_distance(&pts, 0, 2, 2), 1);
        assert_eq!(split_point_find_max_on_axis(&pts, 0, 2, &[0.0,1.0], 2), 1);
        assert_eq!(split_point_find_max_distance(&pts, 0, 1, 2), SPLIT_POINT_INVALID); } }
