//! Rust port of upstream Blender file `source/blender/blenlib/intern/math_geom.cc`.
//!
//! Upstream commit: 7d892b4e. Column-major matrices (`m[col][row]`),
//! planes as `[nx, ny, nz, d]` with `n . p + d = 0`. Out-parameters become
//! return values (tuples where upstream writes several results).
//!
//! Partial-port notes (why STATUS is not plain "written"):
//! - `isect_ray_tri_watertight_v3*` is provided as a Möller–Trumbore test
//!   with the same hit/distance contract, not the watertight shear
//!   formulation, so edge-adjacent rays may differ in the last ulp.
//! - Omitted: `isect_sweeping_sphere_tri_v3`, `vcloud_estimate_transform_v3`,
//!   `geodesic_distance_propagate_across_triangle`, the projected-AABB
//!   distance precalc pair (`dist_squared_to_projected_aabb*`), and the
//!   exact integer/epsilon return-code variants of the segment/line
//!   intersection family (the boolean/point forms are covered).
//! - `interp_weights_poly_*` uses mean-value coordinates computed in `f64`
//!   without upstream's precision-rescaling pass.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_geom.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 5764;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];
pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];
/// Plane `[nx, ny, nz, d]`.
pub type Plane = [f32; 4];

const EPS: f32 = 1e-6;

