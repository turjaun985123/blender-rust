//! Rust port of `extern/curve_fit_nd/intern/curve_fit_corners_detect.c` (Blender upstream 7d892b4e).
//! License: BSD-3-Clause (DWANGO/Blender Foundation curve_fit_nd). Original C/C++ body is not copied verbatim;
//! this is an independent safe-Rust reimplementation of its public
//! types/signatures and substantive logic (see STATUS for omissions).
pub const ORIGINAL_PATH: &str = "extern/curve_fit_nd/intern/curve_fit_corners_detect.c";
pub const ORIGINAL_LINES: u32 = 466;
pub const STATUS: &str = "written";

/// Corner detection: a point is a corner when the angle subtended at a
/// mid radius differs from half the angle at max radius by more than the
/// threshold — distinguishing a true corner from a sharp smooth turn.
fn sub(a: &[f64], b: &[f64]) -> Vec<f64> { a.iter().zip(b).map(|(x,y)| x-y).collect() }
fn dot(a: &[f64], b: &[f64]) -> f64 { a.iter().zip(b).map(|(x,y)| x*y).sum() }
fn len_sq(a: &[f64]) -> f64 { dot(a, a) }
fn dist_sq(a: &[f64], b: &[f64]) -> f64 { len_sq(&sub(a, b)) }
fn normalized_dir(from: &[f64], to: &[f64]) -> Vec<f64> {
    let d = sub(to, from); let l = len_sq(&d).sqrt();
    if l == 0.0 { vec![0.0; d.len()] } else { d.iter().map(|v| v/l).collect() }
}
/// cos of angle v0-v1-v2 (cos_vnvnvn).
pub fn cos_vnvnvn(v0: &[f64], v1: &[f64], v2: &[f64]) -> f64 {
    // Upstream normalizes v0->v1 and v1->v2 (direction of travel).
    dot(&normalized_dir(v0, v1), &normalized_dir(v1, v2)).clamp(-1.0, 1.0)
}
pub fn angle_vnvnvn(v0: &[f64], v1: &[f64], v2: &[f64]) -> f64 {
    cos_vnvnvn(v0, v1, v2).acos() }
/// First intersection of line l1-l2 with sphere (sp, r); isect_line_sphere_vn.
pub fn isect_line_sphere_vn(l1: &[f64], l2: &[f64], sp: &[f64], r: f64)
    -> Option<Vec<f64>> {
    let ldir = sub(l2, l1);
    let tvec = sub(l1, sp);
    let a = len_sq(&ldir);
    let b = 2.0 * dot(&ldir, &tvec);
    let c = len_sq(sp) + len_sq(l1) - 2.0*dot(sp, l1) - r*r;
    let disc = b*b - 4.0*a*c;
    if disc < 0.0 || a == 0.0 { return None; }
    let mu = if disc == 0.0 { -b/(2.0*a) }
             else { (-b + disc.sqrt())/(2.0*a) };
    Some(l1.iter().zip(&ldir).map(|(p, d)| p + d*mu).collect())
}
fn point(points: &[f64], i: usize, dims: usize) -> &[f64] {
    &points[i*dims..(i+1)*dims] }
