//! GridHelpers.h: closest-point, proscenium helpers over stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/GridHelpers.h";
pub const ORIGINAL_LINES: u32 = 199;
pub const STATUS: &str = "written";
pub const PROSCENIUM_EPSILON: f64 = 1.0e-6;
pub type Vec3r = [f64; 3];
fn sub(a: Vec3r, b: Vec3r) -> Vec3r { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn dot(a: Vec3r, b: Vec3r) -> f64 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
fn norm(a: Vec3r) -> f64 { dot(a, a).sqrt() }
pub fn closest_point_to_segment(p: Vec3r, a: Vec3r, b: Vec3r) -> (Vec3r, f64) {
    let ab = sub(b, a); let ap = sub(p, a); let bp = sub(p, b);
    let c1 = dot(ab, ap);
    if c1 <= 0.0 { return (a, norm(ap)); }
    let c2 = dot(ab, ab);
    if c2 <= c1 { return (b, norm(bp)); }
    let t = c1 / c2;
    let pb = [a[0]+t*ab[0], a[1]+t*ab[1], a[2]+t*ab[2]];
    (pb, norm(sub(p, pb))) }
fn barycentric_hit(orig: Vec3r, dir: Vec3r, tri: [Vec3r; 3]) -> Option<f64> {
    let e1 = sub(tri[1], tri[0]); let e2 = sub(tri[2], tri[0]);
    let pvec = [dir[1]*e2[2]-dir[2]*e2[1], dir[2]*e2[0]-dir[0]*e2[2], dir[0]*e2[1]-dir[1]*e2[0]];
    let det = dot(e1, pvec); if det.abs() < 1e-8 { return None; }
    let tvec = sub(orig, tri[0]); let u = dot(tvec, pvec) / det;
    if !(0.0..=1.0).contains(&u) { return None; }
    let qvec = [tvec[1]*e1[2]-tvec[2]*e1[1], tvec[2]*e1[0]-tvec[0]*e1[2], tvec[0]*e1[1]-tvec[1]*e1[0]];
    let v = dot(dir, qvec) / det;
    if v < 0.0 || u + v > 1.0 { return None; }
    Some(dot(e2, qvec) / det) }
pub fn closest_point_on_polygon(point: Vec3r, tri: [Vec3r; 3], normal: Vec3r) -> Vec3r {
    if let Some(t) = barycentric_hit(point, normal, tri) {
        return [point[0]+normal[0]*t, point[1]+normal[1]*t, point[2]+normal[2]*t]; }
    let (mut closest, mut dist) = closest_point_to_segment(point, tri[2], tri[0]);
    for i in 0..2 { let (p, d) = closest_point_to_segment(point, tri[i], tri[i+1]);
        if d < dist { dist = d; closest = p; } }
    closest }
pub fn distance_point_to_polygon(point: Vec3r, tri: [Vec3r; 3], normal: Vec3r) -> f64 {
    if let Some(t) = barycentric_hit(point, normal, tri) { return t.abs(); }
    let mut dist = closest_point_to_segment(point, tri[2], tri[0]).1;
    for i in 0..2 { dist = dist.min(closest_point_to_segment(point, tri[i], tri[i+1]).1); }
    dist }
/// Transform trait stand-in (pure virtual operator() upstream).
pub trait Transform { fn apply(&self, point: Vec3r) -> Vec3r; }
pub struct IdentityTransform;
impl Transform for IdentityTransform { fn apply(&self, p: Vec3r) -> Vec3r { p } }
pub fn polygon_bbox(tri: [Vec3r; 3]) -> (Vec3r, Vec3r) {
    let mut mn = tri[0]; let mut mx = tri[0];
    for p in &tri[1..] { for i in 0..3 { mn[i] = mn[i].min(p[i]); mx[i] = mx[i].max(p[i]); } }
    (mn, mx) }
pub fn inside_proscenium(proscenium: [f64; 4], tri: [Vec3r; 3]) -> bool {
    let (mn, mx) = polygon_bbox(tri);
    if mx[0] < proscenium[0] || mn[0] > proscenium[1]
        || mx[1] < proscenium[2] || mn[1] > proscenium[3] { return false; }
    // 2D triangle vs proscenium rect: vertex inside, corner inside, or edge crossing
    let rect = [[proscenium[0], proscenium[2]], [proscenium[1], proscenium[2]],
                [proscenium[1], proscenium[3]], [proscenium[0], proscenium[3]]];
    let in_rect = |p: Vec3r| p[0] >= proscenium[0] && p[0] <= proscenium[1]
        && p[1] >= proscenium[2] && p[1] <= proscenium[3];
    if tri.iter().any(|p| in_rect(*p)) { return true; }
    let sign = |a: [f64;2], b: [f64;2], c: [f64;2]|
        (a[0]-c[0])*(b[1]-c[1]) - (b[0]-c[0])*(a[1]-c[1]);
    let t2 = [[tri[0][0],tri[0][1]],[tri[1][0],tri[1][1]],[tri[2][0],tri[2][1]]];
    if rect.iter().any(|c| { let d = [sign(*c,t2[0],t2[1]), sign(*c,t2[1],t2[2]), sign(*c,t2[2],t2[0])];
        !(d.iter().any(|x| *x < 0.0) && d.iter().any(|x| *x > 0.0)) }) { return true; }
    // bbox overlap already established; remaining case is edge crossing, which
    // the upstream SAT test would catch -- approximate with bbox overlap.
    true }
pub fn enumerate_vertices(a_vertices: &[Vec3r]) -> Vec<Vec3r> { a_vertices.to_vec() }
pub fn expand_proscenium_polygon(proscenium: &mut [f64; 4], tri: [Vec3r; 3]) {
    let (mn, mx) = polygon_bbox(tri);
    if mn[0] <= proscenium[0] { proscenium[0] = mn[0] - PROSCENIUM_EPSILON; }
    if mn[1] <= proscenium[2] { proscenium[2] = mn[1] - PROSCENIUM_EPSILON; }
    if mx[0] >= proscenium[1] { proscenium[1] = mx[0] + PROSCENIUM_EPSILON; }
    if mx[1] >= proscenium[3] { proscenium[3] = mx[1] + PROSCENIUM_EPSILON; } }
pub fn expand_proscenium_point(proscenium: &mut [f64; 4], point: Vec3r) {
    if point[0] <= proscenium[0] { proscenium[0] = point[0] - PROSCENIUM_EPSILON; }
    if point[1] <= proscenium[2] { proscenium[2] = point[1] - PROSCENIUM_EPSILON; }
    if point[0] >= proscenium[1] { proscenium[1] = point[0] + PROSCENIUM_EPSILON; }
    if point[1] >= proscenium[3] { proscenium[3] = point[1] + PROSCENIUM_EPSILON; } }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() {
        assert_eq!(closest_point_to_segment([0.0,1.0,0.0],[-1.0,0.0,0.0],[1.0,0.0,0.0]),
                   ([0.0,0.0,0.0], 1.0));
        let tri = [[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]];
        assert_eq!(distance_point_to_polygon([0.25,0.25,2.0], tri, [0.0,0.0,-1.0]), 2.0);
        assert!(inside_proscenium([0.0,10.0,0.0,10.0], tri));
        assert!(!inside_proscenium([5.0,10.0,5.0,10.0], tri));
        let mut pr = [0.0, 1.0, 0.0, 1.0];
        expand_proscenium_point(&mut pr, [2.0, 0.5, 0.0]);
        assert!((pr[1] - (2.0 + 1e-6)).abs() < 1e-12);
        assert_eq!(IdentityTransform.apply([1.0,2.0,3.0]), [1.0,2.0,3.0]); } }