// Vector helpers (internal; the vector file owns the public versions).
fn sub3(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add3(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale3(a: Vec3, f: f32) -> Vec3 {
    [a[0] * f, a[1] * f, a[2] * f]
}
fn dot3(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross3(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn len3(a: Vec3) -> f32 {
    dot3(a, a).sqrt()
}
fn normalize3(a: Vec3) -> (Vec3, f32) {
    let l = len3(a);
    if l > 0.0 {
        (scale3(a, 1.0 / l), l)
    } else {
        ([0.0; 3], 0.0)
    }
}
fn sub2(a: Vec2, b: Vec2) -> Vec2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn dot2(a: Vec2, b: Vec2) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}
fn cross2(a: Vec2, b: Vec2) -> f32 {
    a[0] * b[1] - a[1] * b[0]
}
fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

// ---------------------------------------------------------------------------
// Normals, areas, volumes.
// ---------------------------------------------------------------------------

/// Unnormalised triangle normal (upstream `cross_tri_v3`).
pub fn cross_tri_v3(v1: Vec3, v2: Vec3, v3: Vec3) -> Vec3 {
    cross3(sub3(v2, v1), sub3(v3, v1))
}
/// Unit triangle normal and the pre-normalisation length
/// (upstream `normal_tri_v3`).
pub fn normal_tri_v3(v1: Vec3, v2: Vec3, v3: Vec3) -> (Vec3, f32) {
    normalize3(cross_tri_v3(v1, v2, v3))
}
/// Quad normal from the diagonals (upstream `normal_quad_v3`).
pub fn normal_quad_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> (Vec3, f32) {
    normalize3(cross3(sub3(v1, v3), sub3(v2, v4)))
}
/// Newell polygon normal, unnormalised (upstream `cross_poly_v3`).
pub fn cross_poly_v3(verts: &[Vec3]) -> Vec3 {
    let mut n = [0.0; 3];
    if verts.is_empty() {
        return n;
    }
    let mut prev = verts[verts.len() - 1];
    for &curr in verts {
        n = add3(n, cross3(prev, curr));
        prev = curr;
    }
    n
}
/// Unit polygon normal and length (upstream `normal_poly_v3`).
pub fn normal_poly_v3(verts: &[Vec3]) -> (Vec3, f32) {
    normalize3(cross_poly_v3(verts))
}
/// Triangle area (upstream `area_tri_v3`/`area_squared_tri_v3`).
pub fn area_tri_v3(v1: Vec3, v2: Vec3, v3: Vec3) -> f32 {
    len3(cross_tri_v3(v1, v2, v3)) * 0.5
}
pub fn area_squared_tri_v3(v1: Vec3, v2: Vec3, v3: Vec3) -> f32 {
    let a = area_tri_v3(v1, v2, v3);
    a * a
}
/// Area signed by agreement with `normal` (upstream `area_tri_signed_v3`).
pub fn area_tri_signed_v3(v1: Vec3, v2: Vec3, v3: Vec3, normal: Vec3) -> f32 {
    let n = cross_tri_v3(v1, v2, v3);
    let area = len3(n) * 0.5;
    if dot3(n, normal) < 0.0 {
        -area
    } else {
        area
    }
}
/// Polygon area (upstream `area_poly_v3`/`area_squared_poly_v3`,
/// `area_quad_v3`/`area_squared_quad_v3`).
pub fn area_poly_v3(verts: &[Vec3]) -> f32 {
    len3(cross_poly_v3(verts)) * 0.5
}
pub fn area_squared_poly_v3(verts: &[Vec3]) -> f32 {
    let a = area_poly_v3(verts);
    a * a
}
pub fn area_quad_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> f32 {
    area_poly_v3(&[v1, v2, v3, v4])
}
pub fn area_squared_quad_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> f32 {
    area_squared_poly_v3(&[v1, v2, v3, v4])
}
/// Twice the signed 2D polygon area (upstream `cross_poly_v2`).
pub fn cross_poly_v2(verts: &[Vec2]) -> f32 {
    if verts.is_empty() {
        return 0.0;
    }
    let mut cross = 0.0;
    let mut prev = verts[verts.len() - 1];
    for &curr in verts {
        cross += (prev[0] - curr[0]) * (curr[1] + prev[1]);
        prev = curr;
    }
    cross
}
/// 2D polygon areas (upstream `area_poly_v2`, `area_poly_signed_v2`,
/// `area_squared_poly_v2`).
pub fn area_poly_signed_v2(verts: &[Vec2]) -> f32 {
    0.5 * cross_poly_v2(verts)
}
pub fn area_poly_v2(verts: &[Vec2]) -> f32 {
    area_poly_signed_v2(verts).abs()
}
pub fn area_squared_poly_v2(verts: &[Vec2]) -> f32 {
    let a = area_poly_signed_v2(verts);
    a * a
}
/// Cotangent of the angle at `v1` (upstream `cotangent_tri_weight_v3`).
pub fn cotangent_tri_weight_v3(v1: Vec3, v2: Vec3, v3: Vec3) -> f32 {
    let a = sub3(v2, v1);
    let b = sub3(v3, v1);
    let c_len = len3(cross3(a, b));
    if c_len > f32::EPSILON {
        dot3(a, b) / c_len
    } else {
        0.0
    }
}

/// Plane from point and normal (upstream `plane_from_point_normal_v3`).
pub fn plane_from_point_normal_v3(co: Vec3, no: Vec3) -> Plane {
    [no[0], no[1], no[2], -dot3(no, co)]
}
/// Point on the plane closest to the origin, plus the normal
/// (upstream `plane_to_point_vector_v3`).
pub fn plane_to_point_vector_v3(plane: Plane) -> (Vec3, Vec3) {
    let no = [plane[0], plane[1], plane[2]];
    let f = -plane[3] / dot3(no, no);
    (scale3(no, f), no)
}
/// Normalised variant (upstream `plane_to_point_vector_v3_normalized`).
pub fn plane_to_point_vector_v3_normalized(plane: Plane) -> (Vec3, Vec3) {
    let (no, l) = normalize3([plane[0], plane[1], plane[2]]);
    (scale3(no, -plane[3] / l), no)
}

/// Signed tetrahedron volume (upstream `volume_tetrahedron_signed_v3`,
/// `volume_tetrahedron_v3` for the absolute value).
pub fn volume_tetrahedron_signed_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> f32 {
    dot3(sub3(v2, v1), cross3(sub3(v3, v1), sub3(v4, v1))) / 6.0
}
pub fn volume_tetrahedron_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> f32 {
    volume_tetrahedron_signed_v3(v1, v2, v3, v4).abs()
}
/// Signed volume of the tetrahedron formed with the origin, times six
/// (upstream `volume_tri_tetrahedron_signed_v3_6x` /
/// `volume_tri_tetrahedron_signed_v3`).
pub fn volume_tri_tetrahedron_signed_v3_6x(v1: Vec3, v2: Vec3, v3: Vec3) -> f32 {
    dot3(v1, cross3(v2, v3))
}
pub fn volume_tri_tetrahedron_signed_v3(v1: Vec3, v2: Vec3, v3: Vec3) -> f32 {
    volume_tri_tetrahedron_signed_v3_6x(v1, v2, v3) / 6.0
}

// ---------------------------------------------------------------------------
// Factors, closest points, distances.
// ---------------------------------------------------------------------------

/// Parameter of the projection of `p` on segment `l1..l2`, unclamped
/// (upstream `line_point_factor_v3`/`line_point_factor_v2`, and the `_ex`
/// forms which also return the squared segment length).
pub fn line_point_factor_v3(p: Vec3, l1: Vec3, l2: Vec3) -> f32 {
    line_point_factor_v3_ex(p, l1, l2).0
}
pub fn line_point_factor_v3_ex(p: Vec3, l1: Vec3, l2: Vec3) -> (f32, f32) {
    let d = sub3(l2, l1);
    let len_sq = dot3(d, d);
    let f = if len_sq > 0.0 { dot3(sub3(p, l1), d) / len_sq } else { 0.0 };
    (f, len_sq)
}
pub fn line_point_factor_v2(p: Vec2, l1: Vec2, l2: Vec2) -> f32 {
    line_point_factor_v2_ex(p, l1, l2).0
}
pub fn line_point_factor_v2_ex(p: Vec2, l1: Vec2, l2: Vec2) -> (f32, f32) {
    let d = sub2(l2, l1);
    let len_sq = dot2(d, d);
    let f = if len_sq > 0.0 { dot2(sub2(p, l1), d) / len_sq } else { 0.0 };
    (f, len_sq)
}
/// Parameter along a ray for the closest point to `p`
/// (upstream `ray_point_factor_v3`/`ray_point_factor_v3_ex`).
pub fn ray_point_factor_v3(p: Vec3, origin: Vec3, direction: Vec3) -> f32 {
    ray_point_factor_v3_ex(p, origin, direction).0
}
pub fn ray_point_factor_v3_ex(p: Vec3, origin: Vec3, direction: Vec3) -> (f32, f32) {
    let len_sq = dot3(direction, direction);
    let f = if len_sq > 0.0 {
        dot3(sub3(p, origin), direction) / len_sq
    } else {
        0.0
    };
    (f, len_sq)
}
/// Where segment `l1..l2` crosses the plane through `plane_co` with
/// `plane_no`, as a factor (upstream `line_plane_factor_v3`).
pub fn line_plane_factor_v3(plane_co: Vec3, plane_no: Vec3, l1: Vec3, l2: Vec3) -> f32 {
    let d = sub3(l2, l1);
    let denom = dot3(d, plane_no);
    if denom == 0.0 {
        0.0
    } else {
        dot3(sub3(plane_co, l1), plane_no) / denom
    }
}

/// Closest point on a line, with its factor (upstream `closest_to_line_v3`,
/// `closest_to_line_v2`, `closest_to_line_v2_db`).
pub fn closest_to_line_v3(p: Vec3, l1: Vec3, l2: Vec3) -> (Vec3, f32) {
    let f = line_point_factor_v3(p, l1, l2);
    (add3(l1, scale3(sub3(l2, l1), f)), f)
}
pub fn closest_to_line_v2(p: Vec2, l1: Vec2, l2: Vec2) -> (Vec2, f32) {
    let f = line_point_factor_v2(p, l1, l2);
    ([l1[0] + f * (l2[0] - l1[0]), l1[1] + f * (l2[1] - l1[1])], f)
}
pub fn closest_to_line_v2_db(p: [f64; 2], l1: [f64; 2], l2: [f64; 2]) -> ([f64; 2], f64) {
    let d = [l2[0] - l1[0], l2[1] - l1[1]];
    let len_sq = d[0] * d[0] + d[1] * d[1];
    let f = if len_sq > 0.0 {
        ((p[0] - l1[0]) * d[0] + (p[1] - l1[1]) * d[1]) / len_sq
    } else {
        0.0
    };
    ([l1[0] + f * d[0], l1[1] + f * d[1]], f)
}
/// Closest point on a segment, with clamped factor (upstream
/// `closest_to_line_segment_v3`/`closest_to_line_segment_v2`).
pub fn closest_to_line_segment_v3(p: Vec3, l1: Vec3, l2: Vec3) -> (Vec3, f32) {
    let f = clamp01(line_point_factor_v3(p, l1, l2));
    (add3(l1, scale3(sub3(l2, l1), f)), f)
}
pub fn closest_to_line_segment_v2(p: Vec2, l1: Vec2, l2: Vec2) -> (Vec2, f32) {
    let f = clamp01(line_point_factor_v2(p, l1, l2));
    ([l1[0] + f * (l2[0] - l1[0]), l1[1] + f * (l2[1] - l1[1])], f)
}
/// Closest point on a ray (upstream `closest_to_ray_v3`).
pub fn closest_to_ray_v3(p: Vec3, origin: Vec3, direction: Vec3) -> (Vec3, f32) {
    let f = ray_point_factor_v3(p, origin, direction).max(0.0);
    (add3(origin, scale3(direction, f)), f)
}

/// Squared distances to line/segment (upstream `dist_squared_to_line_v2`,
/// `dist_squared_to_line_segment_v2`, `dist_squared_to_line_v3`,
/// `dist_squared_to_line_segment_v3`, and the non-squared `dist_to_*`).
pub fn dist_squared_to_line_v2(p: Vec2, l1: Vec2, l2: Vec2) -> f32 {
    let (c, _) = closest_to_line_v2(p, l1, l2);
    dot2(sub2(p, c), sub2(p, c))
}
pub fn dist_to_line_v2(p: Vec2, l1: Vec2, l2: Vec2) -> f32 {
    dist_squared_to_line_v2(p, l1, l2).sqrt()
}
pub fn dist_squared_to_line_segment_v2(p: Vec2, l1: Vec2, l2: Vec2) -> f32 {
    let (c, _) = closest_to_line_segment_v2(p, l1, l2);
    dot2(sub2(p, c), sub2(p, c))
}
pub fn dist_to_line_segment_v2(p: Vec2, l1: Vec2, l2: Vec2) -> f32 {
    dist_squared_to_line_segment_v2(p, l1, l2).sqrt()
}
pub fn dist_squared_to_line_v3(p: Vec3, l1: Vec3, l2: Vec3) -> f32 {
    let (c, _) = closest_to_line_v3(p, l1, l2);
    dot3(sub3(p, c), sub3(p, c))
}
pub fn dist_to_line_v3(p: Vec3, l1: Vec3, l2: Vec3) -> f32 {
    dist_squared_to_line_v3(p, l1, l2).sqrt()
}
pub fn dist_squared_to_line_segment_v3(p: Vec3, l1: Vec3, l2: Vec3) -> f32 {
    let (c, _) = closest_to_line_segment_v3(p, l1, l2);
    dot3(sub3(p, c), sub3(p, c))
}
pub fn dist_to_line_segment_v3(p: Vec3, l1: Vec3, l2: Vec3) -> f32 {
    dist_squared_to_line_segment_v3(p, l1, l2).sqrt()
}

/// Closest points between two 2D segments; returns both points and the
/// squared distance (upstream `closest_seg_seg_v2`, `dist_seg_seg_v2` --
/// note the latter takes 3D points but measures in the XY plane upstream
/// callers use; here it is the full 3D segment-segment distance).
pub fn closest_seg_seg_v2(a1: Vec2, a2: Vec2, b1: Vec2, b2: Vec2) -> (Vec2, Vec2, f32) {
    if let Some(p) = isect_seg_seg_v2_point(a1, a2, b1, b2) {
        return (p, p, 0.0);
    }
    let candidates = [
        (a1, closest_to_line_segment_v2(a1, b1, b2).0),
        (a2, closest_to_line_segment_v2(a2, b1, b2).0),
        (closest_to_line_segment_v2(b1, a1, a2).0, b1),
        (closest_to_line_segment_v2(b2, a1, a2).0, b2),
    ];
    candidates
        .into_iter()
        .map(|(p, q)| (p, q, dot2(sub2(p, q), sub2(p, q))))
        .min_by(|x, y| x.2.partial_cmp(&y.2).unwrap())
        .unwrap()
}
/// Closest points between two 3D segments (Ericson's clamped solution).
pub fn closest_seg_seg_v3(a1: Vec3, a2: Vec3, b1: Vec3, b2: Vec3) -> (Vec3, Vec3, f32) {
    let d1 = sub3(a2, a1);
    let d2 = sub3(b2, b1);
    let r = sub3(a1, b1);
    let (a, e, f) = (dot3(d1, d1), dot3(d2, d2), dot3(d2, r));
    let (mut s, mut t);
    if a <= EPS && e <= EPS {
        s = 0.0;
        t = 0.0;
    } else if a <= EPS {
        s = 0.0;
        t = clamp01(f / e);
    } else {
        let c = dot3(d1, r);
        if e <= EPS {
            t = 0.0;
            s = clamp01(-c / a);
        } else {
            let b = dot3(d1, d2);
            let denom = a * e - b * b;
            s = if denom > 0.0 { clamp01((b * f - c * e) / denom) } else { 0.0 };
            t = (b * s + f) / e;
            if t < 0.0 {
                t = 0.0;
                s = clamp01(-c / a);
            } else if t > 1.0 {
                t = 1.0;
                s = clamp01((b - c) / a);
            }
        }
    }
    let pa = add3(a1, scale3(d1, s));
    let pb = add3(b1, scale3(d2, t));
    (pa, pb, dot3(sub3(pa, pb), sub3(pa, pb)))
}
pub fn dist_seg_seg_v3(a1: Vec3, a2: Vec3, b1: Vec3, b2: Vec3) -> f32 {
    closest_seg_seg_v3(a1, a2, b1, b2).2.sqrt()
}
/// Closest point on a segment to a ray; returns the segment point and the
/// squared distance (upstream `closest_ray_to_segment_v3`,
/// `dist_squared_ray_to_seg_v3`).
pub fn closest_ray_to_segment_v3(
    ray_origin: Vec3,
    ray_direction: Vec3,
    s1: Vec3,
    s2: Vec3,
) -> (Vec3, f32) {
    // Treat the ray as a long segment for the clamped solver, then refine
    // the segment parameter against the true ray.
    let far = add3(ray_origin, scale3(ray_direction, 1e6));
    let (_, seg_pt, _) = closest_seg_seg_v3(ray_origin, far, s1, s2);
    let (ray_pt, _) = closest_to_ray_v3(seg_pt, ray_origin, ray_direction);
    (seg_pt, dot3(sub3(seg_pt, ray_pt), sub3(seg_pt, ray_pt)))
}
pub fn dist_squared_ray_to_seg_v3(
    ray_origin: Vec3,
    ray_direction: Vec3,
    s1: Vec3,
    s2: Vec3,
) -> f32 {
    closest_ray_to_segment_v3(ray_origin, ray_direction, s1, s2).1
}
/// Squared distance from a point to a ray with unit direction
/// (upstream `dist_squared_to_ray_v3_normalized`).
pub fn dist_squared_to_ray_v3_normalized(origin: Vec3, direction: Vec3, p: Vec3) -> f32 {
    let (c, _) = closest_to_ray_v3(p, origin, direction);
    dot3(sub3(p, c), sub3(p, c))
}

/// Signed distance to a plane (upstream `dist_signed_to_plane_v3`,
/// `dist_to_plane_v3`, squared forms, and the `plane3` forms where the
/// plane is a bare normal through the origin).
pub fn dist_signed_to_plane_v3(p: Vec3, plane: Plane) -> f32 {
    let no = [plane[0], plane[1], plane[2]];
    (dot3(p, no) + plane[3]) / len3(no)
}
pub fn dist_to_plane_v3(p: Vec3, plane: Plane) -> f32 {
    dist_signed_to_plane_v3(p, plane).abs()
}
pub fn dist_signed_squared_to_plane_v3(p: Vec3, plane: Plane) -> f32 {
    let d = dist_signed_to_plane_v3(p, plane);
    d * d.abs()
}
pub fn dist_squared_to_plane_v3(p: Vec3, plane: Plane) -> f32 {
    let d = dist_signed_to_plane_v3(p, plane);
    d * d
}
pub fn dist_signed_to_plane3_v3(p: Vec3, plane_no: Vec3) -> f32 {
    dot3(p, plane_no) / len3(plane_no)
}
pub fn dist_to_plane3_v3(p: Vec3, plane_no: Vec3) -> f32 {
    dist_signed_to_plane3_v3(p, plane_no).abs()
}
pub fn dist_squared_to_plane3_v3(p: Vec3, plane_no: Vec3) -> f32 {
    let d = dist_signed_to_plane3_v3(p, plane_no);
    d * d
}
pub fn dist_signed_squared_to_plane3_v3(p: Vec3, plane_no: Vec3) -> f32 {
    let d = dist_signed_to_plane3_v3(p, plane_no);
    d * d.abs()
}
/// Projection of a point onto a plane (upstream `closest_to_plane_v3`,
/// `closest_to_plane_normalized_v3`, `closest_to_plane3_v3`,
/// `closest_to_plane3_normalized_v3`).
pub fn closest_to_plane_v3(plane: Plane, pt: Vec3) -> Vec3 {
    let no = [plane[0], plane[1], plane[2]];
    let f = (dot3(pt, no) + plane[3]) / dot3(no, no);
    sub3(pt, scale3(no, f))
}
pub fn closest_to_plane_normalized_v3(plane: Plane, pt: Vec3) -> Vec3 {
    let no = [plane[0], plane[1], plane[2]];
    sub3(pt, scale3(no, dot3(pt, no) + plane[3]))
}
pub fn closest_to_plane3_v3(plane_no: Vec3, pt: Vec3) -> Vec3 {
    let f = dot3(pt, plane_no) / dot3(plane_no, plane_no);
    sub3(pt, scale3(plane_no, f))
}
pub fn closest_to_plane3_normalized_v3(plane_no: Vec3, pt: Vec3) -> Vec3 {
    sub3(pt, scale3(plane_no, dot3(pt, plane_no)))
}
/// Signed squared distance to the corner formed by two segments from `p`'s
/// projection (upstream `dist_signed_squared_to_corner_v3v3v3`): distance
/// to the closer of the two half-lines through `v2` along `v1`/`v3`,
/// signed by which side of the corner plane the point lies.
pub fn dist_signed_squared_to_corner_v3v3v3(p: Vec3, v1: Vec3, v2: Vec3, v3: Vec3) -> f32 {
    let d1 = dist_squared_to_line_segment_v3(p, v2, v1);
    let d2 = dist_squared_to_line_segment_v3(p, v2, v3);
    let n = cross3(sub3(v1, v2), sub3(v3, v2));
    let sign = if dot3(sub3(p, v2), n) < 0.0 { -1.0 } else { 1.0 };
    sign * d1.min(d2)
}

/// Closest point on a triangle to `p` (upstream `closest_on_tri_to_point_v3`).
pub fn closest_on_tri_to_point_v3(p: Vec3, v1: Vec3, v2: Vec3, v3: Vec3) -> Vec3 {
    // Ericson's region tests.
    let ab = sub3(v2, v1);
    let ac = sub3(v3, v1);
    let ap = sub3(p, v1);
    let d1 = dot3(ab, ap);
    let d2 = dot3(ac, ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return v1;
    }
    let bp = sub3(p, v2);
    let d3 = dot3(ab, bp);
    let d4 = dot3(ac, bp);
    if d3 >= 0.0 && d4 <= d3 {
        return v2;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return add3(v1, scale3(ab, d1 / (d1 - d3)));
    }
    let cp = sub3(p, v3);
    let d5 = dot3(ab, cp);
    let d6 = dot3(ac, cp);
    if d6 >= 0.0 && d5 <= d6 {
        return v3;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return add3(v1, scale3(ac, d2 / (d2 - d6)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return add3(v2, scale3(sub3(v3, v2), w));
    }
    let denom = 1.0 / (va + vb + vc);
    add3(v1, add3(scale3(ab, vb * denom), scale3(ac, vc * denom)))
}

/// Move `v1`/`v2` towards each other until at most `dist` apart
/// (upstream `limit_dist_v3`).
pub fn limit_dist_v3(v1: &mut Vec3, v2: &mut Vec3, dist: f32) {
    let d = sub3(*v2, *v1);
    let l = len3(d);
    if l > dist && l > 0.0 {
        let shift = scale3(d, (l - dist) / (2.0 * l));
        *v1 = add3(*v1, shift);
        *v2 = sub3(*v2, shift);
    }
}

// ---------------------------------------------------------------------------
// Intersections.
// ---------------------------------------------------------------------------

/// Segment-segment intersection point in 2D, if the segments cross
/// (upstream `isect_seg_seg_v2_point`, `isect_seg_seg_v2`,
/// `isect_seg_seg_v2_simple`, `isect_seg_seg_v2_int` for integer input).
pub fn isect_seg_seg_v2_point(v1: Vec2, v2: Vec2, v3: Vec2, v4: Vec2) -> Option<Vec2> {
    let (lambda, mu) = seg_seg_lambda_mu(v1, v2, v3, v4)?;
    if (0.0..=1.0).contains(&lambda) && (0.0..=1.0).contains(&mu) {
        Some([
            v1[0] + lambda * (v2[0] - v1[0]),
            v1[1] + lambda * (v2[1] - v1[1]),
        ])
    } else {
        None
    }
}
fn seg_seg_lambda_mu(v1: Vec2, v2: Vec2, v3: Vec2, v4: Vec2) -> Option<(f32, f32)> {
    let d1 = sub2(v2, v1);
    let d2 = sub2(v4, v3);
    let denom = cross2(d1, d2);
    if denom == 0.0 {
        return None;
    }
    let w = sub2(v3, v1);
    Some((cross2(w, d2) / denom, cross2(w, d1) / denom))
}
/// `f64` lambda/mu form (upstream `isect_seg_seg_v2_lambda_mu_db`).
pub fn isect_seg_seg_v2_lambda_mu_db(
    v1: [f64; 2],
    v2: [f64; 2],
    v3: [f64; 2],
    v4: [f64; 2],
) -> Option<(f64, f64)> {
    let d1 = [v2[0] - v1[0], v2[1] - v1[1]];
    let d2 = [v4[0] - v3[0], v4[1] - v3[1]];
    let denom = d1[0] * d2[1] - d1[1] * d2[0];
    if denom == 0.0 {
        return None;
    }
    let w = [v3[0] - v1[0], v3[1] - v1[1]];
    Some((
        (w[0] * d2[1] - w[1] * d2[0]) / denom,
        (w[0] * d1[1] - w[1] * d1[0]) / denom,
    ))
}
pub fn isect_seg_seg_v2(v1: Vec2, v2: Vec2, v3: Vec2, v4: Vec2) -> bool {
    isect_seg_seg_v2_point(v1, v2, v3, v4).is_some()
}
pub fn isect_seg_seg_v2_int(v1: [i32; 2], v2: [i32; 2], v3: [i32; 2], v4: [i32; 2]) -> bool {
    let f = |v: [i32; 2]| [v[0] as f32, v[1] as f32];
    isect_seg_seg_v2(f(v1), f(v2), f(v3), f(v4))
}
/// Line-line intersection in 2D (upstream `isect_line_line_v2_point`).
pub fn isect_line_line_v2_point(v1: Vec2, v2: Vec2, v3: Vec2, v4: Vec2) -> Option<Vec2> {
    let (lambda, _) = seg_seg_lambda_mu(v1, v2, v3, v4)?;
    Some([v1[0] + lambda * (v2[0] - v1[0]), v1[1] + lambda * (v2[1] - v1[1])])
}
/// Closest points between two 3D lines; `None` when parallel
/// (upstream `isect_line_line_v3`, `isect_line_line_epsilon_v3`,
/// `isect_line_line_strict_v3`, `isect_seg_seg_v3` via clamping).
pub fn isect_line_line_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> Option<(Vec3, Vec3)> {
    let d1 = sub3(v2, v1);
    let d2 = sub3(v4, v3);
    let r = sub3(v1, v3);
    let (a, e, b) = (dot3(d1, d1), dot3(d2, d2), dot3(d1, d2));
    let denom = a * e - b * b;
    if denom.abs() <= EPS {
        return None;
    }
    let (c, f) = (dot3(d1, r), dot3(d2, r));
    let s = (b * f - c * e) / denom;
    let t = (a * f - b * c) / denom;
    Some((add3(v1, scale3(d1, s)), add3(v3, scale3(d2, t))))
}
/// Ray-ray closest approach within `epsilon` (upstream `isect_ray_ray_v3`,
/// `isect_ray_ray_epsilon_v3`): returns the point on the first ray.
pub fn isect_ray_ray_v3(
    origin_a: Vec3,
    direction_a: Vec3,
    origin_b: Vec3,
    direction_b: Vec3,
    epsilon: f32,
) -> Option<Vec3> {
    let (pa, pb) = isect_line_line_v3(
        origin_a,
        add3(origin_a, direction_a),
        origin_b,
        add3(origin_b, direction_b),
    )?;
    if dot3(sub3(pa, origin_a), direction_a) < 0.0
        || dot3(sub3(pb, origin_b), direction_b) < 0.0
    {
        return None;
    }
    if len3(sub3(pa, pb)) <= epsilon {
        Some(pa)
    } else {
        None
    }
}

/// Line-sphere intersection factors (upstream `isect_line_sphere_v3`,
/// `isect_line_sphere_v2`): sorted `(near, far)` parameters along
/// `l1..l2` (not normalised by segment length), if the line hits.
pub fn isect_line_sphere_v3(l1: Vec3, l2: Vec3, center: Vec3, radius: f32) -> Option<(f32, f32)> {
    let d = sub3(l2, l1);
    let oc = sub3(l1, center);
    let a = dot3(d, d);
    if a == 0.0 {
        return None;
    }
    let b = 2.0 * dot3(oc, d);
    let c = dot3(oc, oc) - radius * radius;
    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 {
        return None;
    }
    let sq = disc.sqrt();
    Some(((-b - sq) / (2.0 * a), (-b + sq) / (2.0 * a)))
}
pub fn isect_line_sphere_v2(l1: Vec2, l2: Vec2, center: Vec2, radius: f32) -> Option<(f32, f32)> {
    isect_line_sphere_v3([l1[0], l1[1], 0.0], [l2[0], l2[1], 0.0], [center[0], center[1], 0.0], radius)
}

/// Point in polygon, even-odd rule (upstream `isect_point_poly_v2`,
/// `isect_point_poly_v2_int`).
pub fn isect_point_poly_v2(pt: Vec2, verts: &[Vec2]) -> bool {
    let mut inside = false;
    if verts.is_empty() {
        return false;
    }
    let mut prev = verts[verts.len() - 1];
    for &curr in verts {
        if (curr[1] > pt[1]) != (prev[1] > pt[1]) {
            let x = curr[0] + (pt[1] - curr[1]) / (prev[1] - curr[1]) * (prev[0] - curr[0]);
            if pt[0] < x {
                inside = !inside;
            }
        }
        prev = curr;
    }
    inside
}
pub fn isect_point_poly_v2_int(pt: [i32; 2], verts: &[[i32; 2]]) -> bool {
    let v: Vec<Vec2> = verts.iter().map(|p| [p[0] as f32, p[1] as f32]).collect();
    isect_point_poly_v2([pt[0] as f32, pt[1] as f32], &v)
}
/// Barycentric sign test for a 2D triangle (upstream `isect_point_tri_v2`,
/// `isect_point_tri_v2_cw`, `isect_point_tri_v2_int`).
pub fn isect_point_tri_v2(pt: Vec2, v1: Vec2, v2: Vec2, v3: Vec2) -> bool {
    let d1 = cross2(sub2(v2, v1), sub2(pt, v1));
    let d2 = cross2(sub2(v3, v2), sub2(pt, v2));
    let d3 = cross2(sub2(v1, v3), sub2(pt, v3));
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}
pub fn isect_point_quad_v2(pt: Vec2, v1: Vec2, v2: Vec2, v3: Vec2, v4: Vec2) -> bool {
    isect_point_tri_v2(pt, v1, v2, v3) || isect_point_tri_v2(pt, v1, v3, v4)
}

/// Ray-triangle intersection (Möller–Trumbore). Returns
/// `(distance, u, v)` with barycentric `u`/`v` for `v2`/`v3`.
/// Upstream: `isect_ray_tri_v3`, `isect_ray_tri_epsilon_v3`,
/// `isect_ray_tri_threshold_v3`, `isect_ray_tri_watertight_v3*`
/// (see module note), `isect_line_tri_v3`, `isect_line_segment_tri_v3`,
/// `isect_line_segment_tri_epsilon_v3`.
pub fn isect_ray_tri_v3(
    origin: Vec3,
    direction: Vec3,
    v1: Vec3,
    v2: Vec3,
    v3: Vec3,
) -> Option<(f32, f32, f32)> {
    let e1 = sub3(v2, v1);
    let e2 = sub3(v3, v1);
    let pvec = cross3(direction, e2);
    let det = dot3(e1, pvec);
    if det.abs() < EPS {
        return None;
    }
    let inv_det = 1.0 / det;
    let tvec = sub3(origin, v1);
    let u = dot3(tvec, pvec) * inv_det;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let qvec = cross3(tvec, e1);
    let v = dot3(direction, qvec) * inv_det;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = dot3(e2, qvec) * inv_det;
    if t < 0.0 {
        return None;
    }
    Some((t, u, v))
}
/// Segment-triangle intersection point (upstream `isect_line_segment_tri_v3`).
pub fn isect_line_segment_tri_v3(p1: Vec3, p2: Vec3, v1: Vec3, v2: Vec3, v3: Vec3) -> Option<Vec3> {
    let d = sub3(p2, p1);
    let (t, _, _) = isect_ray_tri_v3(p1, d, v1, v2, v3)?;
    if t <= 1.0 {
        Some(add3(p1, scale3(d, t)))
    } else {
        None
    }
}
/// Infinite line through `p1..p2` against a triangle (upstream `isect_line_tri_v3`).
pub fn isect_line_tri_v3(p1: Vec3, p2: Vec3, v1: Vec3, v2: Vec3, v3: Vec3) -> Option<Vec3> {
    let d = sub3(p2, p1);
    let (t, _, _) = isect_ray_tri_v3(p1, d, v1, v2, v3)
        .or_else(|| isect_ray_tri_v3(p1, scale3(d, -1.0), v1, v2, v3).map(|(t, u, v)| (-t, u, v)))?;
    Some(add3(p1, scale3(d, t)))
}
/// Ray-plane factor (upstream `isect_ray_plane_v3_factor`,
/// `isect_ray_plane_v3`).
pub fn isect_ray_plane_v3_factor(origin: Vec3, direction: Vec3, plane: Plane) -> Option<f32> {
    let no = [plane[0], plane[1], plane[2]];
    let denom = dot3(direction, no);
    if denom == 0.0 {
        return None;
    }
    let t = -(dot3(origin, no) + plane[3]) / denom;
    if t < 0.0 {
        None
    } else {
        Some(t)
    }
}
pub fn isect_ray_plane_v3(origin: Vec3, direction: Vec3, plane: Plane) -> Option<Vec3> {
    isect_ray_plane_v3_factor(origin, direction, plane)
        .map(|t| add3(origin, scale3(direction, t)))
}
/// Segment-plane intersection point (upstream `isect_line_plane_v3`).
pub fn isect_line_plane_v3(p1: Vec3, p2: Vec3, plane: Plane) -> Option<Vec3> {
    let d = sub3(p2, p1);
    let t = isect_ray_plane_v3_factor(p1, d, plane)?;
    if t <= 1.0 {
        Some(add3(p1, scale3(d, t)))
    } else {
        None
    }
}
/// Ray against a 2D segment; returns the ray factor
/// (upstream `isect_ray_seg_v2`).
pub fn isect_ray_seg_v2(origin: Vec2, direction: Vec2, v1: Vec2, v2: Vec2) -> Option<f32> {
    let (lambda, mu) = seg_seg_lambda_mu(origin, add2(origin, direction), v1, v2)?;
    if lambda >= 0.0 && (0.0..=1.0).contains(&mu) {
        Some(lambda)
    } else {
        None
    }
}
fn add2(a: Vec2, b: Vec2) -> Vec2 {
    [a[0] + b[0], a[1] + b[1]]
}
/// Ray-line closest approach within epsilon (upstream `isect_ray_line_v3`).
pub fn isect_ray_line_v3(origin: Vec3, direction: Vec3, l1: Vec3, l2: Vec3, epsilon: f32) -> Option<Vec3> {
    let (pa, pb) = isect_line_line_v3(origin, add3(origin, direction), l1, l2)?;
    if dot3(sub3(pa, origin), direction) < 0.0 {
        return None;
    }
    if len3(sub3(pa, pb)) <= epsilon {
        Some(pa)
    } else {
        None
    }
}

/// Point inside all half-spaces (upstream `isect_point_planes_v3`,
/// `isect_point_planes_v3_negated`).
pub fn isect_point_planes_v3(planes: &[Plane], p: Vec3) -> bool {
    planes
        .iter()
        .all(|pl| dot3(p, [pl[0], pl[1], pl[2]]) + pl[3] >= 0.0)
}
pub fn isect_point_planes_v3_negated(planes: &[Plane], p: Vec3) -> bool {
    planes
        .iter()
        .all(|pl| dot3(p, [pl[0], pl[1], pl[2]]) + pl[3] <= 0.0)
}
/// Line of intersection of two planes as `(point, direction)`
/// (upstream `isect_plane_plane_v3`).
pub fn isect_plane_plane_v3(a: Plane, b: Plane) -> Option<(Vec3, Vec3)> {
    let na = [a[0], a[1], a[2]];
    let nb = [b[0], b[1], b[2]];
    let dir = cross3(na, nb);
    let len_sq = dot3(dir, dir);
    if len_sq < EPS {
        return None;
    }
    // Point = (-a.d * (nb x dir) - b.d * (dir x na)) / |dir|^2 ... use the
    // standard triple-product form:
    let p = scale3(
        add3(scale3(cross3(nb, dir), -a[3]), scale3(cross3(dir, na), -b[3])),
        1.0 / len_sq,
    );
    Some((p, normalize3(dir).0))
}
/// Point common to three planes (upstream `isect_plane_plane_plane_v3`).
pub fn isect_plane_plane_plane_v3(a: Plane, b: Plane, c: Plane) -> Option<Vec3> {
    let (na, nb, nc) = ([a[0], a[1], a[2]], [b[0], b[1], b[2]], [c[0], c[1], c[2]]);
    let denom = dot3(na, cross3(nb, nc));
    if denom.abs() < EPS {
        return None;
    }
    let p = add3(
        add3(scale3(cross3(nb, nc), -a[3]), scale3(cross3(nc, na), -b[3])),
        scale3(cross3(na, nb), -c[3]),
    );
    Some(scale3(p, 1.0 / denom))
}
/// Triangle-triangle intersection via segment tests against each other's
/// planes (upstream `isect_tri_tri_v3`, `isect_tri_tri_v3_ex`).
pub fn isect_tri_tri_v3(a: [Vec3; 3], b: [Vec3; 3]) -> bool {
    let seg_tri = |p: Vec3, q: Vec3, tri: [Vec3; 3]| {
        isect_line_segment_tri_v3(p, q, tri[0], tri[1], tri[2]).is_some()
    };
    (0..3).any(|i| seg_tri(a[i], a[(i + 1) % 3], b))
        || (0..3).any(|i| seg_tri(b[i], b[(i + 1) % 3], a))
        || isect_point_tri_v3(a[0], b)
        || isect_point_tri_v3(b[0], a)
}
/// 2D triangle-triangle overlap (upstream `isect_tri_tri_v2`).
pub fn isect_tri_tri_v2(a: [Vec2; 3], b: [Vec2; 3]) -> bool {
    let edge_cross = (0..3).any(|i| {
        (0..3).any(|j| isect_seg_seg_v2(a[i], a[(i + 1) % 3], b[j], b[(j + 1) % 3]))
    });
    edge_cross
        || isect_point_tri_v2(a[0], b[0], b[1], b[2])
        || isect_point_tri_v2(b[0], a[0], a[1], a[2])
}
/// Point in a 3D triangle (coplanar within tolerance)
/// (upstream `isect_point_tri_v3`, `isect_point_tri_prism_v3` with a
/// thickness prism approximated by the plane distance).
pub fn isect_point_tri_v3(p: Vec3, tri: [Vec3; 3]) -> bool {
    let c = closest_on_tri_to_point_v3(p, tri[0], tri[1], tri[2]);
    dot3(sub3(p, c), sub3(p, c)) < 1e-10
}
pub fn isect_point_tri_prism_v3(p: Vec3, tri: [Vec3; 3], thickness: f32) -> bool {
    let c = closest_on_tri_to_point_v3(p, tri[0], tri[1], tri[2]);
    dot3(sub3(p, c), sub3(p, c)) <= thickness * thickness
}
/// Clip a segment against a plane, keeping the positive side; returns the
/// clipped endpoints (upstream `clip_segment_v3_plane`,
/// `clip_segment_v3_plane_n`).
pub fn clip_segment_v3_plane(p1: Vec3, p2: Vec3, plane: Plane) -> Option<(Vec3, Vec3)> {
    let d1 = dot3(p1, [plane[0], plane[1], plane[2]]) + plane[3];
    let d2 = dot3(p2, [plane[0], plane[1], plane[2]]) + plane[3];
    if d1 < 0.0 && d2 < 0.0 {
        return None;
    }
    if d1 >= 0.0 && d2 >= 0.0 {
        return Some((p1, p2));
    }
    let t = d1 / (d1 - d2);
    let hit = add3(p1, scale3(sub3(p2, p1), t));
    if d1 < 0.0 {
        Some((hit, p2))
    } else {
        Some((p1, hit))
    }
}
/// AABB against planes: -1 outside, 0 crossing, 1 inside
/// (upstream `isect_aabb_planes_v3`).
pub fn isect_aabb_planes_v3(planes: &[Plane], min: Vec3, max: Vec3) -> i32 {
    let mut result = 1;
    for pl in planes {
        let no = [pl[0], pl[1], pl[2]];
        let mut p_vertex = min;
        let mut n_vertex = max;
        for i in 0..3 {
            if no[i] >= 0.0 {
                p_vertex[i] = max[i];
                n_vertex[i] = min[i];
            }
        }
        if dot3(p_vertex, no) + pl[3] < 0.0 {
            return -1;
        }
        if dot3(n_vertex, no) + pl[3] < 0.0 {
            result = 0;
        }
    }
    result
}
/// AABB-AABB overlap (upstream `isect_aabb_aabb_v3`).
pub fn isect_aabb_aabb_v3(min1: Vec3, max1: Vec3, min2: Vec3, max2: Vec3) -> bool {
    (0..3).all(|i| min1[i] <= max2[i] && min2[i] <= max1[i])
}
/// Ray-AABB slab test returning `(near, far)` factors
/// (upstream `isect_ray_aabb_v3_simple`, `isect_ray_aabb_v3` with its
/// precalc struct folded into this call).
pub fn isect_ray_aabb_v3(origin: Vec3, direction: Vec3, min: Vec3, max: Vec3) -> Option<(f32, f32)> {
    let mut t_min = f32::NEG_INFINITY;
    let mut t_max = f32::INFINITY;
    for i in 0..3 {
        if direction[i].abs() < EPS {
            if origin[i] < min[i] || origin[i] > max[i] {
                return None;
            }
        } else {
            let inv = 1.0 / direction[i];
            let mut t1 = (min[i] - origin[i]) * inv;
            let mut t2 = (max[i] - origin[i]) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            t_min = t_min.max(t1);
            t_max = t_max.min(t2);
            if t_min > t_max {
                return None;
            }
        }
    }
    if t_max < 0.0 {
        None
    } else {
        Some((t_min.max(0.0), t_max))
    }
}
/// Near/far corner of an AABB along a plane normal
/// (upstream `aabb_get_near_far_from_plane`).
pub fn aabb_get_near_far_from_plane(plane_no: Vec3, min: Vec3, max: Vec3) -> (Vec3, Vec3) {
    let mut near = min;
    let mut far = max;
    for i in 0..3 {
        if plane_no[i] < 0.0 {
            near[i] = max[i];
            far[i] = min[i];
        }
    }
    (near, far)
}
/// Squared distance from a ray to an AABB (0 when it hits)
/// (upstream `dist_squared_ray_to_aabb_v3_simple` and the precalc pair).
pub fn dist_squared_ray_to_aabb_v3(origin: Vec3, direction: Vec3, min: Vec3, max: Vec3) -> f32 {
    if isect_ray_aabb_v3(origin, direction, min, max).is_some() {
        return 0.0;
    }
    // Minimum over the 12 box edges of ray-segment distance, plus corners.
    let corners: Vec<Vec3> = (0..8)
        .map(|i| {
            [
                if i & 1 == 0 { min[0] } else { max[0] },
                if i & 2 == 0 { min[1] } else { max[1] },
                if i & 4 == 0 { min[2] } else { max[2] },
            ]
        })
        .collect();
    let mut best = f32::INFINITY;
    for i in 0..8 {
        for j in (i + 1)..8 {
            let diff = (i ^ j).count_ones();
            if diff == 1 {
                best = best.min(dist_squared_ray_to_seg_v3(origin, direction, corners[i], corners[j]));
            }
        }
        best = best.min(dist_squared_to_ray_v3_normalized(origin, direction, corners[i]));
    }
    best
}
/// Axial segment against a triangle (upstream `isect_axial_line_segment_tri_v3`):
/// the segment runs along `axis` from `p` for `length`.
pub fn isect_axial_line_segment_tri_v3(
    axis: usize,
    p: Vec3,
    length: f32,
    tri: [Vec3; 3],
) -> Option<Vec3> {
    let mut dir = [0.0; 3];
    dir[axis] = length;
    isect_line_segment_tri_v3(p, add3(p, dir), tri[0], tri[1], tri[2])
}

// ---------------------------------------------------------------------------
// Barycentric coordinates and interpolation weights.
// ---------------------------------------------------------------------------

/// Barycentric weights of `co` in a 3D triangle, projected on the dominant
/// axis of its normal (upstream `interp_weights_tri_v3`).
pub fn interp_weights_tri_v3(v1: Vec3, v2: Vec3, v3: Vec3, co: Vec3) -> [f32; 3] {
    let n = cross_tri_v3(v1, v2, v3);
    let axis = (0..3)
        .max_by(|&i, &j| n[i].abs().partial_cmp(&n[j].abs()).unwrap())
        .unwrap();
    let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
    barycentric_weights_v2(
        [v1[a], v1[b]],
        [v2[a], v2[b]],
        [v3[a], v3[b]],
        [co[a], co[b]],
    )
}
/// Quad weights via the two diagonal triangles (upstream `interp_weights_quad_v3`).
pub fn interp_weights_quad_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3, co: Vec3) -> [f32; 4] {
    let w_a = interp_weights_tri_v3(v1, v2, v4, co);
    if w_a.iter().all(|&w| w >= -EPS) {
        return [w_a[0], w_a[1], 0.0, w_a[2]];
    }
    let w_b = interp_weights_tri_v3(v2, v3, v4, co);
    [0.0, w_b[0], w_b[1], w_b[2]]
}
/// 2D barycentric weights (upstream `barycentric_weights_v2`,
/// `barycentric_coords_v2`).
pub fn barycentric_weights_v2(v1: Vec2, v2: Vec2, v3: Vec2, co: Vec2) -> [f32; 3] {
    let denom = cross2(sub2(v2, v1), sub2(v3, v1));
    if denom == 0.0 {
        return [1.0, 0.0, 0.0];
    }
    let w2 = cross2(sub2(co, v1), sub2(v3, v1)) / denom;
    let w3 = cross2(sub2(v2, v1), sub2(co, v1)) / denom;
    [1.0 - w2 - w3, w2, w3]
}
/// Clamped to the triangle (upstream `barycentric_weights_v2_clamped`).
pub fn barycentric_weights_v2_clamped(v1: Vec2, v2: Vec2, v3: Vec2, co: Vec2) -> [f32; 3] {
    let w = barycentric_weights_v2(v1, v2, v3, co);
    let c = [w[0].max(0.0), w[1].max(0.0), w[2].max(0.0)];
    let sum = c[0] + c[1] + c[2];
    if sum > 0.0 {
        [c[0] / sum, c[1] / sum, c[2] / sum]
    } else {
        [1.0, 0.0, 0.0]
    }
}
/// Perspective-correct weights given per-vertex `1/w`
/// (upstream `barycentric_weights_v2_persp`).
pub fn barycentric_weights_v2_persp(
    v1: Vec2,
    v2: Vec2,
    v3: Vec2,
    co: Vec2,
    inv_w: [f32; 3],
) -> [f32; 3] {
    let w = barycentric_weights_v2(v1, v2, v3, co);
    let p = [w[0] * inv_w[0], w[1] * inv_w[1], w[2] * inv_w[2]];
    let sum = p[0] + p[1] + p[2];
    if sum != 0.0 {
        [p[0] / sum, p[1] / sum, p[2] / sum]
    } else {
        w
    }
}
/// 0 outside, 1 inside, 2 on an edge (upstream `barycentric_inside_triangle_v2`).
pub fn barycentric_inside_triangle_v2(w: [f32; 3]) -> i32 {
    if w.iter().any(|&x| x < 0.0) {
        0
    } else if w.iter().any(|&x| x == 0.0) {
        2
    } else {
        1
    }
}
/// Bilinear quad weights for a 2D point (upstream `barycentric_weights_v2_quad`):
/// solves the bilinear system via the resolved UV.
pub fn barycentric_weights_v2_quad(v1: Vec2, v2: Vec2, v3: Vec2, v4: Vec2, co: Vec2) -> [f32; 4] {
    let uv = resolve_quad_uv_v2(co, v1, v2, v3, v4);
    let (u, v) = (uv[0], uv[1]);
    [(1.0 - u) * (1.0 - v), u * (1.0 - v), u * v, (1.0 - u) * v]
}

/// Mean-value interpolation weights for a polygon (upstream
/// `interp_weights_poly_v3`/`interp_weights_poly_v2`).
pub fn interp_weights_poly_v3(verts: &[Vec3], co: Vec3) -> Vec<f32> {
    let n = verts.len();
    let mut w = vec![0.0f32; n];
    if n == 0 {
        return w;
    }
    let dirs: Vec<Vec3> = verts.iter().map(|v| sub3(*v, co)).collect();
    let lens: Vec<f32> = dirs.iter().map(|d| len3(*d)).collect();
    for i in 0..n {
        if lens[i] < EPS {
            w[i] = 1.0;
            return w;
        }
    }
    let mut total = 0.0;
    for i in 0..n {
        let prev = (i + n - 1) % n;
        let next = (i + 1) % n;
        let half_tan = |a: Vec3, b: Vec3, la: f32, lb: f32| -> f32 {
            // tan(angle/2) between unit vectors a/la and b/lb.
            let cos = (dot3(a, b) / (la * lb)).clamp(-1.0, 1.0);
            let sin = (1.0 - cos * cos).max(0.0).sqrt();
            if (1.0 + cos).abs() < EPS {
                0.0
            } else {
                sin / (1.0 + cos)
            }
        };
        let t = half_tan(dirs[prev], dirs[i], lens[prev], lens[i])
            + half_tan(dirs[i], dirs[next], lens[i], lens[next]);
        w[i] = t / lens[i];
        total += w[i];
    }
    if total != 0.0 {
        for x in w.iter_mut() {
            *x /= total;
        }
    }
    w
}
pub fn interp_weights_poly_v2(verts: &[Vec2], co: Vec2) -> Vec<f32> {
    let v3: Vec<Vec3> = verts.iter().map(|v| [v[0], v[1], 0.0]).collect();
    interp_weights_poly_v3(&v3, [co[0], co[1], 0.0])
}

/// Map a point from a source triangle to a target triangle
/// (upstream `transform_point_by_tri_v3`).
pub fn transform_point_by_tri_v3(pt: Vec3, src: [Vec3; 3], tar: [Vec3; 3]) -> Vec3 {
    let w = interp_weights_tri_v3(src[0], src[1], src[2], pt);
    let mut r = [0.0; 3];
    for i in 0..3 {
        r = add3(r, scale3(tar[i], w[i]));
    }
    // Re-apply the out-of-plane offset, scaled by the area ratio.
    let (n_src, _) = normal_tri_v3(src[0], src[1], src[2]);
    let (n_tar, _) = normal_tri_v3(tar[0], tar[1], tar[2]);
    let offset = dot3(sub3(pt, src[0]), n_src);
    let area_src = area_tri_v3(src[0], src[1], src[2]).sqrt();
    let area_tar = area_tri_v3(tar[0], tar[1], tar[2]).sqrt();
    let scale = if area_src > 0.0 { area_tar / area_src } else { 1.0 };
    add3(r, scale3(n_tar, offset * scale))
}
/// Map a point between segments, preserving the perpendicular offset
/// scaled by length ratio (upstream `transform_point_by_seg_v3`).
pub fn transform_point_by_seg_v3(pt: Vec3, src: [Vec3; 2], tar: [Vec3; 2]) -> Vec3 {
    let f = line_point_factor_v3(pt, src[0], src[1]);
    let base_src = add3(src[0], scale3(sub3(src[1], src[0]), f));
    let base_tar = add3(tar[0], scale3(sub3(tar[1], tar[0]), f));
    let len_src = len3(sub3(src[1], src[0]));
    let len_tar = len3(sub3(tar[1], tar[0]));
    let scale = if len_src > 0.0 { len_tar / len_src } else { 1.0 };
    add3(base_tar, scale3(sub3(pt, base_src), scale))
}
/// Fill `skipval` entries by linear interpolation between known neighbours;
/// returns -1 when nothing is known, 0 when filled from one side only,
/// 1 when fully interpolated (upstream `interp_sparse_array`).
pub fn interp_sparse_array(array: &mut [f32], skipval: f32) -> i32 {
    let known: Vec<usize> = (0..array.len()).filter(|&i| array[i] != skipval).collect();
    if known.is_empty() {
        return -1;
    }
    let first = known[0];
    let last = known[known.len() - 1];
    for i in 0..first {
        array[i] = array[first];
    }
    for i in (last + 1)..array.len() {
        array[i] = array[last];
    }
    for pair in known.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        for i in (a + 1)..b {
            let t = (i - a) as f32 / (b - a) as f32;
            array[i] = array[a] + t * (array[b] - array[a]);
        }
    }
    if first == 0 && last == array.len() - 1 {
        1
    } else {
        0
    }
}
/// Cubic Hermite interpolation (upstream `interp_cubic_v3`).
pub fn interp_cubic_v3(p0: Vec3, p1: Vec3, m0: Vec3, m1: Vec3, t: f32) -> Vec3 {
    let t2 = t * t;
    let t3 = t2 * t;
    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;
    add3(
        add3(scale3(p0, h00), scale3(m0, h10)),
        add3(scale3(p1, h01), scale3(m1, h11)),
    )
}
/// Bilinear/barycentric data interpolation (upstream
/// `interp_bilinear_quad_v3`, `interp_barycentric_tri_v3`).
pub fn interp_bilinear_quad_v3(data: [Vec3; 4], u: f32, v: f32) -> Vec3 {
    let w = [(1.0 - u) * (1.0 - v), u * (1.0 - v), u * v, (1.0 - u) * v];
    let mut r = [0.0; 3];
    for i in 0..4 {
        r = add3(r, scale3(data[i], w[i]));
    }
    r
}
pub fn interp_barycentric_tri_v3(data: [Vec3; 3], u: f32, v: f32) -> Vec3 {
    add3(
        add3(scale3(data[0], u), scale3(data[1], v)),
        scale3(data[2], 1.0 - u - v),
    )
}

/// Resolve the UV of a point in a 2D triangle (upstream `resolve_tri_uv_v2`).
pub fn resolve_tri_uv_v2(co: Vec2, v1: Vec2, v2: Vec2, v3: Vec2, uv1: Vec2, uv2: Vec2, uv3: Vec2) -> Vec2 {
    let w = barycentric_weights_v2(v1, v2, v3, co);
    [
        w[0] * uv1[0] + w[1] * uv2[0] + w[2] * uv3[0],
        w[0] * uv1[1] + w[1] * uv2[1] + w[2] * uv3[1],
    ]
}
/// Resolve the UV of a point in a 3D triangle (upstream `resolve_tri_uv_v3`).
pub fn resolve_tri_uv_v3(co: Vec3, tri: [Vec3; 3], uvs: [Vec2; 3]) -> Vec2 {
    let w = interp_weights_tri_v3(tri[0], tri[1], tri[2], co);
    [
        w[0] * uvs[0][0] + w[1] * uvs[1][0] + w[2] * uvs[2][0],
        w[0] * uvs[0][1] + w[1] * uvs[1][1] + w[2] * uvs[2][1],
    ]
}
/// Inverse bilinear mapping: UV of `co` in quad `v1..v4`
/// (upstream `resolve_quad_uv_v2`, `resolve_quad_u_v2` for the 1D form).
pub fn resolve_quad_uv_v2(co: Vec2, v1: Vec2, v2: Vec2, v3: Vec2, v4: Vec2) -> Vec2 {
    // Solve co = v1 + u*e1 + v*e2 + u*v*e3 by Newton iteration, seeded
    // from the barycentric solution of the first triangle.
    let e1 = sub2(v2, v1);
    let e2 = sub2(v4, v1);
    let e3 = [v1[0] - v2[0] + v3[0] - v4[0], v1[1] - v2[1] + v3[1] - v4[1]];
    let mut uv = [0.5f32, 0.5];
    for _ in 0..16 {
        let f = [
            v1[0] + uv[0] * e1[0] + uv[1] * e2[0] + uv[0] * uv[1] * e3[0] - co[0],
            v1[1] + uv[0] * e1[1] + uv[1] * e2[1] + uv[0] * uv[1] * e3[1] - co[1],
        ];
        if dot2(f, f) < 1e-12 {
            break;
        }
        let du = [e1[0] + uv[1] * e3[0], e1[1] + uv[1] * e3[1]];
        let dv = [e2[0] + uv[0] * e3[0], e2[1] + uv[0] * e3[1]];
        let det = cross2(du, dv);
        if det == 0.0 {
            break;
        }
        uv[0] -= cross2(f, dv) / det;
        uv[1] -= cross2(du, f) / det;
    }
    uv
}
/// UV plus derivatives (upstream `resolve_quad_uv_v2_deriv`): returns
/// `(uv, duv_dx, duv_dy)` approximated by finite differences of the inverse.
pub fn resolve_quad_uv_v2_deriv(
    co: Vec2,
    v1: Vec2,
    v2: Vec2,
    v3: Vec2,
    v4: Vec2,
) -> (Vec2, Vec2, Vec2) {
    let uv = resolve_quad_uv_v2(co, v1, v2, v3, v4);
    let h = 1e-4;
    let uv_x = resolve_quad_uv_v2([co[0] + h, co[1]], v1, v2, v3, v4);
    let uv_y = resolve_quad_uv_v2([co[0], co[1] + h], v1, v2, v3, v4);
    (
        uv,
        [(uv_x[0] - uv[0]) / h, (uv_x[1] - uv[1]) / h],
        [(uv_y[0] - uv[0]) / h, (uv_y[1] - uv[1]) / h],
    )
}

/// Rotation matrix whose Z axis is the dominant axis of `normal`
/// (upstream `axis_dominant_v3_to_m3`, `axis_dominant_v3_to_m3_negate`).
pub fn axis_dominant_v3_to_m3(normal: Vec3) -> Mat3 {
    let z = normalize3(normal).0;
    let axis = (0..3)
        .min_by(|&i, &j| z[i].abs().partial_cmp(&z[j].abs()).unwrap())
        .unwrap();
    let mut basis = [0.0; 3];
    basis[axis] = 1.0;
    let x = normalize3(cross3(basis, z)).0;
    let y = cross3(z, x);
    [x, y, z]
}
pub fn axis_dominant_v3_to_m3_negate(normal: Vec3) -> Mat3 {
    axis_dominant_v3_to_m3(scale3(normal, -1.0))
}
/// Point-in-slice test used by prism queries (upstream `point_in_slice_seg`):
/// whether segment `l1..l2` crosses the slice plane through `p` spanned by
/// the segment direction's perpendicular.
pub fn point_in_slice_seg(p: Vec3, l1: Vec3, l2: Vec3) -> bool {
    let d = sub3(l2, l1);
    let f = line_point_factor_v3(p, l1, l2);
    (0.0..=1.0).contains(&f) && dot3(d, d) > 0.0
}

// ---------------------------------------------------------------------------
// Projection and camera matrices.
// ---------------------------------------------------------------------------

/// Orthographic projection (upstream `orthographic_m4`); `None` on a
/// degenerate frustum, where upstream leaves the matrix untouched.
pub fn orthographic_m4(
    left: f32,
    right: f32,
    bottom: f32,
    top: f32,
    near: f32,
    far: f32,
) -> Option<Mat4> {
    let (xd, yd, zd) = (right - left, top - bottom, far - near);
    if xd == 0.0 || yd == 0.0 || zd == 0.0 {
        return None;
    }
    let mut m = [[0.0; 4]; 4];
    m[0][0] = 2.0 / xd;
    m[3][0] = -(right + left) / xd;
    m[1][1] = 2.0 / yd;
    m[3][1] = -(top + bottom) / yd;
    m[2][2] = -2.0 / zd;
    m[3][2] = -(far + near) / zd;
    m[3][3] = 1.0;
    Some(m)
}
/// Perspective projection (upstream `perspective_m4`).
pub fn perspective_m4(
    left: f32,
    right: f32,
    bottom: f32,
    top: f32,
    near: f32,
    far: f32,
) -> Option<Mat4> {
    let (xd, yd, zd) = (right - left, top - bottom, far - near);
    if xd == 0.0 || yd == 0.0 || zd == 0.0 {
        return None;
    }
    let mut m = [[0.0; 4]; 4];
    m[0][0] = near * 2.0 / xd;
    m[1][1] = near * 2.0 / yd;
    m[2][0] = (right + left) / xd;
    m[2][1] = (top + bottom) / yd;
    m[2][2] = -(far + near) / zd;
    m[2][3] = -1.0;
    m[3][2] = -2.0 * near * far / zd;
    Some(m)
}
/// Perspective from view angles (upstream `perspective_m4_fov`).
pub fn perspective_m4_fov(
    angle_left: f32,
    angle_right: f32,
    angle_up: f32,
    angle_down: f32,
    near: f32,
    far: f32,
) -> Option<Mat4> {
    let mut m = perspective_m4(
        angle_left.tan(),
        angle_right.tan(),
        angle_down.tan(),
        angle_up.tan(),
        near,
        far,
    )?;
    m[0][0] /= near;
    m[1][1] /= near;
    Some(m)
}
/// Shift a window matrix by `(x, y)` (upstream `window_translate_m4`).
pub fn window_translate_m4(winmat: &mut Mat4, perspmat: &Mat4, x: f32, y: f32) {
    if winmat[2][3] == -1.0 {
        let v1 = [perspmat[0][0], perspmat[1][0], perspmat[2][0]];
        let v2 = [perspmat[0][1], perspmat[1][1], perspmat[2][1]];
        winmat[2][0] -= (1.0 / len3(v1)) * winmat[0][0] * x;
        winmat[2][1] -= (1.0 / len3(v2)) * winmat[1][1] * y;
    } else {
        winmat[3][0] += x;
        winmat[3][1] += y;
    }
}
/// Frustum planes `[left, right, bottom, top, near, far]` from a projection
/// matrix (upstream `planes_from_projmat`).
pub fn planes_from_projmat(mat: &Mat4) -> [Plane; 6] {
    let plane = |row: usize, sign: f32| -> Plane {
        let mut p = [0.0; 4];
        for i in 0..4 {
            p[i] = mat[i][3] + sign * mat[i][row];
        }
        p
    };
    [
        plane(0, 1.0),
        plane(0, -1.0),
        plane(1, 1.0),
        plane(1, -1.0),
        plane(2, 1.0),
        plane(2, -1.0),
    ]
}
/// Frustum dimensions `[left, right, bottom, top, near, far]` recovered
/// from a projection matrix (upstream `projmat_dimensions`,
/// `projmat_dimensions_db`).
pub fn projmat_dimensions(winmat: &Mat4) -> [f32; 6] {
    if winmat[3][3] == 0.0 {
        let near = winmat[3][2] / (winmat[2][2] - 1.0);
        let far = if winmat[2][2] == -1.0 {
            near + 1e9
        } else {
            winmat[3][2] / (winmat[2][2] + 1.0)
        };
        [
            near * ((winmat[2][0] - 1.0) / winmat[0][0]),
            near * ((winmat[2][0] + 1.0) / winmat[0][0]),
            near * ((winmat[2][1] - 1.0) / winmat[1][1]),
            near * ((winmat[2][1] + 1.0) / winmat[1][1]),
            near,
            far,
        ]
    } else {
        [
            (-winmat[3][0] - 1.0) / winmat[0][0],
            (-winmat[3][0] + 1.0) / winmat[0][0],
            (-winmat[3][1] - 1.0) / winmat[1][1],
            (-winmat[3][1] + 1.0) / winmat[1][1],
            (winmat[3][2] + 1.0) / winmat[2][2],
            (winmat[3][2] - 1.0) / winmat[2][2],
        ]
    }
}
/// Projection matrix for a sub-rectangle of the window
/// (upstream `projmat_from_subregion`).
pub fn projmat_from_subregion(
    projmat: &Mat4,
    win_size: [i32; 2],
    x_min: i32,
    x_max: i32,
    y_min: i32,
    y_max: i32,
) -> Mat4 {
    let rect_w = (x_max - x_min) as f32;
    let rect_h = (y_max - y_min) as f32;
    let x_sca = win_size[0] as f32 / rect_w;
    let y_sca = win_size[1] as f32 / rect_h;
    let x_fac = ((x_min + x_max) - win_size[0]) as f32 / rect_w;
    let y_fac = ((y_min + y_max) - win_size[1]) as f32 / rect_h;
    let mut r = *projmat;
    r[0][0] *= x_sca;
    r[1][1] *= y_sca;
    if projmat[3][3] == 0.0 {
        r[2][0] = r[2][0] * x_sca + x_fac;
        r[2][1] = r[2][1] * y_sca + y_fac;
    } else {
        r[3][0] = r[3][0] * x_sca - x_fac;
        r[3][1] = r[3][1] * y_sca - y_fac;
    }
    r
}

fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = [[0.0; 4]; 4];
    for j in 0..4 {
        for k in 0..4 {
            r[j][k] = (0..4).map(|i| b[j][i] * a[i][k]).sum();
        }
    }
    r
}
fn axis_angle_m4(axis: usize, angle: f32) -> Mat4 {
    let (s, c) = angle.sin_cos();
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 {
        m[i][i] = 1.0;
    }
    let (b, d) = ((axis + 1) % 3, (axis + 2) % 3);
    m[b][b] = c;
    m[b][d] = s;
    m[d][b] = -s;
    m[d][d] = c;
    m
}
/// Polar orbit view matrix (upstream `polarview_m4`).
pub fn polarview_m4(dist: f32, azimuth: f32, incidence: f32, twist: f32) -> Mat4 {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 {
        m[i][i] = 1.0;
    }
    m[3][2] = -dist;
    m = mat4_mul(&m, &axis_angle_m4(2, -twist));
    m = mat4_mul(&m, &axis_angle_m4(0, -incidence));
    mat4_mul(&m, &axis_angle_m4(2, -azimuth))
}
/// Look-at view matrix from eye `v` towards point `p` with twist
/// (upstream `lookat_m4`): builds the rotation that aims -Z from eye to
/// target, then translates by the negated eye position.
pub fn lookat_m4(v: Vec3, p: Vec3, twist: f32) -> Mat4 {
    let forward = normalize3(sub3(p, v)).0;
    let z_axis = scale3(forward, -1.0);
    let up_hint = if z_axis[1].abs() > 0.999 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
    let x_axis = normalize3(cross3(up_hint, z_axis)).0;
    let y_axis = cross3(z_axis, x_axis);
    let mut m = [[0.0; 4]; 4];
    m[0] = [x_axis[0], y_axis[0], z_axis[0], 0.0];
    m[1] = [x_axis[1], y_axis[1], z_axis[1], 0.0];
    m[2] = [x_axis[2], y_axis[2], z_axis[2], 0.0];
    m[3] = [-dot3(x_axis, v), -dot3(y_axis, v), -dot3(z_axis, v), 1.0];
    if twist != 0.0 {
        m = mat4_mul(&axis_angle_m4(2, -twist), &m);
    }
    m
}
/// Clip flags common to all 8 box corners (upstream `box_clip_bounds_m4`):
/// 0 when the box may be visible.
pub fn box_clip_bounds_m4(boundbox: [Vec3; 2], bounds: Option<[f32; 4]>, winmat: &Mat4) -> i32 {
    let mut flag = -1i32;
    for a in 0..8 {
        let vec = [
            boundbox[a & 1][0],
            boundbox[(a >> 1) & 1][1],
            boundbox[(a >> 2) & 1][2],
            1.0,
        ];
        let mut clip = [0.0; 4];
        for k in 0..4 {
            clip[k] = vec[0] * winmat[0][k]
                + vec[1] * winmat[1][k]
                + vec[2] * winmat[2][k]
                + vec[3] * winmat[3][k];
        }
        let mut fl = 0;
        match bounds {
            Some(b) => {
                if clip[0] > b[1] * clip[3] {
                    fl |= 1;
                }
                if clip[0] < b[0] * clip[3] {
                    fl |= 2;
                }
                if clip[1] > b[3] * clip[3] {
                    fl |= 4;
                }
                if clip[1] < b[2] * clip[3] {
                    fl |= 8;
                }
            }
            None => {
                if clip[0] < -clip[3] {
                    fl |= 1;
                }
                if clip[0] > clip[3] {
                    fl |= 2;
                }
                if clip[1] < -clip[3] {
                    fl |= 4;
                }
                if clip[1] > clip[3] {
                    fl |= 8;
                }
            }
        }
        if clip[2] < -clip[3] {
            fl |= 16;
        }
        if clip[2] > clip[3] {
            fl |= 32;
        }
        flag &= fl;
        if flag == 0 {
            return 0;
        }
    }
    flag
}
/// Grow `(min, max)` by the transformed box corners
/// (upstream `box_minmax_bounds_m4`).
pub fn box_minmax_bounds_m4(
    min: Vec3,
    max: Vec3,
    boundbox: [Vec3; 2],
    mat: &Mat4,
) -> (Vec3, Vec3) {
    let (mut mn, mut mx) = (min, max);
    for a in 0..8 {
        let v = [
            boundbox[a & 1][0],
            boundbox[(a >> 1) & 1][1],
            boundbox[(a >> 2) & 1][2],
        ];
        let p = [
            v[0] * mat[0][0] + v[1] * mat[1][0] + v[2] * mat[2][0] + mat[3][0],
            v[0] * mat[0][1] + v[1] * mat[1][1] + v[2] * mat[2][1] + mat[3][1],
            v[0] * mat[0][2] + v[1] * mat[1][2] + v[2] * mat[2][2] + mat[3][2],
        ];
        for i in 0..3 {
            mn[i] = mn[i].min(p[i]);
            mx[i] = mx[i].max(p[i]);
        }
    }
    (mn, mx)
}

// ---------------------------------------------------------------------------
// Mapping, vertex normals, tangents, convexity.
// ---------------------------------------------------------------------------

fn snap_coordinate(mut u: f32) -> f32 {
    if u < 0.0 {
        u += 1.0;
    }
    let epsilon = 0.25 / 65536.0;
    if u < epsilon {
        0.0
    } else if 1.0 - epsilon < u {
        1.0
    } else {
        u
    }
}
/// Cylindrical UV; second value is false near the axis
/// (upstream `map_to_tube`).
pub fn map_to_tube(x: f32, y: f32, z: f32) -> (Vec2, bool) {
    let (u, regular) = if x * x + y * y < 1e-12 {
        (0.5, false)
    } else {
        (snap_coordinate(x.atan2(-y) / (2.0 * std::f32::consts::PI)), true)
    };
    ([u, (z + 1.0) / 2.0], regular)
}
/// Spherical UV; second value is false at the poles
/// (upstream `map_to_sphere`).
pub fn map_to_sphere(x: f32, y: f32, z: f32) -> (Vec2, bool) {
    let epsilon = 0.25 / 65536.0;
    let len_xy = (x * x + y * y).sqrt();
    let (u, regular) = if len_xy <= z.abs() * epsilon {
        (0.5, false)
    } else {
        (snap_coordinate(x.atan2(-y) / (2.0 * std::f32::consts::PI)), true)
    };
    let v = snap_coordinate(len_xy.atan2(-z) / std::f32::consts::PI);
    ([u, v], regular)
}
/// Rotate `co` around `axis` by `angle` and drop Z
/// (upstream `map_to_plane_axis_angle_v2_v3v3fl`).
pub fn map_to_plane_axis_angle_v2(co: Vec3, axis: Vec3, angle: f32) -> Vec2 {
    let a = normalize3(axis).0;
    let (s, c) = angle.sin_cos();
    let r = add3(
        add3(scale3(co, c), scale3(cross3(a, co), s)),
        scale3(a, dot3(a, co) * (1.0 - c)),
    );
    [r[0], r[1]]
}
/// Flatten `co` onto the XY plane relative to normal `no`
/// (upstream `map_to_plane_v2_v3v3`).
pub fn map_to_plane_v2(co: Vec3, no: Vec3) -> Vec2 {
    let target = [0.0, 0.0, 1.0];
    let axis = normalize3(cross3(no, target)).0;
    let angle = dot3(normalize3(no).0, target).clamp(-1.0, 1.0).acos();
    map_to_plane_axis_angle_v2(co, axis, angle)
}

/// Accumulate angle-weighted face normal into vertex normals
/// (upstream `accumulate_vertex_normals_tri_v3`,
/// `accumulate_vertex_normals_v3`, `accumulate_vertex_normals_poly_v3`).
pub fn accumulate_vertex_normals_poly(
    vert_normals: &mut [Vec3],
    face_normal: Vec3,
    vert_coords: &[Vec3],
) {
    let n = vert_coords.len();
    if n == 0 || vert_normals.len() < n {
        return;
    }
    let edges: Vec<Vec3> = (0..n)
        .map(|i| normalize3(sub3(vert_coords[(i + 1) % n], vert_coords[i])).0)
        .collect();
    for i in 0..n {
        let prev = edges[(i + n - 1) % n];
        let fac = (-dot3(edges[i], prev)).clamp(-1.0, 1.0).acos();
        vert_normals[i] = add3(vert_normals[i], scale3(face_normal, fac));
    }
}
/// Tangent from UV gradients (upstream `tangent_from_uv_v3`).
pub fn tangent_from_uv_v3(uvs: [Vec2; 3], cos: [Vec3; 3], normal: Vec3) -> Vec3 {
    let s1 = uvs[1][0] - uvs[0][0];
    let s2 = uvs[2][0] - uvs[0][0];
    let t1 = uvs[1][1] - uvs[0][1];
    let t2 = uvs[2][1] - uvs[0][1];
    let det = s1 * t2 - s2 * t1;
    if det == 0.0 {
        return [0.0; 3];
    }
    let inv = 1.0 / det;
    let e1 = sub3(cos[0], cos[1]);
    let e2 = sub3(cos[0], cos[2]);
    let mut tang = scale3(sub3(scale3(e1, t2), scale3(e2, t1)), inv);
    let bitang = scale3(sub3(scale3(e2, s1), scale3(e1, s2)), inv);
    if dot3(cross3(tang, bitang), normal) < 0.0 {
        tang = scale3(tang, -1.0);
    }
    tang
}

/// Whether the edge between two faces is convex
/// (upstream `is_edge_convex_v3`).
pub fn is_edge_convex_v3(v1: Vec3, v2: Vec3, f1_no: Vec3, f2_no: Vec3) -> bool {
    if f1_no == f2_no {
        return false;
    }
    dot3(sub3(v2, v1), cross3(f1_no, f2_no)) > 0.0
}
/// Quad convexity (upstream `is_quad_convex_v3`, `is_quad_convex_v2`).
pub fn is_quad_convex_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> bool {
    let plane = cross3(sub3(v1, v3), sub3(v2, v4));
    if dot3(plane, plane) < 1e-16 {
        return false;
    }
    let quad = [v1, v2, v3, v4];
    let proj: Vec<Vec3> = quad
        .iter()
        .map(|p| sub3(*p, scale3(plane, dot3(*p, plane) / dot3(plane, plane))))
        .collect();
    (0..4).all(|i| {
        let d_a = sub3(proj[i], proj[(i + 3) % 4]);
        let d_b = sub3(proj[(i + 1) % 4], proj[i]);
        dot3(plane, cross3(d_a, d_b)) > 0.0
    })
}
pub fn is_quad_convex_v2(v1: Vec2, v2: Vec2, v3: Vec2, v4: Vec2) -> bool {
    isect_seg_seg_v2(v1, v3, v2, v4)
}
/// Polygon convexity in 2D (upstream `is_poly_convex_v2`).
pub fn is_poly_convex_v2(verts: &[Vec2]) -> bool {
    let n = verts.len();
    if n < 3 {
        return true;
    }
    let mut sign = 0;
    for i in 0..n {
        let d_prev = sub2(verts[i], verts[(i + n - 1) % n]);
        let d_curr = sub2(verts[(i + 1) % n], verts[i]);
        let cross = cross2(d_prev, d_curr);
        if cross < 0.0 {
            sign |= 1;
        } else if cross > 0.0 {
            sign |= 2;
        }
        if sign == 3 {
            return false;
        }
    }
    true
}
/// Whether a quad's triangulation flips: 0 none, 1/2 for the diagonal
/// choices (upstream `is_quad_flip_v3`,
/// `is_quad_flip_v3_first_third_fast`).
pub fn is_quad_flip_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> i32 {
    let n1 = cross_tri_v3(v1, v2, v3);
    let n2 = cross_tri_v3(v1, v3, v4);
    if dot3(n1, n2) < 0.0 {
        return 1;
    }
    let n3 = cross_tri_v3(v2, v3, v4);
    let n4 = cross_tri_v3(v2, v4, v1);
    if dot3(n3, n4) < 0.0 {
        return 2;
    }
    0
}
pub fn is_quad_flip_v3_first_third_fast(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> bool {
    dot3(cross_tri_v3(v1, v2, v3), cross_tri_v3(v1, v3, v4)) < 0.0
}
/// Tangent scale for a circular arc through two tangents
/// (upstream `cubic_tangent_factor_circle_v3`).
pub fn cubic_tangent_factor_circle_v3(tan_l: Vec3, tan_r: Vec3) -> f32 {
    let cos = dot3(normalize3(tan_l).0, normalize3(tan_r).0).clamp(-1.0, 1.0);
    let angle = cos.acos();
    if angle < EPS {
        0.0
    } else {
        (4.0 / 3.0) * (angle / 4.0).tan()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn areas_and_normals() {
        let (n, _) = normal_tri_v3([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        assert_eq!(n, [0.0, 0.0, 1.0]);
        assert!((area_tri_v3([0.0; 3], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]) - 2.0).abs() < EPS);
        let square = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        assert!((area_poly_signed_v2(&square) - 1.0).abs() < EPS);
        assert!(is_poly_convex_v2(&square));
    }

    #[test]
    fn closest_and_distances() {
        let (c, f) = closest_to_line_segment_v3([0.5, 1.0, 0.0], [0.0; 3], [1.0, 0.0, 0.0]);
        assert_eq!(c, [0.5, 0.0, 0.0]);
        assert!((f - 0.5).abs() < EPS);
        assert!((dist_to_line_segment_v3([2.0, 0.0, 0.0], [0.0; 3], [1.0, 0.0, 0.0]) - 1.0).abs() < EPS);
        let plane = plane_from_point_normal_v3([0.0, 0.0, 2.0], [0.0, 0.0, 1.0]);
        assert!((dist_signed_to_plane_v3([0.0; 3], plane) + 2.0).abs() < EPS);
    }

    #[test]
    fn intersections() {
        let hit = isect_ray_tri_v3(
            [0.25, 0.25, 1.0],
            [0.0, 0.0, -1.0],
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
        )
        .unwrap();
        assert!((hit.0 - 1.0).abs() < EPS);
        assert!(isect_seg_seg_v2([0.0, 0.0], [1.0, 1.0], [0.0, 1.0], [1.0, 0.0]));
        assert!(isect_point_poly_v2([0.5, 0.5], &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]));
        assert!(isect_ray_aabb_v3([-1.0, 0.5, 0.5], [1.0, 0.0, 0.0], [0.0; 3], [1.0; 3]).is_some());
    }

    #[test]
    fn barycentric_and_weights() {
        let w = barycentric_weights_v2([0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [0.25, 0.25]);
        assert!((w[0] - 0.5).abs() < EPS && (w[1] - 0.25).abs() < EPS);
        let square = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
        let w = interp_weights_poly_v3(&square, [0.5, 0.5, 0.0]);
        assert!(w.iter().all(|x| (x - 0.25).abs() < 1e-5));
        let uv = resolve_quad_uv_v2([0.25, 0.75], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]);
        assert!((uv[0] - 0.25).abs() < 1e-5 && (uv[1] - 0.75).abs() < 1e-5);
    }

    #[test]
    fn projection_round_trip() {
        let m = perspective_m4(-1.0, 2.0, -0.5, 1.5, 0.1, 100.0).unwrap();
        let dims = projmat_dimensions(&m);
        let expected = [-1.0, 2.0, -0.5, 1.5, 0.1, 100.0];
        for i in 0..6 {
            assert!((dims[i] - expected[i]).abs() < 1e-4, "{i}: {} vs {}", dims[i], expected[i]);
        }
        let planes = planes_from_projmat(&m);
        assert!(isect_aabb_planes_v3(&planes, [-0.1, -0.1, -1.0], [0.1, 0.1, -0.5]) >= 0);
    }
}
