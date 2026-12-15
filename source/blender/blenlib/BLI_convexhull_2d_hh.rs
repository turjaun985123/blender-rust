//! 2D convex hull + best-fit AABB angle (upstream `BLI_convexhull_2d.hh`;
//! semantics from `intern/convexhull_2d.cc`).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_convexhull_2d.hh";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";
pub type Float2 = [f32; 2];
fn cross(o: Float2, a: Float2, b: Float2) -> f32 {
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
}
/// Indices of hull points in CCW order (collinear interior points dropped).
pub fn bli_convexhull_2d(points: &[Float2]) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..points.len()).collect();
    idx.sort_by(|&a, &b| points[a][0].total_cmp(&points[b][0])
        .then(points[a][1].total_cmp(&points[b][1])));
    idx.dedup_by(|&mut a, &mut b| points[a] == points[b]);
    if idx.len() <= 1 { return idx; }
    let mut hull: Vec<usize> = Vec::with_capacity(idx.len() + 1);
    for &i in &idx {
        while hull.len() >= 2 && cross(points[hull[hull.len() - 2]], points[hull[hull.len() - 1]], points[i]) <= 0.0 { hull.pop(); }
        hull.push(i);
    }
    let lower = hull.len();
    for &i in idx.iter().rev().skip(1) {
        while hull.len() > lower && cross(points[hull[hull.len() - 2]], points[hull[hull.len() - 1]], points[i]) <= 0.0 { hull.pop(); }
        hull.push(i);
    }
    hull.pop(); // last point repeats the first
    hull
}
/// `(sin, cos)` of the rotation minimizing the AABB area of the points.
/// Tries each hull edge direction (rotating-calipers optimum is flush with an edge).
pub fn bli_convexhull_aabb_fit_points_2d_as_sincos(points: &[Float2]) -> Float2 {
    let hull = bli_convexhull_2d(points);
    if hull.len() < 2 { return [0.0, 1.0]; }
    let mut best = (f32::INFINITY, [0.0f32, 1.0f32]);
    for w in 0..hull.len() {
        let a = points[hull[w]]; let b = points[hull[(w + 1) % hull.len()]];
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if len == 0.0 { continue; }
        let (cos, sin) = (d[0] / len, d[1] / len); // rotate by -angle
        let (mut mn, mut mx) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
        for &i in &hull {
            let p = points[i];
            let r = [p[0] * cos + p[1] * sin, -p[0] * sin + p[1] * cos];
            for k in 0..2 { mn[k] = mn[k].min(r[k]); mx[k] = mx[k].max(r[k]); }
        }
        let area = (mx[0] - mn[0]) * (mx[1] - mn[1]);
        if area < best.0 { best = (area, [sin, cos]); }
    }
    best.1
}
/// Angle (radians) of that best-fit rotation.
pub fn bli_convexhull_aabb_fit_points_2d(points: &[Float2]) -> f32 {
    let sc = bli_convexhull_aabb_fit_points_2d_as_sincos(points);
    sc[0].atan2(sc[1])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn hull_and_fit() {
        let pts = [[0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0],[0.5,0.5],[0.5,0.0]];
        let h = bli_convexhull_2d(&pts);
        assert_eq!(h.len(), 4); assert!(!h.contains(&4) && !h.contains(&5));
        assert!(bli_convexhull_aabb_fit_points_2d(&pts).abs() < 1e-6);
        assert_eq!(bli_convexhull_2d(&[[1.0,2.0]]), vec![0]);
    }
}
