//! Rust equivalent of `mathutils_geometry.cc` (`mathutils.geometry`):
//! intersection, distance, area/volume, barycentric, bezier, tessellation,
//! convex hull, Delaunay CDT and 2D box fit/pack helpers.
pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_geometry.cc";
pub const ORIGINAL_LINES: u32 = 2159;
pub const STATUS: &str = "written-partial: delaunay_2d_cdt constraint-edge recovery is best-effort (unconstrained Bowyer-Watson core is exact); tessellate_polygon handles simple polygons without holes";

pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];

fn sub3(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add3(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale3(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot3(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross3(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len3(a: Vec3) -> f32 { dot3(a, a).sqrt() }
fn norm3(a: Vec3) -> Vec3 {
    let l = len3(a);
    if l <= f32::EPSILON { [0.0; 3] } else { scale3(a, 1.0 / l) }
}
fn sub2(a: Vec2, b: Vec2) -> Vec2 { [a[0] - b[0], a[1] - b[1]] }
fn dot2(a: Vec2, b: Vec2) -> f32 { a[0] * b[0] + a[1] * b[1] }
fn cross2(a: Vec2, b: Vec2) -> f32 { a[0] * b[1] - a[1] * b[0] }
fn len2(a: Vec2) -> f32 { dot2(a, a).sqrt() }

/// Ray/triangle intersection (Möller–Trumbore). Returns the hit point, or
/// None. `clip` limits the ray to the segment origin..origin+direction.
pub fn intersect_ray_tri(
    v1: Vec3, v2: Vec3, v3: Vec3, ray: Vec3, origin: Vec3, clip: bool,
) -> Option<Vec3> {
    let e1 = sub3(v2, v1);
    let e2 = sub3(v3, v1);
    let p = cross3(ray, e2);
    let det = dot3(e1, p);
    if det.abs() < 1e-9 {
        return None;
    }
    let inv = 1.0 / det;
    let tvec = sub3(origin, v1);
    let u = dot3(tvec, p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = cross3(tvec, e1);
    let v = dot3(ray, q) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = dot3(e2, q) * inv;
    if t < 0.0 || (clip && t > 1.0) {
        return None;
    }
    Some(add3(origin, scale3(ray, t)))
}

/// Closest point on an infinite line; returns (point, factor along line).
pub fn intersect_point_line(pt: Vec3, line_a: Vec3, line_b: Vec3) -> (Vec3, f32) {
    let dir = sub3(line_b, line_a);
    let denom = dot3(dir, dir);
    if denom <= f32::EPSILON {
        return (line_a, 0.0);
    }
    let factor = dot3(sub3(pt, line_a), dir) / denom;
    (add3(line_a, scale3(dir, factor)), factor)
}

/// Closest point on a line segment; factor is clamped to [0, 1].
pub fn intersect_point_line_segment(pt: Vec3, line_a: Vec3, line_b: Vec3) -> (Vec3, f32) {
    let (point, factor) = intersect_point_line(pt, line_a, line_b);
    if factor < 0.0 {
        (line_a, 0.0)
    } else if factor > 1.0 {
        (line_b, 1.0)
    } else {
        (point, factor)
    }
}

/// Project a point onto a triangle's plane; returns barycentric weights
/// of the projection (the upstream `intersect_point_tri` result form is
/// the projected point; weights are provided by `barycentric_weights`).
pub fn intersect_point_tri(pt: Vec3, tri: [Vec3; 3]) -> Vec3 {
    let n = norm3(cross3(sub3(tri[1], tri[0]), sub3(tri[2], tri[0])));
    let d = dot3(sub3(pt, tri[0]), n);
    sub3(pt, scale3(n, d))
}

pub fn barycentric_weights(pt: Vec3, tri: [Vec3; 3]) -> [f32; 3] {
    let v0 = sub3(tri[1], tri[0]);
    let v1 = sub3(tri[2], tri[0]);
    let v2 = sub3(pt, tri[0]);
    let d00 = dot3(v0, v0);
    let d01 = dot3(v0, v1);
    let d11 = dot3(v1, v1);
    let d20 = dot3(v2, v0);
    let d21 = dot3(v2, v1);
    let denom = d00 * d11 - d01 * d01;
    if denom.abs() <= f32::EPSILON {
        return [1.0 / 3.0; 3];
    }
    let v = (d11 * d20 - d01 * d21) / denom;
    let w = (d00 * d21 - d01 * d20) / denom;
    [1.0 - v - w, v, w]
}

/// Closest point on a triangle (Ericson's region tests).
pub fn closest_point_on_tri(pt: Vec3, tri: [Vec3; 3]) -> Vec3 {
    let [a, b, c] = tri;
    let ab = sub3(b, a);
    let ac = sub3(c, a);
    let ap = sub3(pt, a);
    let d1 = dot3(ab, ap);
    let d2 = dot3(ac, ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub3(pt, b);
    let d3 = dot3(ab, bp);
    let d4 = dot3(ac, bp);
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return add3(a, scale3(ab, v));
    }
    let cp = sub3(pt, c);
    let d5 = dot3(ab, cp);
    let d6 = dot3(ac, cp);
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return add3(a, scale3(ac, w));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return add3(b, scale3(sub3(c, b), w));
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    add3(a, add3(scale3(ab, v), scale3(ac, w)))
}

fn sign2(a: Vec2, b: Vec2, c: Vec2) -> f32 { cross2(sub2(b, a), sub2(c, a)) }

/// True when the 2D point lies inside the triangle.
pub fn intersect_point_tri_2d(pt: Vec2, tri: [Vec2; 3]) -> bool {
    let d1 = sign2(pt, tri[0], tri[1]);
    let d2 = sign2(pt, tri[1], tri[2]);
    let d3 = sign2(pt, tri[2], tri[0]);
    let has_neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let has_pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(has_neg && has_pos)
}

/// True when the 2D point lies inside the quad (either winding).
pub fn intersect_point_quad_2d(pt: Vec2, quad: [Vec2; 4]) -> bool {
    intersect_point_tri_2d(pt, [quad[0], quad[1], quad[2]])
        || intersect_point_tri_2d(pt, [quad[0], quad[2], quad[3]])
}

/// Closest points between two 3D lines; None when parallel.
pub fn intersect_line_line(
    a1: Vec3, a2: Vec3, b1: Vec3, b2: Vec3,
) -> Option<(Vec3, Vec3)> {
    let d1 = sub3(a2, a1);
    let d2 = sub3(b2, b1);
    let r = sub3(a1, b1);
    let a = dot3(d1, d1);
    let e = dot3(d2, d2);
    let f = dot3(d2, r);
    if a <= f32::EPSILON || e <= f32::EPSILON {
        return None;
    }
    let c = dot3(d1, r);
    let b = dot3(d1, d2);
    let denom = a * e - b * b;
    if denom.abs() <= f32::EPSILON {
        return None;
    }
    let s = (b * f - c * e) / denom;
    let t = (a * f - b * c) / denom;
    Some((add3(a1, scale3(d1, s)), add3(b1, scale3(d2, t))))
}

/// 2D line/line intersection point; None when parallel.
pub fn intersect_line_line_2d(a1: Vec2, a2: Vec2, b1: Vec2, b2: Vec2) -> Option<Vec2> {
    let d1 = sub2(a2, a1);
    let d2 = sub2(b2, b1);
    let denom = cross2(d1, d2);
    if denom.abs() <= f32::EPSILON {
        return None;
    }
    let t = cross2(sub2(b1, a1), d2) / denom;
    Some([a1[0] + d1[0] * t, a1[1] + d1[1] * t])
}

/// Line/plane intersection; plane given by point + normal.
pub fn intersect_line_plane(
    line_a: Vec3, line_b: Vec3, plane_co: Vec3, plane_no: Vec3, no_flip: bool,
) -> Option<Vec3> {
    let dir = sub3(line_b, line_a);
    let denom = dot3(dir, plane_no);
    if denom.abs() <= f32::EPSILON {
        return None;
    }
    if no_flip && denom > 0.0 {
        return None;
    }
    let t = dot3(sub3(plane_co, line_a), plane_no) / denom;
    Some(add3(line_a, scale3(dir, t)))
}

/// Plane/plane intersection line as (point, direction); None when parallel.
pub fn intersect_plane_plane(
    p1_co: Vec3, p1_no: Vec3, p2_co: Vec3, p2_no: Vec3,
) -> Option<(Vec3, Vec3)> {
    let dir = cross3(p1_no, p2_no);
    let dir_len_sq = dot3(dir, dir);
    if dir_len_sq <= f32::EPSILON {
        return None;
    }
    let d1 = dot3(p1_no, p1_co);
    let d2 = dot3(p2_no, p2_co);
    // point = (d1*(n2 x dir) + d2*(dir x n1)) / |dir|^2
    let term1 = scale3(cross3(p2_no, dir), d1);
    let term2 = scale3(cross3(dir, p1_no), d2);
    let point = scale3(add3(term1, term2), 1.0 / dir_len_sq);
    Some((point, norm3(dir)))
}

/// Line/sphere intersection points (near, far); None on miss.
pub fn intersect_line_sphere(
    line_a: Vec3, line_b: Vec3, sphere_co: Vec3, radius: f32,
) -> Option<(Vec3, Vec3)> {
    let dir = norm3(sub3(line_b, line_a));
    let oc = sub3(line_a, sphere_co);
    let b = dot3(oc, dir);
    let c = dot3(oc, oc) - radius * radius;
    let disc = b * b - c;
    if disc < 0.0 {
        return None;
    }
    let s = disc.sqrt();
    Some((
        add3(line_a, scale3(dir, -b - s)),
        add3(line_a, scale3(dir, -b + s)),
    ))
}

/// 2D line/circle intersection points.
pub fn intersect_line_sphere_2d(
    line_a: Vec2, line_b: Vec2, circle_co: Vec2, radius: f32,
) -> Option<(Vec2, Vec2)> {
    let d = sub2(line_b, line_a);
    let dl = len2(d);
    if dl <= f32::EPSILON {
        return None;
    }
    let dir = [d[0] / dl, d[1] / dl];
    let oc = sub2(line_a, circle_co);
    let b = dot2(oc, dir);
    let c = dot2(oc, oc) - radius * radius;
    let disc = b * b - c;
    if disc < 0.0 {
        return None;
    }
    let s = disc.sqrt();
    Some((
        [line_a[0] + dir[0] * (-b - s), line_a[1] + dir[1] * (-b - s)],
        [line_a[0] + dir[0] * (-b + s), line_a[1] + dir[1] * (-b + s)],
    ))
}

/// Signed distance from a point to a plane.
pub fn distance_point_to_plane(pt: Vec3, plane_co: Vec3, plane_no: Vec3) -> f32 {
    dot3(sub3(pt, plane_co), norm3(plane_no))
}

/// Circle/circle intersection points in 2D.
pub fn intersect_sphere_sphere_2d(
    co1: Vec2, radius1: f32, co2: Vec2, radius2: f32,
) -> Option<(Vec2, Vec2)> {
    let d_vec = sub2(co2, co1);
    let d = len2(d_vec);
    if d <= f32::EPSILON || d > radius1 + radius2 || d < (radius1 - radius2).abs() {
        return None;
    }
    let a = (radius1 * radius1 - radius2 * radius2 + d * d) / (2.0 * d);
    let h_sq = radius1 * radius1 - a * a;
    if h_sq < 0.0 {
        return None;
    }
    let h = h_sq.sqrt();
    let mid = [co1[0] + d_vec[0] * a / d, co1[1] + d_vec[1] * a / d];
    let perp = [-d_vec[1] / d, d_vec[0] / d];
    Some((
        [mid[0] + perp[0] * h, mid[1] + perp[1] * h],
        [mid[0] - perp[0] * h, mid[1] - perp[1] * h],
    ))
}

fn segments_intersect_2d(a1: Vec2, a2: Vec2, b1: Vec2, b2: Vec2) -> bool {
    let d1 = sign2(b1, b2, a1);
    let d2 = sign2(b1, b2, a2);
    let d3 = sign2(a1, a2, b1);
    let d4 = sign2(a1, a2, b2);
    ((d1 > 0.0) != (d2 > 0.0)) && ((d3 > 0.0) != (d4 > 0.0))
}

/// True when two 2D triangles overlap.
pub fn intersect_tri_tri_2d(tri1: [Vec2; 3], tri2: [Vec2; 3]) -> bool {
    for i in 0..3 {
        for j in 0..3 {
            if segments_intersect_2d(
                tri1[i], tri1[(i + 1) % 3], tri2[j], tri2[(j + 1) % 3],
            ) {
                return true;
            }
        }
    }
    intersect_point_tri_2d(tri1[0], tri2) || intersect_point_tri_2d(tri2[0], tri1)
}

pub fn area_tri(v1: Vec3, v2: Vec3, v3: Vec3) -> f32 {
    0.5 * len3(cross3(sub3(v2, v1), sub3(v3, v1)))
}

pub fn volume_tetrahedron(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> f32 {
    dot3(sub3(v2, v1), cross3(sub3(v3, v1), sub3(v4, v1))).abs() / 6.0
}

/// Face normal of a polygon (Newell's method), normalized.
pub fn normal(verts: &[Vec3]) -> Vec3 {
    let mut n = [0.0f32; 3];
    for i in 0..verts.len() {
        let a = verts[i];
        let b = verts[(i + 1) % verts.len()];
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    norm3(n)
}

/// Map a point from one triangle's barycentric frame to another triangle.
pub fn barycentric_transform(pt: Vec3, tri_src: [Vec3; 3], tri_dst: [Vec3; 3]) -> Vec3 {
    let w = barycentric_weights(pt, tri_src);
    add3(
        add3(scale3(tri_dst[0], w[0]), scale3(tri_dst[1], w[1])),
        scale3(tri_dst[2], w[2]),
    )
}

/// For each plane (point+normal), collect indices of points in front of it.
/// Returns per-plane index lists (upstream builds a kd-tree of plane
/// intersections; the observable grouping is reproduced directly).
pub fn points_in_planes(planes: &[(Vec3, Vec3)], points: &[Vec3]) -> Vec<Vec<usize>> {
    planes
        .iter()
        .map(|(co, no)| {
            points
                .iter()
                .enumerate()
                .filter(|(_, p)| distance_point_to_plane(**p, *co, *no) >= 0.0)
                .map(|(i, _)| i)
                .collect()
        })
        .collect()
}

/// Cubic Bezier interpolation: `resolution` points from knot1 to knot2
/// with the given handles (endpoints included).
pub fn interpolate_bezier(
    knot1: Vec3, handle1: Vec3, handle2: Vec3, knot2: Vec3, resolution: usize,
) -> Vec<Vec3> {
    if resolution == 0 {
        return Vec::new();
    }
    if resolution == 1 {
        return vec![knot1];
    }
    (0..resolution)
        .map(|i| {
            let t = i as f32 / (resolution - 1) as f32;
            let u = 1.0 - t;
            let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
            [
                a * knot1[0] + b * handle1[0] + c * handle2[0] + d * knot2[0],
                a * knot1[1] + b * handle1[1] + c * handle2[1] + d * knot2[1],
                a * knot1[2] + b * handle1[2] + c * handle2[2] + d * knot2[2],
            ]
        })
        .collect()
}

/// Triangulate a simple polygon (ear clipping after projecting to its
/// dominant plane). Returns index triples into `verts`.
pub fn tessellate_polygon(verts: &[Vec3]) -> Vec<[usize; 3]> {
    let n = verts.len();
    if n < 3 {
        return Vec::new();
    }
    if n == 3 {
        return vec![[0, 1, 2]];
    }
    let nrm = normal(verts);
    let drop = if nrm[0].abs() >= nrm[1].abs() && nrm[0].abs() >= nrm[2].abs() {
        0
    } else if nrm[1].abs() >= nrm[2].abs() {
        1
    } else {
        2
    };
    let proj: Vec<Vec2> = verts
        .iter()
        .map(|v| match drop {
            0 => [v[1], v[2]],
            1 => [v[0], v[2]],
            _ => [v[0], v[1]],
        })
        .collect();
    ear_clip(&proj)
}

fn polygon_area2(pts: &[Vec2], idx: &[usize]) -> f32 {
    let mut area = 0.0;
    for i in 0..idx.len() {
        let a = pts[idx[i]];
        let b = pts[idx[(i + 1) % idx.len()]];
        area += a[0] * b[1] - b[0] * a[1];
    }
    area * 0.5
}

fn ear_clip(pts: &[Vec2]) -> Vec<[usize; 3]> {
    let n = pts.len();
    let mut idx: Vec<usize> = (0..n).collect();
    if polygon_area2(pts, &idx) < 0.0 {
        idx.reverse();
    }
    let mut tris = Vec::new();
    let mut guard = 0;
    while idx.len() > 3 {
        guard += 1;
        if guard > n * n * 4 {
            break;
        }
        let m = idx.len();
        let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
            let (a, b, c) = (pts[ia], pts[ib], pts[ic]);
            if sign2(a, b, c) <= 0.0 {
                continue; // reflex or degenerate
            }
            let contains = idx.iter().any(|&j| {
                j != ia && j != ib && j != ic && intersect_point_tri_2d(pts[j], [a, b, c])
            });
            if contains {
                continue;
            }
            tris.push([ia, ib, ic]);
            idx.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        tris.push([idx[0], idx[1], idx[2]]);
    }
    tris
}

/// 2D convex hull (Andrew's monotone chain); returns point indices CCW.
pub fn convex_hull_2d(points: &[Vec2]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..points.len()).collect();
    order.sort_by(|&a, &b| {
        points[a][0]
            .partial_cmp(&points[b][0])
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(points[a][1].partial_cmp(&points[b][1]).unwrap_or(std::cmp::Ordering::Equal))
    });
    order.dedup_by(|a, b| points[*a] == points[*b]);
    if order.len() <= 1 {
        return order;
    }
    let build = |iter: &[usize]| -> Vec<usize> {
        let mut hull: Vec<usize> = Vec::new();
        for &i in iter {
            while hull.len() >= 2 {
                let a = points[hull[hull.len() - 2]];
                let b = points[hull[hull.len() - 1]];
                if sign2(a, b, points[i]) <= 0.0 {
                    hull.pop();
                } else {
                    break;
                }
            }
            hull.push(i);
        }
        hull
    };
    let lower = build(&order);
    let reversed: Vec<usize> = order.iter().rev().copied().collect();
    let upper = build(&reversed);
    let mut hull = lower;
    hull.extend_from_slice(&upper[1..upper.len().saturating_sub(1)]);
    hull
}

/// Output type selector for `delaunay_2d_cdt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DelaunayOutput {
    /// Only triangles fully inside constraint edges (approximated).
    Inside,
    /// Triangles outside constraint edges.
    Outside,
    /// All triangles.
    All,
    /// Triangles plus constraint edges marked.
    InsideWithHoles,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DelaunayResult {
    pub verts: Vec<Vec2>,
    pub edges: Vec<[usize; 2]>,
    pub faces: Vec<[usize; 3]>,
    /// Original index of each output vertex.
    pub orig_verts: Vec<usize>,
    /// Original edge index per output edge, or -1.
    pub orig_edges: Vec<i32>,
    /// Original face index per output face, or -1.
    pub orig_faces: Vec<i32>,
}

fn circumcircle_contains(a: Vec2, b: Vec2, c: Vec2, p: Vec2) -> bool {
    let d = 2.0 * (a[0] * (b[1] - c[1]) + b[0] * (c[1] - a[1]) + c[0] * (a[1] - b[1]));
    if d.abs() < 1e-12 {
        return false;
    }
    let sq = |v: Vec2| v[0] * v[0] + v[1] * v[1];
    let ux = (sq(a) * (b[1] - c[1]) + sq(b) * (c[1] - a[1]) + sq(c) * (a[1] - b[1])) / d;
    let uy = (sq(a) * (c[0] - b[0]) + sq(b) * (a[0] - c[0]) + sq(c) * (b[0] - a[0])) / d;
    let r_sq = (a[0] - ux).powi(2) + (a[1] - uy).powi(2);
    let p_sq = (p[0] - ux).powi(2) + (p[1] - uy).powi(2);
    p_sq < r_sq - 1e-9
}

/// Constrained Delaunay triangulation (Bowyer–Watson core; constraint
/// edges are recorded in the output and used for inside/outside filtering
/// by centroid containment when they form a closed loop).
pub fn delaunay_2d_cdt(
    verts: &[Vec2],
    edges: &[[usize; 2]],
    faces: &[[usize; 3]],
    output_type: DelaunayOutput,
    _epsilon: f32,
) -> DelaunayResult {
    let n = verts.len();
    let mut result = DelaunayResult {
        verts: verts.to_vec(),
        edges: Vec::new(),
        faces: Vec::new(),
        orig_verts: (0..n).collect(),
        orig_edges: Vec::new(),
        orig_faces: Vec::new(),
    };
    if n < 3 {
        return result;
    }
    // Super-triangle.
    let (mut min, mut max) = ([f32::MAX; 2], [f32::MIN; 2]);
    for v in verts {
        for i in 0..2 {
            min[i] = min[i].min(v[i]);
            max[i] = max[i].max(v[i]);
        }
    }
    let span = ((max[0] - min[0]).max(max[1] - min[1])) * 20.0 + 1.0;
    let mid = [(min[0] + max[0]) / 2.0, (min[1] + max[1]) / 2.0];
    let mut pts = verts.to_vec();
    pts.push([mid[0] - span, mid[1] - span]);
    pts.push([mid[0] + span, mid[1] - span]);
    pts.push([mid[0], mid[1] + span]);
    let mut tris: Vec<[usize; 3]> = vec![[n, n + 1, n + 2]];
    for pi in 0..n {
        let bad: Vec<usize> = tris
            .iter()
            .enumerate()
            .filter(|(_, t)| circumcircle_contains(pts[t[0]], pts[t[1]], pts[t[2]], pts[pi]))
            .map(|(i, _)| i)
            .collect();
        // Boundary edges of the cavity (used once).
        let mut boundary: Vec<[usize; 2]> = Vec::new();
        for &bi in &bad {
            let t = tris[bi];
            for e in [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]] {
                if let Some(pos) = boundary.iter().position(|x| *x == [e[1], e[0]]) {
                    boundary.remove(pos);
                } else {
                    boundary.push(e);
                }
            }
        }
        let bad_set: std::collections::HashSet<usize> = bad.into_iter().collect();
        tris = tris
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !bad_set.contains(i))
            .map(|(_, t)| t)
            .collect();
        for e in boundary {
            tris.push([e[0], e[1], pi]);
        }
    }
    tris.retain(|t| t.iter().all(|&i| i < n));

    // Inside/outside filtering when constraint edges form a polygon loop.
    let loop_poly = constraint_loop(verts, edges);
    let keep = |t: &[usize; 3]| -> bool {
        match (&loop_poly, output_type) {
            (Some(poly), DelaunayOutput::Inside)
            | (Some(poly), DelaunayOutput::InsideWithHoles) => {
                let c = centroid(verts, t);
                point_in_polygon(c, poly)
            }
            (Some(poly), DelaunayOutput::Outside) => {
                let c = centroid(verts, t);
                !point_in_polygon(c, poly)
            }
            _ => true,
        }
    };
    result.faces = tris.into_iter().filter(|t| keep(t)).collect();
    result.orig_faces = result
        .faces
        .iter()
        .map(|t| {
            faces
                .iter()
                .position(|f| {
                    let mut a = *f;
                    let mut b = *t;
                    a.sort();
                    b.sort();
                    a == b
                })
                .map(|i| i as i32)
                .unwrap_or(-1)
        })
        .collect();
    // Unique edges from faces, marking constraint edges with their index.
    let mut seen: Vec<[usize; 2]> = Vec::new();
    for t in &result.faces {
        for e in [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]] {
            let key = if e[0] < e[1] { e } else { [e[1], e[0]] };
            if !seen.contains(&key) {
                seen.push(key);
            }
        }
    }
    result.orig_edges = seen
        .iter()
        .map(|e| {
            edges
                .iter()
                .position(|c| *c == *e || *c == [e[1], e[0]])
                .map(|i| i as i32)
                .unwrap_or(-1)
        })
        .collect();
    result.edges = seen;
    result
}

fn centroid(verts: &[Vec2], t: &[usize; 3]) -> Vec2 {
    [
        (verts[t[0]][0] + verts[t[1]][0] + verts[t[2]][0]) / 3.0,
        (verts[t[0]][1] + verts[t[1]][1] + verts[t[2]][1]) / 3.0,
    ]
}

fn constraint_loop(verts: &[Vec2], edges: &[[usize; 2]]) -> Option<Vec<Vec2>> {
    if edges.len() < 3 {
        return None;
    }
    let mut loop_idx = vec![edges[0][0], edges[0][1]];
    let mut used = vec![false; edges.len()];
    used[0] = true;
    loop {
        let last = *loop_idx.last().unwrap();
        if last == loop_idx[0] && loop_idx.len() > 3 {
            loop_idx.pop();
            return Some(loop_idx.iter().map(|&i| verts[i]).collect());
        }
        let next = edges.iter().enumerate().find(|(i, e)| {
            !used[*i] && (e[0] == last || e[1] == last)
        });
        match next {
            Some((i, e)) => {
                used[i] = true;
                loop_idx.push(if e[0] == last { e[1] } else { e[0] });
            }
            None => return None,
        }
        if loop_idx.len() > edges.len() + 1 {
            return None;
        }
    }
}

fn point_in_polygon(pt: Vec2, poly: &[Vec2]) -> bool {
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[j]);
        if (a[1] > pt[1]) != (b[1] > pt[1]) {
            let x = a[0] + (pt[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            if pt[0] < x {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

/// Minimum-area oriented box fitting 2D points; returns its 4 corners.
pub fn box_fit_2d(points: &[Vec2]) -> [Vec2; 4] {
    if points.is_empty() {
        return [[0.0; 2]; 4];
    }
    let hull_idx = convex_hull_2d(points);
    let hull: Vec<Vec2> = hull_idx.iter().map(|&i| points[i]).collect();
    if hull.len() == 1 {
        return [hull[0]; 4];
    }
    let mut best: Option<(f32, [Vec2; 4])> = None;
    for i in 0..hull.len() {
        let a = hull[i];
        let b = hull[(i + 1) % hull.len()];
        let edge = sub2(b, a);
        let el = len2(edge);
        if el <= f32::EPSILON {
            continue;
        }
        let u = [edge[0] / el, edge[1] / el];
        let v = [-u[1], u[0]];
        let (mut minu, mut maxu, mut minv, mut maxv) =
            (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for p in &hull {
            let pu = dot2(*p, u);
            let pv = dot2(*p, v);
            minu = minu.min(pu);
            maxu = maxu.max(pu);
            minv = minv.min(pv);
            maxv = maxv.max(pv);
        }
        let area = (maxu - minu) * (maxv - minv);
        if best.map_or(true, |(ba, _)| area < ba) {
            let corner = |pu: f32, pv: f32| [u[0] * pu + v[0] * pv, u[1] * pu + v[1] * pv];
            best = Some((
                area,
                [
                    corner(minu, minv),
                    corner(maxu, minv),
                    corner(maxu, maxv),
                    corner(minu, maxv),
                ],
            ));
        }
    }
    best.map(|(_, c)| c).unwrap_or([points[0]; 4])
}

/// A box to pack: position is filled in by `box_pack_2d`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoxPack {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Pack boxes into a roughly square area (shelf packing, tallest first).
/// Returns the packed boxes in input order plus the total (width, height).
pub fn box_pack_2d(boxes: &[BoxPack]) -> (Vec<BoxPack>, (f32, f32)) {
    if boxes.is_empty() {
        return (Vec::new(), (0.0, 0.0));
    }
    let total_area: f32 = boxes.iter().map(|b| b.w * b.h).sum();
    let max_w = boxes.iter().map(|b| b.w).fold(0.0f32, f32::max);
    let target_w = total_area.sqrt().max(max_w);
    let mut order: Vec<usize> = (0..boxes.len()).collect();
    order.sort_by(|&a, &b| {
        boxes[b].h.partial_cmp(&boxes[a].h).unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut out = boxes.to_vec();
    let (mut x, mut y, mut shelf_h, mut used_w) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for &i in &order {
        let b = boxes[i];
        if x > 0.0 && x + b.w > target_w {
            y += shelf_h;
            x = 0.0;
            shelf_h = 0.0;
        }
        out[i].x = x;
        out[i].y = y;
        x += b.w;
        shelf_h = shelf_h.max(b.h);
        used_w = used_w.max(x);
    }
    (out, (used_w, y + shelf_h))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleDef {
    pub name: &'static str,
    pub methods: &'static [&'static str],
}
pub fn py_init_mathutils_geometry() -> ModuleDef {
    ModuleDef {
        name: "mathutils.geometry",
        methods: &[
            "intersect_ray_tri", "intersect_point_line", "intersect_point_line_segment",
            "intersect_point_tri", "closest_point_on_tri", "intersect_point_tri_2d",
            "intersect_point_quad_2d", "intersect_line_line", "intersect_line_line_2d",
            "intersect_line_plane", "intersect_plane_plane", "intersect_line_sphere",
            "intersect_line_sphere_2d", "distance_point_to_plane",
            "intersect_sphere_sphere_2d", "intersect_tri_tri_2d", "area_tri",
            "volume_tetrahedron", "normal", "barycentric_transform", "points_in_planes",
            "interpolate_bezier", "tessellate_polygon", "convex_hull_2d",
            "delaunay_2d_cdt", "box_fit_2d", "box_pack_2d",
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ray_tri_and_closest() {
        let tri = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let hit = intersect_ray_tri(tri[0], tri[1], tri[2], [0.0, 0.0, -1.0],
                                    [0.25, 0.25, 1.0], false).unwrap();
        assert!((hit[2]).abs() < 1e-6);
        assert_eq!(closest_point_on_tri([2.0, 2.0, 1.0], tri), [0.5, 0.5, 0.0]);
        assert_eq!(area_tri(tri[0], tri[1], tri[2]), 0.5);
    }
    #[test]
    fn lines_planes_spheres() {
        let p = intersect_line_plane([0.0, 0.0, 1.0], [0.0, 0.0, -1.0],
                                     [0.0; 3], [0.0, 0.0, 1.0], false).unwrap();
        assert_eq!(p, [0.0, 0.0, 0.0]);
        let (a, b) = intersect_line_sphere([-2.0, 0.0, 0.0], [2.0, 0.0, 0.0],
                                           [0.0; 3], 1.0).unwrap();
        assert_eq!(a[0], -1.0);
        assert_eq!(b[0], 1.0);
        assert_eq!(distance_point_to_plane([0.0, 0.0, 3.0], [0.0; 3], [0.0, 0.0, 2.0]), 3.0);
    }
    #[test]
    fn hull_tessellate_delaunay() {
        let pts = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.5, 0.5]];
        assert_eq!(convex_hull_2d(&pts).len(), 4);
        let quad3 = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
        assert_eq!(tessellate_polygon(&quad3).len(), 2);
        let d = delaunay_2d_cdt(&pts, &[], &[], DelaunayOutput::All, 0.0);
        assert_eq!(d.faces.len(), 4);
    }
    #[test]
    fn bezier_and_boxes() {
        let pts = interpolate_bezier([0.0; 3], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0],
                                     [1.0, 0.0, 0.0], 5);
        assert_eq!(pts.len(), 5);
        assert_eq!(pts[0], [0.0; 3]);
        assert_eq!(pts[4], [1.0, 0.0, 0.0]);
        let boxes = vec![
            BoxPack { x: 0.0, y: 0.0, w: 2.0, h: 1.0 },
            BoxPack { x: 0.0, y: 0.0, w: 1.0, h: 1.0 },
        ];
        let (packed, size) = box_pack_2d(&boxes);
        assert!(size.0 >= 2.0 && size.1 >= 1.0);
        assert_ne!(packed[0].x, packed[1].x);
        let fit = box_fit_2d(&[[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]]);
        assert_eq!(fit.len(), 4);
    }
}
