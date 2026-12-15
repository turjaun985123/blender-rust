//! 2D convex hull (monotone chain) and minimum-area AABB fit
//! (upstream `intern/convexhull_2d.cc`; upstream uses a sorted-stack hull
//! plus an angle-iterator rotating calipers — same results, simpler method).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/convexhull_2d.cc";
pub const ORIGINAL_LINES: u32 = 841;
pub const STATUS: &str = "written";
pub type Float2 = [f32; 2];

fn is_left(p0: Float2, p1: Float2, p2: Float2) -> f32 {
    (p1[0] - p0[0]) * (p2[1] - p0[1]) - (p2[0] - p0[0]) * (p1[1] - p0[1])
}
fn sincos_rotate_cw_x(sincos: Float2, p: Float2) -> f32 { p[0] * sincos[1] + p[1] * sincos[0] }
fn sincos_rotate_cw_y(sincos: Float2, p: Float2) -> f32 { -p[0] * sincos[0] + p[1] * sincos[1] }
/// Canonical form: angle folded into [0, pi/2) by axis symmetry.
fn sincos_canonical(mut sc: Float2) -> Float2 {
    if sc[0] < 0.0 { sc = [-sc[0], -sc[1]]; }
    if sc[1] < 0.0 { sc = [sc[1].abs(), sc[0]]; } // swap axes
    sc
}
/// Hull indices CCW, no repeated endpoint, collinear edge points removed.
pub fn bli_convexhull_2d(points: &[Float2]) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..points.len()).collect();
    idx.sort_by(|&a, &b| points[a][0].total_cmp(&points[b][0])
        .then(points[a][1].total_cmp(&points[b][1])).then(a.cmp(&b)));
    idx.dedup_by(|&mut a, &mut b| points[a] == points[b]);
    if idx.len() <= 1 { return idx; }
    // All-collinear input: hull is the two endpoints.
    let mut hull: Vec<usize> = Vec::with_capacity(idx.len() + 1);
    for &i in &idx {
        while hull.len() >= 2 && is_left(points[hull[hull.len()-2]], points[hull[hull.len()-1]], points[i]) <= 0.0 { hull.pop(); }
        hull.push(i);
    }
    let lower = hull.len();
    for &i in idx.iter().rev().skip(1) {
        while hull.len() > lower && is_left(points[hull[hull.len()-2]], points[hull[hull.len()-1]], points[i]) <= 0.0 { hull.pop(); }
        hull.push(i);
    }
    hull.pop();
    hull
}
fn extent_on_axis(hull_pts: &[Float2], sc: Float2) -> (f32, f32) {
    let (mut mnx, mut mxx, mut mny, mut mxy) = (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY);
    for &p in hull_pts {
        let (x, y) = (sincos_rotate_cw_x(sc, p), sincos_rotate_cw_y(sc, p));
        mnx = mnx.min(x); mxx = mxx.max(x); mny = mny.min(y); mxy = mxy.max(y);
    }
    (mxx - mnx, mxy - mny)
}
/// Brute force over hull-edge directions; optimum rectangle is edge-flush.
fn aabb_fit_hull(hull_pts: &[Float2]) -> Float2 {
    if hull_pts.len() < 2 { return [0.0, 1.0]; }
    let mut best = (f32::INFINITY, [0.0f32, 1.0f32]);
    for w in 0..hull_pts.len() {
        let a = hull_pts[w]; let b = hull_pts[(w + 1) % hull_pts.len()];
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = (d[0]*d[0] + d[1]*d[1]).sqrt();
        if len == 0.0 { continue; }
        let sc = sincos_canonical([d[1] / len, d[0] / len]);
        let (ex, ey) = extent_on_axis(hull_pts, sc);
        if ex * ey < best.0 { best = (ex * ey, sc); }
    }
    best.1
}
pub fn bli_convexhull_aabb_fit_points_2d_as_sincos(points: &[Float2]) -> Float2 {
    let hull: Vec<Float2> = bli_convexhull_2d(points).iter().map(|&i| points[i]).collect();
    aabb_fit_hull(&hull)
}
pub fn bli_convexhull_aabb_fit_points_2d(points: &[Float2]) -> f32 {
    let sc = bli_convexhull_aabb_fit_points_2d_as_sincos(points);
    sc[0].atan2(sc[1])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn hull_cases() {
        let pts = [[0.0,0.0],[2.0,0.0],[2.0,1.0],[0.0,1.0],[1.0,0.5]];
        assert_eq!(bli_convexhull_2d(&pts).len(), 4);
        assert_eq!(bli_convexhull_2d(&[[0.0,0.0],[1.0,1.0],[2.0,2.0]]).len(), 2);
        assert!(bli_convexhull_2d(&[]).is_empty());
    }
    #[test] fn fit_rotated_rect() {
        // 4x1 rectangle rotated 30 degrees: fit angle should recover ~30deg (mod 90).
        let (s, c) = (0.5f32, 0.866_025_4f32);
        let pts: Vec<Float2> = [[-2.0,-0.5],[2.0,-0.5],[2.0,0.5],[-2.0,0.5]]
            .iter().map(|p| [p[0]*c - p[1]*s, p[0]*s + p[1]*c]).collect();
        let ang = bli_convexhull_aabb_fit_points_2d(&pts).to_degrees();
        assert!((ang - 30.0).abs() < 0.1 || (ang - 60.0).abs() < 0.1, "ang={ang}");
    }
}