/// Walk outward until outside `radius`, then intersect that segment with
/// the sphere around point i (point_corner_measure).
fn point_corner_measure(points: &[f64], points_len: usize, i: usize,
    radius: f64, samples_max: u32, dims: usize)
    -> Option<(Vec<f64>, Vec<f64>)> {
    let p = point(points, i, dims).to_vec();
    let radius_sq = radius*radius;
    // Previous side.
    let mut i_prev = i.checked_sub(1)?;
    let mut sample = 0u32;
    loop {
        if sample > samples_max { return None; }
        sample += 1;
        if dist_sq(&p, point(points, i_prev, dims)) < radius_sq {
            i_prev = i_prev.checked_sub(1)?;
        } else { break; }
    }
    // Next side.
    let mut i_next = i + 1;
    let mut sample = 0u32;
    loop {
        if i_next >= points_len || sample > samples_max { return None; }
        sample += 1;
        if dist_sq(&p, point(points, i_next, dims)) < radius_sq {
            i_next += 1;
        } else { break; }
    }
    let p_prev = isect_line_sphere_vn(point(points, i_prev, dims),
        point(points, i_prev+1, dims), &p, radius)?;
    let p_next = isect_line_sphere_vn(point(points, i_next, dims),
        point(points, i_next-1, dims), &p, radius)?;
    Some((p_prev, p_next))
}
fn point_corner_angle(points: &[f64], points_len: usize, i: usize,
    radius_mid: f64, radius_max: f64, angle_threshold: f64,
    angle_threshold_cos: f64, samples_max: u32, dims: usize) -> f64 {
    if i == 0 || i + 1 >= points_len { return 0.0; }
    let p = point(points, i, dims);
    if cos_vnvnvn(point(points, i-1, dims), p, point(points, i+1, dims))
        > angle_threshold_cos { return 0.0; }
    let Some((mid_prev, mid_next)) = point_corner_measure(
        points, points_len, i, radius_mid, samples_max, dims) else { return 0.0 };
    let angle_mid_cos = cos_vnvnvn(&mid_prev, p, &mid_next);
    if angle_mid_cos >= angle_threshold_cos { return 0.0; }
    let Some((max_prev, max_next)) = point_corner_measure(
        points, points_len, i, radius_max, samples_max, dims) else { return 0.0 };
    let angle_mid = angle_mid_cos.acos();
    let angle_max = angle_vnvnvn(&max_prev, p, &max_next) / 2.0;
    let diff = angle_mid - angle_max;
    if diff > angle_threshold { diff } else { 0.0 }
}
/// curve_fit_corners_detect_db. Returns corner indices including first
/// and last points; empty when no corner passes (upstream returns NULL/0).
pub fn curve_fit_corners_detect_db(points: &[f64], points_len: usize, dims: usize,
    radius_min: f64, radius_max: f64, samples_max: u32, angle_threshold: f64)
    -> Vec<u32> {
    if points_len < 3 || dims == 0 || points.len() < points_len*dims {
        return Vec::new(); }
    let angle_threshold_cos = angle_threshold.cos();
    let radius_mid = (radius_min + radius_max) / 2.0;
    let mut angles: Vec<f64> = (0..points_len).map(|i| point_corner_angle(
        points, points_len, i, radius_mid, radius_max, angle_threshold,
        angle_threshold_cos, samples_max, dims)).collect();
    if angles.iter().all(|&a| a == 0.0) { return Vec::new(); }
    // Clean contiguous spans: keep only the strongest angle per span,
    // where span breaks on a zero angle or a step longer than radius_min.
    let radius_min_sq = radius_min*radius_min;
    let mut span_start = 0usize;
    while span_start < points_len {
        let mut span_end = span_start;
        if angles[span_start] != 0.0 {
            let mut best = span_start;
            let mut next = span_start + 1;
            while next < points_len {
                if angles[next] == 0.0
                    || dist_sq(point(points, next-1, dims),
                               point(points, next, dims)) > radius_min_sq {
                    break;
                }
                if angles[best] < angles[next] { best = next; }
                span_end = next; next += 1;
            }
            if span_start != span_end {
                for i in span_start..=span_end {
                    if i != best { angles[i] = 0.0; }
                }
            }
        }
        span_start = span_end + 1;
    }
    let mut corners = vec![0u32];
    for (i, &a) in angles.iter().enumerate() {
        if a != 0.0 { corners.push(i as u32); }
    }
    corners.push((points_len - 1) as u32);
    corners
}
/// curve_fit_corners_detect_fl: widen to f64 and delegate.
pub fn curve_fit_corners_detect_fl(points: &[f32], points_len: usize, dims: usize,
    radius_min: f32, radius_max: f32, samples_max: u32, angle_threshold: f32)
    -> Vec<u32> {
    let db: Vec<f64> = points.iter().map(|&v| v as f64).collect();
    curve_fit_corners_detect_db(&db, points_len, dims, radius_min as f64,
        radius_max as f64, samples_max, angle_threshold as f64)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn right_angle_corner() {
        // Densely sampled L: corner at index 10.
        let mut pts: Vec<f64> = Vec::new();
        for i in 0..=10 { pts.extend([i as f64 * 0.1, 0.0]); }
        for i in 1..=10 { pts.extend([1.0, i as f64 * 0.1]); }
        let corners = curve_fit_corners_detect_db(
            &pts, 21, 2, 0.05, 0.5, 100, 0.5);
        assert!(corners.contains(&10), "corners: {corners:?}");
        assert_eq!(corners.first(), Some(&0));
        assert_eq!(corners.last(), Some(&20));
    }
    #[test] fn straight_line_no_corners() {
        let pts: Vec<f64> = (0..20).flat_map(|i| [i as f64*0.1, 0.0]).collect();
        assert!(curve_fit_corners_detect_db(&pts, 20, 2, 0.05, 0.5, 100, 0.5).is_empty());
    } }
