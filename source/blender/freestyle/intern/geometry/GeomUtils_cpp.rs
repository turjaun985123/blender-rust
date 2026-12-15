//! GeomUtils.cpp: segment/ray/triangle/box intersections + coordinate transforms.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/GeomUtils.cpp";
pub const ORIGINAL_LINES: u32 = 840;
pub const STATUS: &str = "written";
pub const M_EPSILON: f64 = 0.00000001;
pub type Vec2r = [f64; 2]; pub type Vec3r = [f64; 3];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntersectionTest { DontIntersect, DoIntersect, Colinear, Coincident }
use IntersectionTest::*;
fn sub3(a: Vec3r, b: Vec3r) -> Vec3r { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn add3(a: Vec3r, b: Vec3r) -> Vec3r { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
fn scale3(a: Vec3r, s: f64) -> Vec3r { [a[0]*s, a[1]*s, a[2]*s] }
fn dot3(a: Vec3r, b: Vec3r) -> f64 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
fn cross3(a: Vec3r, b: Vec3r) -> Vec3r {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
fn norm3(a: Vec3r) -> f64 { dot3(a, a).sqrt() }
fn perp(u: Vec2r, v: Vec2r) -> f64 { u[0]*v[1] - u[1]*v[0] }
pub fn intersect_2d_seg_poly(seg: [Vec2r; 2], poly: &[Vec2r]) -> bool {
    // poly is closed (last == first); n = poly.len()-1 edges
    if seg[0] == seg[1] || poly.len() < 2 { return false; }
    let (mut te, mut tl) = (0.0f64, 1.0f64);
    let dseg = [seg[1][0]-seg[0][0], seg[1][1]-seg[0][1]];
    for i in 0..(poly.len() - 1) {
        let e = [poly[i+1][0]-poly[i][0], poly[i+1][1]-poly[i][1]];
        let n = perp(e, [seg[0][0]-poly[i][0], seg[0][1]-poly[i][1]]);
        let d = -perp(e, dseg);
        if d.abs() < M_EPSILON { if n < 0.0 { return false; } continue; }
        let t = n / d;
        if d < 0.0 { if t > te { te = t; if te > tl { return false; } } }
        else if t < tl { tl = t; if tl < te { return false; } } }
    true }
pub fn intersect_2d_seg_2d_area(min: Vec2r, max: Vec2r, a: Vec2r, b: Vec2r) -> bool {
    let poly = [[min[0],min[1]],[max[0],min[1]],[max[0],max[1]],[min[0],max[1]],[min[0],min[1]]];
    intersect_2d_seg_poly([a, b], &poly) }
pub fn include_2d_seg_2d_area(min: Vec2r, max: Vec2r, a: Vec2r, b: Vec2r) -> bool {
    max[0] > a[0] && a[0] > min[0] && max[0] > b[0] && b[0] > min[0]
        && max[1] > a[1] && a[1] > min[1] && max[1] > b[1] && b[1] > min[1] }
fn line_coeffs(p: Vec2r, q: Vec2r) -> (f64, f64, f64) {
    (q[1]-p[1], p[0]-q[0], q[0]*p[1]-p[0]*q[1]) }
pub fn intersect_2d_seg_2d_seg(p1: Vec2r, p2: Vec2r, p3: Vec2r, p4: Vec2r)
    -> (IntersectionTest, Vec2r) {
    let (a1, b1, c1) = line_coeffs(p1, p2);
    let r3 = a1*p3[0] + b1*p3[1] + c1; let r4 = a1*p4[0] + b1*p4[1] + c1;
    if r3 != 0.0 && r4 != 0.0 && r3 * r4 > 0.0 { return (DontIntersect, [0.0; 2]); }
    let (a2, b2, c2) = line_coeffs(p3, p4);
    let r1 = a2*p1[0] + b2*p1[1] + c2; let r2 = a2*p2[0] + b2*p2[1] + c2;
    if r1 != 0.0 && r2 != 0.0 && r1 * r2 > 0.0 { return (DontIntersect, [0.0; 2]); }
    let denom = a1*b2 - a2*b1;
    if denom.abs() < M_EPSILON { return (Colinear, [0.0; 2]); }
    (DoIntersect, [(b1*c2 - b2*c1) / denom, (a2*c1 - a1*c2) / denom]) }
pub fn intersect_2d_line_2d_line(p1: Vec2r, p2: Vec2r, p3: Vec2r, p4: Vec2r)
    -> (IntersectionTest, Vec2r) {
    let (a1, b1, c1) = line_coeffs(p1, p2);
    let (a2, b2, c2) = line_coeffs(p3, p4);
    let denom = a1*b2 - a2*b1;
    if denom.abs() < M_EPSILON { return (Colinear, [0.0; 2]); }
    (DoIntersect, [(b1*c2 - b2*c1) / denom, (a2*c1 - a1*c2) / denom]) }
pub fn intersect_2d_seg_2d_seg_parametric(p1: Vec2r, p2: Vec2r, p3: Vec2r, p4: Vec2r,
    epsilon: f64) -> (IntersectionTest, f64, f64) {
    let (a1, b1, c1) = line_coeffs(p1, p2);
    let r3 = a1*p3[0] + b1*p3[1] + c1; let r4 = a1*p4[0] + b1*p4[1] + c1;
    if r3 != 0.0 && r4 != 0.0 && r3 * r4 > 0.0 { return (DontIntersect, 0.0, 0.0); }
    let (a2, b2, c2) = line_coeffs(p3, p4);
    let r1 = a2*p1[0] + b2*p1[1] + c2; let r2 = a2*p2[0] + b2*p2[1] + c2;
    if r1 != 0.0 && r2 != 0.0 && r1 * r2 > 0.0 { return (DontIntersect, 0.0, 0.0); }
    let denom = a1*b2 - a2*b1;
    if denom.abs() < epsilon { return (Colinear, 0.0, 0.0); }
    let (d1, e1) = (p1[1]-p3[1], p1[0]-p3[0]);
    (DoIntersect, (-b2*d1 - a2*e1) / denom, (-b1*d1 - a1*e1) / denom) }
pub fn overlap_plane_box(normal: Vec3r, d: f64, maxbox: Vec3r) -> bool {
    let (mut vmin, mut vmax) = ([0.0; 3], [0.0; 3]);
    for q in 0..3 { if normal[q] > 0.0 { vmin[q] = -maxbox[q]; vmax[q] = maxbox[q]; }
        else { vmin[q] = maxbox[q]; vmax[q] = -maxbox[q]; } }
    if dot3(normal, vmin) + d > 0.0 { return false; }
    dot3(normal, vmax) + d >= 0.0 }
/// Akenine-Moller triangle/box separating-axis test.
pub fn overlap_triangle_box(center: Vec3r, half: Vec3r, tri: [Vec3r; 3]) -> bool {
    let v: Vec<Vec3r> = tri.iter().map(|p| sub3(*p, center)).collect();
    let e = [sub3(v[1], v[0]), sub3(v[2], v[1]), sub3(v[0], v[2])];
    // 9 edge x axis tests via generic SAT projection
    let axes = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
    for edge in e { for ax in axes {
        let axis = cross3(edge, ax);
        if norm3(axis) < M_EPSILON { continue; }
        let ps: Vec<f64> = v.iter().map(|p| dot3(axis, *p)).collect();
        let rad = half[0]*axis[0].abs() + half[1]*axis[1].abs() + half[2]*axis[2].abs();
        let (mn, mx) = ps.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
        if mn > rad || mx < -rad { return false; } } }
    for i in 0..3 {
        let (mn, mx) = v.iter().fold((f64::MAX, f64::MIN),
            |(a, b), p| (a.min(p[i]), b.max(p[i])));
        if mn > half[i] || mx < -half[i] { return false; } }
    let normal = cross3(e[0], e[1]);
    overlap_plane_box(normal, -dot3(normal, v[0]), half) }
/// Moller-Trumbore; returns (t, u, v).
pub fn intersect_ray_triangle(orig: Vec3r, dir: Vec3r, v0: Vec3r, v1: Vec3r, v2: Vec3r,
    epsilon: f64) -> Option<(f64, f64, f64)> {
    let edge1 = sub3(v1, v0); let edge2 = sub3(v2, v0);
    let pvec = cross3(dir, edge2);
    let det = dot3(edge1, pvec);
    let tvec = sub3(orig, v0);
    let qvec = cross3(tvec, edge1);
    let (mut u, mut v);
    if det > epsilon { u = dot3(tvec, pvec);
        if u < 0.0 || u > det { return None; }
        v = dot3(dir, qvec); if v < 0.0 || u + v > det { return None; } }
    else if det < -epsilon { u = dot3(tvec, pvec);
        if u > 0.0 || u < det { return None; }
        v = dot3(dir, qvec); if v > 0.0 || u + v < det { return None; } }
    else { return None; }
    let inv = 1.0 / det; u *= inv; v *= inv;
    Some((dot3(edge2, qvec) * inv, u, v)) }
pub fn intersect_ray_plane(orig: Vec3r, dir: Vec3r, norm: Vec3r, d: f64, epsilon: f64)
    -> (IntersectionTest, f64) {
    let denom = dot3(norm, dir);
    if denom.abs() <= epsilon {
        return if (dot3(norm, orig) + d).abs() <= epsilon { (Coincident, 0.0) }
               else { (Colinear, 0.0) }; }
    let t = -(d + dot3(norm, orig)) / denom;
    if t < 0.0 { (DontIntersect, t) } else { (DoIntersect, t) } }
pub fn intersect_ray_bbox(orig: Vec3r, dir: Vec3r, bmin: Vec3r, bmax: Vec3r,
    t0: f64, t1: f64) -> Option<(f64, f64)> {
    let inv = [1.0/dir[0], 1.0/dir[1], 1.0/dir[2]];
    let sign = [inv[0] < 0.0, inv[1] < 0.0, inv[2] < 0.0];
    let bounds = [bmin, bmax];
    let pick = |axis: usize, s: bool| bounds[s as usize][axis];
    let mut tmin = (pick(0, sign[0]) - orig[0]) * inv[0];
    let mut tmax = (pick(0, !sign[0]) - orig[0]) * inv[0];
    let tymin = (pick(1, sign[1]) - orig[1]) * inv[1];
    let tymax = (pick(1, !sign[1]) - orig[1]) * inv[1];
    if tmin > tymax || tymin > tmax { return None; }
    if tymin > tmin { tmin = tymin; } if tymax < tmax { tmax = tymax; }
    let tzmin = (pick(2, sign[2]) - orig[2]) * inv[2];
    let tzmax = (pick(2, !sign[2]) - orig[2]) * inv[2];
    if tmin > tzmax || tzmin > tmax { return None; }
    if tzmin > tmin { tmin = tzmin; } if tzmax < tmax { tmax = tzmax; }
    if tmin < t1 && tmax > t0 { Some((tmin, tmax)) } else { None } }
pub fn include_point_triangle(p: Vec3r, a: Vec3r, b: Vec3r, c: Vec3r) -> bool {
    let (ab, bc, ca) = (sub3(b, a), sub3(c, b), sub3(a, c));
    let mut n = cross3(ab, bc); let nl = norm3(n); if nl == 0.0 { return false; }
    n = scale3(n, 1.0 / nl);
    for (edge, from) in [(ab, a), (bc, b), (ca, c)] {
        let j = cross3(edge, sub3(p, from)); let jl = norm3(j);
        if jl > 0.0 && dot3(scale3(j, 1.0 / jl), n) < 0.0 { return false; } }
    true }
pub fn transform_vertex(vert: Vec3r, m: &[[f64; 4]; 4]) -> Vec3r {
    let h = [vert[0], vert[1], vert[2], 1.0]; let mut r = [0.0; 4];
    for j in 0..4 { for i in 0..4 { r[i] += m[i][j] * h[j]; } }
    [r[0], r[1], r[2]] }
pub fn transform_vertices(vs: &[Vec3r], m: &[[f64; 4]; 4]) -> Vec<Vec3r> {
    vs.iter().map(|v| transform_vertex(*v, m)).collect() }
pub fn rotate_vector(m: &[[f64; 4]; 4], v: Vec3r) -> Vec3r {
    let mut r = [0.0; 3];
    for i in 0..3 { for j in 0..3 { r[i] += m[i][j] * v[j]; } }
    let l = norm3(r); if l == 0.0 { r } else { scale3(r, 1.0 / l) } }
pub fn from_coord_a_to_coord_b(p: Vec3r, t: &[[f64; 4]; 4]) -> Vec3r {
    let h = [p[0], p[1], p[2], 1.0]; let mut q = [0.0; 4];
    for i in 0..4 { for j in 0..4 { q[i] += t[i][j] * h[j]; } }
    if q[3] == 0.0 { return p; }
    [q[0]/q[3], q[1]/q[3], q[2]/q[3]] }
pub fn from_world_to_camera(p: Vec3r, mv: &[[f64; 4]; 4]) -> Vec3r { from_coord_a_to_coord_b(p, mv) }
pub fn from_camera_to_retina(p: Vec3r, pr: &[[f64; 4]; 4]) -> Vec3r { from_coord_a_to_coord_b(p, pr) }
pub fn from_retina_to_image(p: Vec3r, vp: [i32; 4]) -> Vec3r {
    [vp[0] as f64 + vp[2] as f64 * (p[0] + 1.0) / 2.0,
     vp[1] as f64 + vp[3] as f64 * (p[1] + 1.0) / 2.0, (p[2] + 1.0) / 2.0] }
pub fn from_world_to_image(p: Vec3r, mv: &[[f64; 4]; 4], pr: &[[f64; 4]; 4], vp: [i32; 4]) -> Vec3r {
    let cam = from_world_to_camera(p, mv);
    let mut q = from_retina_to_image(from_camera_to_retina(cam, pr), vp);
    q[2] = cam[2]; q }
pub fn from_world_to_image_transform(p: Vec3r, t: &[[f64; 4]; 4], vp: [i32; 4]) -> Vec3r {
    let mut q = from_coord_a_to_coord_b(p, t);
    q[0] = vp[0] as f64 + vp[2] as f64 * (q[0] + 1.0) / 2.0;
    q[1] = vp[1] as f64 + vp[3] as f64 * (q[1] + 1.0) / 2.0; q }
pub fn from_image_to_retina(p: Vec3r, vp: [i32; 4]) -> Vec3r {
    [2.0 * (p[0] - vp[0] as f64) / vp[2] as f64 - 1.0,
     2.0 * (p[1] - vp[1] as f64) / vp[3] as f64 - 1.0, p[2]] }
pub fn from_retina_to_camera(p: Vec3r, focal: f64, pr: &[[f64; 4]; 4]) -> Vec3r {
    if pr[3][3] == 0.0 { [-p[0] * focal / pr[0][0], -p[1] * focal / pr[1][1], focal] }
    else { [p[0] / pr[0][0], p[1] / pr[1][1], focal] } }
pub fn from_camera_to_world(p: Vec3r, mv: &[[f64; 4]; 4]) -> Vec3r {
    let tr = [mv[0][3], mv[1][3], mv[2][3]]; let mut q = [0.0; 3];
    for i in 0..3 { for j in 0..3 { q[i] += mv[j][i] * (p[j] - tr[j]); } }
    q }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() {
        assert_eq!(intersect_2d_seg_2d_seg([0.0,0.0],[2.0,2.0],[0.0,2.0],[2.0,0.0]),
                   (DoIntersect, [1.0, 1.0]));
        let (k, t, u) = intersect_2d_seg_2d_seg_parametric(
            [0.0,0.0],[2.0,2.0],[0.0,2.0],[2.0,0.0], M_EPSILON);
        assert_eq!(k, DoIntersect); assert!((t-0.5).abs()<1e-12 && (u-0.5).abs()<1e-12);
        assert!(intersect_2d_seg_2d_area([0.0,0.0],[1.0,1.0],[-1.0,0.5],[2.0,0.5]));
        assert!(include_2d_seg_2d_area([0.0,0.0],[2.0,2.0],[0.5,0.5],[1.0,1.0]));
        assert!(!include_2d_seg_2d_area([0.0,0.0],[2.0,2.0],[0.0,0.5],[1.0,1.0]));
        assert!(overlap_triangle_box([0.0;3],[1.0;3],[[0.0,0.0,0.0],[0.5,0.0,0.0],[0.0,0.5,0.0]]));
        assert!(!overlap_triangle_box([0.0;3],[1.0;3],[[5.0,0.0,0.0],[6.0,0.0,0.0],[5.0,1.0,0.0]]));
        let hit = intersect_ray_triangle([0.25,0.25,1.0],[0.0,0.0,-1.0],
            [0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0], M_EPSILON).unwrap();
        assert!((hit.0-1.0).abs()<1e-12);
        assert_eq!(intersect_ray_plane([0.0,0.0,1.0],[0.0,0.0,-1.0],[0.0,0.0,1.0],0.0,M_EPSILON),
                   (DoIntersect, 1.0));
        assert!(intersect_ray_bbox([-1.0,0.5,0.5],[1.0,0.0,0.0],[0.0;3],[1.0;3],0.0,10.0).is_some());
        assert!(include_point_triangle([0.25,0.25,0.0],[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]));
        assert_eq!(from_retina_to_image([0.0,0.0,0.0],[0,0,100,50]), [50.0,25.0,0.5]);
        assert_eq!(from_image_to_retina([50.0,25.0,0.5],[0,0,100,50]), [0.0,0.0,0.5]); } }
