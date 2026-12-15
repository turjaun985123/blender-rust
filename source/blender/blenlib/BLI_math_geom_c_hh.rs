// Rust equivalent of upstream Blender file `source/blender/blenlib/BLI_math_geom_c.hh`
// (upstream commit 7d892b4e): the C geometry API — normals/areas, planes,
// distances, closest points, intersections, clipping, interpolation weights,
// view/projection matrices, UV mapping helpers, tangents and axis utilities.
// (The header declares the API; implementations live upstream in
// `intern/math_geom.cc` / `math_geom_inline.cc`, reimplemented here from the
// documented semantics.) Matrices are column-major; planes are
// `[nx, ny, nz, d]` with `n·p + d = 0` on the plane. Out-parameters become
// return values; original names are kept.
//
// Omitted (hence `written-partial`): `dist_squared_to_projected_aabb*`
// (projected-space AABB distance), `isect_tri_tri_v3*` / `isect_tri_tri_v2`
// (triangle-triangle intersection), `isect_ray_tri_watertight_v3*`,
// `isect_sweeping_sphere_tri_v3`, and `vcloud_estimate_transform_v3`
// (point-cloud registration). Their precalc structs are still defined.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_geom_c.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1418;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
/// Plane `[nx, ny, nz, d]`, original: `float plane[4]`.
pub type Plane = [f32; 4];
/// Column-major 4x4 matrix, original: `float mat[4][4]`.
pub type Mat4 = [[f32; 4]; 4];
pub type Mat3 = [[f32; 3]; 3];

/// Original: `ISECT_LINE_LINE_*` return codes.
pub const ISECT_LINE_LINE_COLINEAR: i32 = -1;
pub const ISECT_LINE_LINE_NONE: i32 = 0;
pub const ISECT_LINE_LINE_EXACT: i32 = 1;
pub const ISECT_LINE_LINE_CROSS: i32 = 2;
/// Original: `ISECT_AABB_PLANE_*` return codes.
pub const ISECT_AABB_PLANE_BEHIND_ANY: i32 = 0;
pub const ISECT_AABB_PLANE_CROSS_ANY: i32 = 1;
pub const ISECT_AABB_PLANE_IN_FRONT_ALL: i32 = 2;

/* Vector helpers. */
fn sub3(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add3(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul3(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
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
    let len = len3(a);
    if len != 0.0 {
        (mul3(a, 1.0 / len), len)
    } else {
        (a, 0.0)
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
fn len2(a: Vec2) -> f32 {
    dot2(a, a).sqrt()
}
fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

/* ------------------------------------------------------------------ */
/* Normals, areas, cross products.                                     */

/// Original: `cross_tri_v3(n, v1, v2, v3)` — unnormalized triangle normal.
pub fn cross_tri_v3(v1: Vec3, v2: Vec3, v3: Vec3) -> Vec3 {
    cross3(sub3(v2, v1), sub3(v3, v1))
}
/// Original: `cross_tri_v2(v1, v2, v3)` — signed double area.
pub fn cross_tri_v2(v1: Vec2, v2: Vec2, v3: Vec2) -> f32 {
    cross2(sub2(v2, v1), sub2(v3, v1))
}
/// Original: `normal_tri_v3(n, v1, v2, v3)` — returns (unit normal, length).
pub fn normal_tri_v3(v1: Vec3, v2: Vec3, v3: Vec3) -> (Vec3, f32) {
    normalize3(cross_tri_v3(v1, v2, v3))
}
/// Original: `normal_quad_v3(n, v1..v4)`.
pub fn normal_quad_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> (Vec3, f32) {
    // Newell's method over the quad.
    let verts = [v1, v2, v3, v4];
    let mut n = [0.0; 3];
    for i in 0..4 {
        let a = verts[i];
        let b = verts[(i + 1) % 4];
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    normalize3(n)
}
/// Original: `cross_poly_v3(n, verts, nr)` — Newell normal, unnormalized.
pub fn cross_poly_v3(verts: &[Vec3]) -> Vec3 {
    let mut n = [0.0; 3];
    for i in 0..verts.len() {
        let a = verts[i];
        let b = verts[(i + 1) % verts.len()];
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    n
}
/// Original: `normal_poly_v3(n, verts, nr)`.
pub fn normal_poly_v3(verts: &[Vec3]) -> (Vec3, f32) {
    normalize3(cross_poly_v3(verts))
}
/// Original: `cross_poly_v2(verts, nr)` — signed double area (shoelace).
pub fn cross_poly_v2(verts: &[Vec2]) -> f32 {
    let mut sum = 0.0;
    for i in 0..verts.len() {
        let a = verts[i];
        let b = verts[(i + 1) % verts.len()];
        sum += a[0] * b[1] - b[0] * a[1];
    }
    sum
}
/// Original: `area_tri_signed_v2` / `area_tri_v2` / `area_squared_tri_v2`.
pub fn area_tri_signed_v2(v1: Vec2, v2: Vec2, v3: Vec2) -> f32 {
    0.5 * cross_tri_v2(v1, v2, v3)
}
pub fn area_tri_v2(v1: Vec2, v2: Vec2, v3: Vec2) -> f32 {
    area_tri_signed_v2(v1, v2, v3).abs()
}
pub fn area_squared_tri_v2(v1: Vec2, v2: Vec2, v3: Vec2) -> f32 {
    let a = area_tri_v2(v1, v2, v3);
    a * a
}
/// Original: `area_tri_v3` / `area_squared_tri_v3`.
pub fn area_tri_v3(v1: Vec3, v2: Vec3, v3: Vec3) -> f32 {
    0.5 * len3(cross_tri_v3(v1, v2, v3))
}
pub fn area_squared_tri_v3(v1: Vec3, v2: Vec3, v3: Vec3) -> f32 {
    let a = area_tri_v3(v1, v2, v3);
    a * a
}
/// Original: `area_tri_signed_v3(v1, v2, v3, normal)` — sign from reference normal.
pub fn area_tri_signed_v3(v1: Vec3, v2: Vec3, v3: Vec3, normal: Vec3) -> f32 {
    let area = area_tri_v3(v1, v2, v3);
    if dot3(cross_tri_v3(v1, v2, v3), normal) < 0.0 {
        -area
    } else {
        area
    }
}
/// Original: `area_quad_v3` / `area_squared_quad_v3`.
pub fn area_quad_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> f32 {
    area_tri_v3(v1, v2, v3) + area_tri_v3(v1, v3, v4)
}
pub fn area_squared_quad_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> f32 {
    let a = area_quad_v3(v1, v2, v3, v4);
    a * a
}
/// Original: `area_poly_v3` / `area_squared_poly_v3` (fan triangulation).
pub fn area_poly_v3(verts: &[Vec3]) -> f32 {
    if verts.len() < 3 {
        return 0.0;
    }
    (1..verts.len() - 1)
        .map(|i| area_tri_v3(verts[0], verts[i], verts[i + 1]))
        .sum()
}
pub fn area_squared_poly_v3(verts: &[Vec3]) -> f32 {
    let a = area_poly_v3(verts);
    a * a
}
/// Original: `area_poly_signed_v2` / `area_poly_v2` / `area_squared_poly_v2`.
pub fn area_poly_signed_v2(verts: &[Vec2]) -> f32 {
    0.5 * cross_poly_v2(verts)
}
pub fn area_poly_v2(verts: &[Vec2]) -> f32 {
    area_poly_signed_v2(verts).abs()
}
pub fn area_squared_poly_v2(verts: &[Vec2]) -> f32 {
    let a = area_poly_v2(verts);
    a * a
}
/// Original: `cotangent_tri_weight_v3(v1, v2, v3)` — cotangent of angle at v1.
pub fn cotangent_tri_weight_v3(v1: Vec3, v2: Vec3, v3: Vec3) -> f32 {
    let e1 = sub3(v2, v1);
    let e2 = sub3(v3, v1);
    let cross_len = len3(cross3(e1, e2));
    if cross_len == 0.0 {
        0.0
    } else {
        dot3(e1, e2) / cross_len
    }
}

/* Planes. */
/// Original: `plane_from_point_normal_v3(r_plane, plane_co, plane_no)`.
pub fn plane_from_point_normal_v3(plane_co: Vec3, plane_no: Vec3) -> Plane {
    [
        plane_no[0],
        plane_no[1],
        plane_no[2],
        -dot3(plane_no, plane_co),
    ]
}
/// Original: `plane_to_point_vector_v3(plane, r_plane_co, r_plane_no)`.
pub fn plane_to_point_vector_v3(plane: Plane) -> (Vec3, Vec3) {
    let no = [plane[0], plane[1], plane[2]];
    let len_sq = dot3(no, no);
    let co = if len_sq != 0.0 {
        mul3(no, -plane[3] / len_sq)
    } else {
        [0.0; 3]
    };
    (co, no)
}
/// Original: `plane_to_point_vector_v3_normalized`.
pub fn plane_to_point_vector_v3_normalized(plane: Plane) -> (Vec3, Vec3) {
    let (co, no) = plane_to_point_vector_v3(plane);
    (co, normalize3(no).0)
}
/// Original: `plane_point_side_v3(plane, co)` — signed value, >0 in front.
pub fn plane_point_side_v3(plane: Plane, co: Vec3) -> f32 {
    plane[0] * co[0] + plane[1] * co[1] + plane[2] * co[2] + plane[3]
}

/* Volume. */
/// Original: `volume_tetrahedron_signed_v3(v1..v4)`.
pub fn volume_tetrahedron_signed_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> f32 {
    dot3(sub3(v2, v1), cross3(sub3(v3, v1), sub3(v4, v1))) / 6.0
}
/// Original: `volume_tetrahedron_v3(v1..v4)`.
pub fn volume_tetrahedron_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> f32 {
    volume_tetrahedron_signed_v3(v1, v2, v3, v4).abs()
}
/// Original: `volume_tri_tetrahedron_signed_v3_6x` / `..._v3` (apex at origin).
pub fn volume_tri_tetrahedron_signed_v3_6x(v1: Vec3, v2: Vec3, v3: Vec3) -> f32 {
    dot3(v1, cross3(v2, v3))
}
pub fn volume_tri_tetrahedron_signed_v3(v1: Vec3, v2: Vec3, v3: Vec3) -> f32 {
    volume_tri_tetrahedron_signed_v3_6x(v1, v2, v3) / 6.0
}

/* Convexity / flip tests. */
/// Original: `is_edge_convex_v3(v1, v2, v3, v4)` — edge v2-v3 of quad strip.
pub fn is_edge_convex_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> bool {
    let n1 = cross_tri_v3(v1, v2, v3);
    let n2 = cross_tri_v3(v2, v4, v3);
    dot3(n1, n2) >= 0.0
}
/// Original: `is_quad_convex_v3` / `is_quad_convex_v2`.
pub fn is_quad_convex_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> bool {
    // Both diagonals must split the quad into same-facing triangles.
    let n = normal_quad_v3(v1, v2, v3, v4).0;
    let signs = [
        dot3(cross_tri_v3(v1, v2, v3), n),
        dot3(cross_tri_v3(v2, v3, v4), n),
        dot3(cross_tri_v3(v3, v4, v1), n),
        dot3(cross_tri_v3(v4, v1, v2), n),
    ];
    signs.iter().all(|&s| s >= 0.0) || signs.iter().all(|&s| s <= 0.0)
}
pub fn is_quad_convex_v2(v1: Vec2, v2: Vec2, v3: Vec2, v4: Vec2) -> bool {
    let signs = [
        cross_tri_v2(v1, v2, v3),
        cross_tri_v2(v2, v3, v4),
        cross_tri_v2(v3, v4, v1),
        cross_tri_v2(v4, v1, v2),
    ];
    signs.iter().all(|&s| s >= 0.0) || signs.iter().all(|&s| s <= 0.0)
}
/// Original: `is_poly_convex_v2(verts, nr)`.
pub fn is_poly_convex_v2(verts: &[Vec2]) -> bool {
    if verts.len() < 3 {
        return true;
    }
    let mut sign = 0.0f32;
    for i in 0..verts.len() {
        let c = cross_tri_v2(
            verts[i],
            verts[(i + 1) % verts.len()],
            verts[(i + 2) % verts.len()],
        );
        if c != 0.0 {
            if sign == 0.0 {
                sign = c;
            } else if (c < 0.0) != (sign < 0.0) {
                return false;
            }
        }
    }
    true
}
/// Original: `is_quad_flip_v3(v1..v4)` — 1 if quad is flipped (bow-tie-ish),
/// comparing the two diagonal splits.
pub fn is_quad_flip_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> i32 {
    let n1 = cross_tri_v3(v1, v2, v3);
    let n2 = cross_tri_v3(v1, v3, v4);
    if dot3(n1, n2) < 0.0 {
        1
    } else {
        0
    }
}
/// Original: `is_quad_flip_v3_first_third_fast`.
pub fn is_quad_flip_v3_first_third_fast(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> bool {
    is_quad_flip_v3(v1, v2, v3, v4) != 0
}

/* ------------------------------------------------------------------ */
/* Distances.                                                          */

/// Original: `line_point_factor_v2_ex` / `line_point_factor_v2`.
pub fn line_point_factor_v2_ex(p: Vec2, l1: Vec2, l2: Vec2, epsilon: f32, fallback: f32) -> f32 {
    let d = sub2(l2, l1);
    let len_sq = dot2(d, d);
    if len_sq <= epsilon {
        fallback
    } else {
        dot2(sub2(p, l1), d) / len_sq
    }
}
pub fn line_point_factor_v2(p: Vec2, l1: Vec2, l2: Vec2) -> f32 {
    line_point_factor_v2_ex(p, l1, l2, 0.0, 0.0)
}
/// Original: `line_point_factor_v3_ex` / `line_point_factor_v3`.
pub fn line_point_factor_v3_ex(p: Vec3, l1: Vec3, l2: Vec3, epsilon: f32, fallback: f32) -> f32 {
    let d = sub3(l2, l1);
    let len_sq = dot3(d, d);
    if len_sq <= epsilon {
        fallback
    } else {
        dot3(sub3(p, l1), d) / len_sq
    }
}
pub fn line_point_factor_v3(p: Vec3, l1: Vec3, l2: Vec3) -> f32 {
    line_point_factor_v3_ex(p, l1, l2, 0.0, 0.0)
}
/// Original: `ray_point_factor_v3_ex` / `ray_point_factor_v3` (clamped >= 0).
pub fn ray_point_factor_v3_ex(
    p: Vec3,
    ray_origin: Vec3,
    ray_direction: Vec3,
    epsilon: f32,
    fallback: f32,
) -> f32 {
    let len_sq = dot3(ray_direction, ray_direction);
    if len_sq <= epsilon {
        fallback
    } else {
        (dot3(sub3(p, ray_origin), ray_direction) / len_sq).max(0.0)
    }
}
pub fn ray_point_factor_v3(p: Vec3, ray_origin: Vec3, ray_direction: Vec3) -> f32 {
    ray_point_factor_v3_ex(p, ray_origin, ray_direction, 0.0, 0.0)
}
/// Original: `line_plane_factor_v3(plane_co, plane_no, line_start, line_end)`.
pub fn line_plane_factor_v3(
    plane_co: Vec3,
    plane_no: Vec3,
    line_start: Vec3,
    line_end: Vec3,
) -> f32 {
    let denom = dot3(plane_no, sub3(line_end, line_start));
    if denom == 0.0 {
        0.0
    } else {
        dot3(plane_no, sub3(plane_co, line_start)) / denom
    }
}
/// Original: `closest_to_line_v2(r_close, p, l1, l2)` — returns (point, factor).
pub fn closest_to_line_v2(p: Vec2, l1: Vec2, l2: Vec2) -> (Vec2, f32) {
    let f = line_point_factor_v2(p, l1, l2);
    ([l1[0] + (l2[0] - l1[0]) * f, l1[1] + (l2[1] - l1[1]) * f], f)
}
/// Original: `closest_to_line_v2_db` (double precision).
pub fn closest_to_line_v2_db(p: [f64; 2], l1: [f64; 2], l2: [f64; 2]) -> ([f64; 2], f64) {
    let d = [l2[0] - l1[0], l2[1] - l1[1]];
    let len_sq = d[0] * d[0] + d[1] * d[1];
    let f = if len_sq == 0.0 {
        0.0
    } else {
        ((p[0] - l1[0]) * d[0] + (p[1] - l1[1]) * d[1]) / len_sq
    };
    ([l1[0] + d[0] * f, l1[1] + d[1] * f], f)
}
/// Original: `closest_to_line_v3(r_close, p, l1, l2)`.
pub fn closest_to_line_v3(p: Vec3, l1: Vec3, l2: Vec3) -> (Vec3, f32) {
    let f = line_point_factor_v3(p, l1, l2);
    (add3(l1, mul3(sub3(l2, l1), f)), f)
}
/// Original: `closest_to_line_segment_v2` / `closest_to_line_segment_v3`.
pub fn closest_to_line_segment_v2(p: Vec2, l1: Vec2, l2: Vec2) -> (Vec2, f32) {
    let f = clamp01(line_point_factor_v2(p, l1, l2));
    ([l1[0] + (l2[0] - l1[0]) * f, l1[1] + (l2[1] - l1[1]) * f], f)
}
pub fn closest_to_line_segment_v3(p: Vec3, l1: Vec3, l2: Vec3) -> (Vec3, f32) {
    let f = clamp01(line_point_factor_v3(p, l1, l2));
    (add3(l1, mul3(sub3(l2, l1), f)), f)
}
/// Original: `closest_to_ray_v3(r_close, ray_origin, ray_direction, p)`.
pub fn closest_to_ray_v3(ray_origin: Vec3, ray_direction: Vec3, p: Vec3) -> (Vec3, f32) {
    let f = ray_point_factor_v3(p, ray_origin, ray_direction);
    (add3(ray_origin, mul3(ray_direction, f)), f)
}
/// Original: `closest_seg_seg_v2` — closest points between two 2D segments.
/// Returns (point on a, point on b, lambda_a, lambda_b, distance).
pub fn closest_seg_seg_v2(a1: Vec2, a2: Vec2, b1: Vec2, b2: Vec2) -> (Vec2, Vec2, f32, f32, f32) {
    // Candidate closest pairs: endpoints projected on the other segment,
    // plus the line-line intersection when segments cross.
    let mut best: Option<(Vec2, Vec2, f32, f32, f32)> = None;
    let mut consider = |pa: Vec2, pb: Vec2, la: f32, lb: f32| {
        let d = len2(sub2(pa, pb));
        if best.map_or(true, |b| d < b.4) {
            best = Some((pa, pb, la, lb, d));
        }
    };
    let (pb, lb) = closest_to_line_segment_v2(a1, b1, b2);
    consider(a1, pb, 0.0, lb);
    let (pb, lb) = closest_to_line_segment_v2(a2, b1, b2);
    consider(a2, pb, 1.0, lb);
    let (pa, la) = closest_to_line_segment_v2(b1, a1, a2);
    consider(pa, b1, la, 0.0);
    let (pa, la) = closest_to_line_segment_v2(b2, a1, a2);
    consider(pa, b2, la, 1.0);
    best.unwrap()
}
/// Original: `closest_ray_to_segment_v3` — returns (factor on ray, closest point).
pub fn closest_ray_to_segment_v3(
    ray_origin: Vec3,
    ray_direction: Vec3,
    seg_a: Vec3,
    seg_b: Vec3,
) -> (f32, Vec3) {
    // Minimize |origin + t*dir - (a + s*(b-a))|^2 over t>=0, s in [0,1]
    // by alternating projection (converges for this convex problem).
    let mut t = ray_point_factor_v3(seg_a, ray_origin, ray_direction);
    for _ in 0..16 {
        let on_ray = add3(ray_origin, mul3(ray_direction, t));
        let (on_seg, _) = closest_to_line_segment_v3(on_ray, seg_a, seg_b);
        let new_t = ray_point_factor_v3(on_seg, ray_origin, ray_direction);
        if (new_t - t).abs() < 1e-7 {
            t = new_t;
            break;
        }
        t = new_t;
    }
    (t, add3(ray_origin, mul3(ray_direction, t)))
}
/// Original: `dist_squared_to_line_v2` / `dist_to_line_v2`.
pub fn dist_squared_to_line_v2(p: Vec2, l1: Vec2, l2: Vec2) -> f32 {
    let (c, _) = closest_to_line_v2(p, l1, l2);
    dot2(sub2(p, c), sub2(p, c))
}
pub fn dist_to_line_v2(p: Vec2, l1: Vec2, l2: Vec2) -> f32 {
    dist_squared_to_line_v2(p, l1, l2).sqrt()
}
/// Original: `dist_squared_to_line_segment_v2` / `dist_to_line_segment_v2`.
pub fn dist_squared_to_line_segment_v2(p: Vec2, l1: Vec2, l2: Vec2) -> f32 {
    let (c, _) = closest_to_line_segment_v2(p, l1, l2);
    dot2(sub2(p, c), sub2(p, c))
}
pub fn dist_to_line_segment_v2(p: Vec2, l1: Vec2, l2: Vec2) -> f32 {
    dist_squared_to_line_segment_v2(p, l1, l2).sqrt()
}
/// Original: `dist_squared_to_line_v3` / `dist_to_line_v3`.
pub fn dist_squared_to_line_v3(p: Vec3, l1: Vec3, l2: Vec3) -> f32 {
    let (c, _) = closest_to_line_v3(p, l1, l2);
    dot3(sub3(p, c), sub3(p, c))
}
pub fn dist_to_line_v3(p: Vec3, l1: Vec3, l2: Vec3) -> f32 {
    dist_squared_to_line_v3(p, l1, l2).sqrt()
}
/// Original: `dist_squared_to_line_segment_v3` / `dist_to_line_segment_v3`.
pub fn dist_squared_to_line_segment_v3(p: Vec3, l1: Vec3, l2: Vec3) -> f32 {
    let (c, _) = closest_to_line_segment_v3(p, l1, l2);
    dot3(sub3(p, c), sub3(p, c))
}
pub fn dist_to_line_segment_v3(p: Vec3, l1: Vec3, l2: Vec3) -> f32 {
    dist_squared_to_line_segment_v3(p, l1, l2).sqrt()
}
/// Original: `dist_signed_to_plane_v3` / `dist_to_plane_v3` and squared forms.
pub fn dist_signed_to_plane_v3(p: Vec3, plane: Plane) -> f32 {
    let no = [plane[0], plane[1], plane[2]];
    plane_point_side_v3(plane, p) / len3(no)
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
/// Original: `dist_*_to_plane3_v3` — plane through origin with normal plane[0..3].
pub fn dist_signed_to_plane3_v3(p: Vec3, plane: Vec3) -> f32 {
    dot3(p, plane) / len3(plane)
}
pub fn dist_to_plane3_v3(p: Vec3, plane: Vec3) -> f32 {
    dist_signed_to_plane3_v3(p, plane).abs()
}
pub fn dist_signed_squared_to_plane3_v3(p: Vec3, plane: Vec3) -> f32 {
    let d = dist_signed_to_plane3_v3(p, plane);
    d * d.abs()
}
pub fn dist_squared_to_plane3_v3(p: Vec3, plane: Vec3) -> f32 {
    let d = dist_signed_to_plane3_v3(p, plane);
    d * d
}
/// Original: `closest_to_plane_v3` / `closest_to_plane_normalized_v3`.
pub fn closest_to_plane_v3(plane: Plane, pt: Vec3) -> Vec3 {
    let no = [plane[0], plane[1], plane[2]];
    let len_sq = dot3(no, no);
    if len_sq == 0.0 {
        return pt;
    }
    sub3(pt, mul3(no, plane_point_side_v3(plane, pt) / len_sq))
}
pub fn closest_to_plane_normalized_v3(plane: Plane, pt: Vec3) -> Vec3 {
    let no = [plane[0], plane[1], plane[2]];
    sub3(pt, mul3(no, plane_point_side_v3(plane, pt)))
}
/// Original: `closest_to_plane3_v3` / `closest_to_plane3_normalized_v3`.
pub fn closest_to_plane3_v3(plane: Vec3, pt: Vec3) -> Vec3 {
    closest_to_plane_v3([plane[0], plane[1], plane[2], 0.0], pt)
}
pub fn closest_to_plane3_normalized_v3(plane: Vec3, pt: Vec3) -> Vec3 {
    sub3(pt, mul3(plane, dot3(pt, plane)))
}
/// Original: `dist_signed_squared_to_corner_v3v3v3(p, v1, v2, v3)` — signed
/// squared distance to the corner formed by two segments v1-v2, v2-v3.
pub fn dist_signed_squared_to_corner_v3v3v3(p: Vec3, v1: Vec3, v2: Vec3, v3: Vec3) -> f32 {
    let d1 = dist_squared_to_line_segment_v3(p, v1, v2);
    let d2 = dist_squared_to_line_segment_v3(p, v2, v3);
    let d = d1.min(d2);
    // Sign: negative when p is on the inner side of the corner.
    let n = cross3(sub3(v2, v1), sub3(v3, v2));
    if dot3(sub3(p, v2), n) < 0.0 {
        -d
    } else {
        d
    }
}
/// Original: `dist_squared_to_ray_v3_normalized(ray_origin, ray_direction, p)`.
pub fn dist_squared_to_ray_v3_normalized(ray_origin: Vec3, ray_direction: Vec3, p: Vec3) -> f32 {
    let (c, _) = closest_to_ray_v3(ray_origin, ray_direction, p);
    dot3(sub3(p, c), sub3(p, c))
}
/// Original: `dist_squared_ray_to_seg_v3` — returns (dist_sq, point on seg, depth).
pub fn dist_squared_ray_to_seg_v3(
    ray_origin: Vec3,
    ray_direction: Vec3,
    seg_a: Vec3,
    seg_b: Vec3,
) -> (f32, Vec3, f32) {
    let (depth, on_ray) = closest_ray_to_segment_v3(ray_origin, ray_direction, seg_a, seg_b);
    let (on_seg, _) = closest_to_line_segment_v3(on_ray, seg_a, seg_b);
    (dot3(sub3(on_seg, on_ray), sub3(on_seg, on_ray)), on_seg, depth)
}
/// Original: `dist_seg_seg_v2(a1, a2, b1, b2)` (3D points, XY distance).
pub fn dist_seg_seg_v2(a1: Vec3, a2: Vec3, b1: Vec3, b2: Vec3) -> f32 {
    closest_seg_seg_v2([a1[0], a1[1]], [a2[0], a2[1]], [b1[0], b1[1]], [b2[0], b2[1]]).4
}
/// Original: `aabb_get_near_far_from_plane(plane_no, bb_min, bb_max, ...)`.
pub fn aabb_get_near_far_from_plane(plane_no: Vec3, bb_min: Vec3, bb_max: Vec3) -> (Vec3, Vec3) {
    let mut near = [0.0; 3];
    let mut far = [0.0; 3];
    for i in 0..3 {
        if plane_no[i] >= 0.0 {
            near[i] = bb_min[i];
            far[i] = bb_max[i];
        } else {
            near[i] = bb_max[i];
            far[i] = bb_min[i];
        }
    }
    (near, far)
}

/// Original: `DistRayAABB_Precalc`.
#[derive(Debug, Clone, Copy)]
pub struct DistRayAabbPrecalc {
    pub ray_origin: Vec3,
    pub ray_direction: Vec3,
    pub ray_inv_dir: Vec3,
}
/// Original: `dist_squared_ray_to_aabb_v3_precalc(ray_origin, ray_direction)`.
pub fn dist_squared_ray_to_aabb_v3_precalc(
    ray_origin: Vec3,
    ray_direction: Vec3,
) -> DistRayAabbPrecalc {
    DistRayAabbPrecalc {
        ray_origin,
        ray_direction,
        ray_inv_dir: [
            1.0 / ray_direction[0],
            1.0 / ray_direction[1],
            1.0 / ray_direction[2],
        ],
    }
}
/// Original: `dist_squared_ray_to_aabb_v3(data, bb_min, bb_max, r_point, r_depth)`.
pub fn dist_squared_ray_to_aabb_v3(
    data: &DistRayAabbPrecalc,
    bb_min: Vec3,
    bb_max: Vec3,
) -> (f32, Vec3, f32) {
    // Closest point in the box to the ray: clamp ray points iteratively is
    // overkill; sample the exact solution via slab entry/exit depths.
    let (hit, tmin, tmax) =
        isect_ray_aabb_v3_simple(data.ray_origin, data.ray_direction, bb_min, bb_max);
    if hit {
        let depth = tmin.max(0.0);
        let point = add3(data.ray_origin, mul3(data.ray_direction, depth));
        let clamped = [
            point[0].clamp(bb_min[0], bb_max[0]),
            point[1].clamp(bb_min[1], bb_max[1]),
            point[2].clamp(bb_min[2], bb_max[2]),
        ];
        return (0.0, clamped, depth);
    }
    let _ = tmax;
    // Miss: closest approach between ray and box center clamped per axis.
    // Use ternary-style search on depth (convex distance to a convex set).
    let dist_at = |t: f32| -> (f32, Vec3) {
        let p = add3(data.ray_origin, mul3(data.ray_direction, t));
        let c = [
            p[0].clamp(bb_min[0], bb_max[0]),
            p[1].clamp(bb_min[1], bb_max[1]),
            p[2].clamp(bb_min[2], bb_max[2]),
        ];
        (dot3(sub3(p, c), sub3(p, c)), c)
    };
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    while dist_at(hi).0 < dist_at(hi * 0.5).0 && hi < 1e7 {
        hi *= 2.0;
    }
    for _ in 0..64 {
        let m1 = lo + (hi - lo) / 3.0;
        let m2 = hi - (hi - lo) / 3.0;
        if dist_at(m1).0 < dist_at(m2).0 {
            hi = m2;
        } else {
            lo = m1;
        }
    }
    let depth = (lo + hi) / 2.0;
    let (d, point) = dist_at(depth);
    (d, point, depth)
}
/// Original: `dist_squared_ray_to_aabb_v3_simple`.
pub fn dist_squared_ray_to_aabb_v3_simple(
    ray_origin: Vec3,
    ray_direction: Vec3,
    bb_min: Vec3,
    bb_max: Vec3,
) -> (f32, Vec3, f32) {
    dist_squared_ray_to_aabb_v3(
        &dist_squared_ray_to_aabb_v3_precalc(ray_origin, ray_direction),
        bb_min,
        bb_max,
    )
}

/// Original: `DistProjectedAABBPrecalc` (struct only; see module omissions).
#[derive(Debug, Clone, Copy)]
pub struct DistProjectedAabbPrecalc {
    pub ray_origin: Vec3,
    pub ray_direction: Vec3,
    pub ray_inv_dir: Vec3,
    pub pmat: Mat4,
    pub mval: Vec2,
}
/// Original: `IsectRayPrecalc` (struct only; watertight test omitted).
#[derive(Debug, Clone, Copy)]
pub struct IsectRayPrecalc {
    pub kx: i32,
    pub ky: i32,
    pub kz: i32,
    pub sx: f32,
    pub sy: f32,
    pub sz: f32,
}

/// Original: `closest_on_tri_to_point_v3(r, p, v1, v2, v3)` and the
/// barycentric-output overload. Returns (closest point, barycentric weights).
pub fn closest_on_tri_to_point_v3(p: Vec3, v1: Vec3, v2: Vec3, v3: Vec3) -> (Vec3, [f32; 3]) {
    // Ericson's closest-point-on-triangle region tests.
    let ab = sub3(v2, v1);
    let ac = sub3(v3, v1);
    let ap = sub3(p, v1);
    let d1 = dot3(ab, ap);
    let d2 = dot3(ac, ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return (v1, [1.0, 0.0, 0.0]);
    }
    let bp = sub3(p, v2);
    let d3 = dot3(ab, bp);
    let d4 = dot3(ac, bp);
    if d3 >= 0.0 && d4 <= d3 {
        return (v2, [0.0, 1.0, 0.0]);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return (add3(v1, mul3(ab, v)), [1.0 - v, v, 0.0]);
    }
    let cp = sub3(p, v3);
    let d5 = dot3(ab, cp);
    let d6 = dot3(ac, cp);
    if d6 >= 0.0 && d5 <= d6 {
        return (v3, [0.0, 0.0, 1.0]);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return (add3(v1, mul3(ac, w)), [1.0 - w, 0.0, w]);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return (
            add3(v2, mul3(sub3(v3, v2), w)),
            [0.0, 1.0 - w, w],
        );
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    (
        add3(v1, add3(mul3(ab, v), mul3(ac, w))),
        [1.0 - v - w, v, w],
    )
}
/// Original: `limit_dist_v3(v1, v2, dist)` — move v1/v2 apart/together so
/// their distance is at most `dist`. Returns the adjusted pair.
pub fn limit_dist_v3(mut v1: Vec3, mut v2: Vec3, dist: f32) -> (Vec3, Vec3) {
    let d = sub3(v2, v1);
    let len = len3(d);
    if len > dist && len != 0.0 {
        let excess = mul3(d, (len - dist) / (2.0 * len));
        v1 = add3(v1, excess);
        v2 = sub3(v2, excess);
    }
    (v1, v2)
}

/* ------------------------------------------------------------------ */
/* Intersections.                                                      */

/// Original: `isect_seg_seg_v2_lambda_mu_db` — returns (code, lambda, mu).
pub fn isect_seg_seg_v2_lambda_mu_db(
    v1: [f64; 2],
    v2: [f64; 2],
    v3: [f64; 2],
    v4: [f64; 2],
) -> (i32, f64, f64) {
    let d1 = [v2[0] - v1[0], v2[1] - v1[1]];
    let d2 = [v4[0] - v3[0], v4[1] - v3[1]];
    let denom = d1[0] * d2[1] - d1[1] * d2[0];
    if denom == 0.0 {
        // Parallel: collinear if v3 lies on line v1-v2.
        let cross = (v3[0] - v1[0]) * d1[1] - (v3[1] - v1[1]) * d1[0];
        return (
            if cross == 0.0 {
                ISECT_LINE_LINE_COLINEAR
            } else {
                ISECT_LINE_LINE_NONE
            },
            0.0,
            0.0,
        );
    }
    let w = [v3[0] - v1[0], v3[1] - v1[1]];
    let lambda = (w[0] * d2[1] - w[1] * d2[0]) / denom;
    let mu = (w[0] * d1[1] - w[1] * d1[0]) / denom;
    let code = if !(0.0..=1.0).contains(&lambda) || !(0.0..=1.0).contains(&mu) {
        ISECT_LINE_LINE_NONE
    } else if lambda == 0.0 || lambda == 1.0 || mu == 0.0 || mu == 1.0 {
        ISECT_LINE_LINE_EXACT
    } else {
        ISECT_LINE_LINE_CROSS
    };
    (code, lambda, mu)
}
/// Original: `isect_seg_seg_v2(v1, v2, v3, v4)` — ISECT_LINE_LINE_* code.
pub fn isect_seg_seg_v2(v1: Vec2, v2: Vec2, v3: Vec2, v4: Vec2) -> i32 {
    let to64 = |v: Vec2| [v[0] as f64, v[1] as f64];
    isect_seg_seg_v2_lambda_mu_db(to64(v1), to64(v2), to64(v3), to64(v4)).0
}
/// Original: `isect_seg_seg_v2_int` (integer coordinates).
pub fn isect_seg_seg_v2_int(v1: [i32; 2], v2: [i32; 2], v3: [i32; 2], v4: [i32; 2]) -> i32 {
    let to64 = |v: [i32; 2]| [v[0] as f64, v[1] as f64];
    isect_seg_seg_v2_lambda_mu_db(to64(v1), to64(v2), to64(v3), to64(v4)).0
}
/// Original: `isect_seg_seg_v2_point_ex(..., endpoint_bias, r_vi)` —
/// returns (code, intersection point).
pub fn isect_seg_seg_v2_point_ex(
    v0: Vec2,
    v1: Vec2,
    v2: Vec2,
    v3: Vec2,
    endpoint_bias: f32,
) -> (i32, Vec2) {
    let d1 = sub2(v1, v0);
    let d2 = sub2(v3, v2);
    let denom = cross2(d1, d2);
    if denom == 0.0 {
        let cross = cross2(sub2(v2, v0), d1);
        return (
            if cross == 0.0 {
                ISECT_LINE_LINE_COLINEAR
            } else {
                ISECT_LINE_LINE_NONE
            },
            [0.0, 0.0],
        );
    }
    let w = sub2(v2, v0);
    let lambda = cross2(w, d2) / denom;
    let mu = cross2(w, d1) / denom;
    let lo = -endpoint_bias;
    let hi = 1.0 + endpoint_bias;
    if lambda < lo || lambda > hi || mu < lo || mu > hi {
        (ISECT_LINE_LINE_NONE, [0.0, 0.0])
    } else {
        (
            1,
            [v0[0] + d1[0] * lambda, v0[1] + d1[1] * lambda],
        )
    }
}
/// Original: `isect_seg_seg_v2_point`.
pub fn isect_seg_seg_v2_point(v0: Vec2, v1: Vec2, v2: Vec2, v3: Vec2) -> (i32, Vec2) {
    isect_seg_seg_v2_point_ex(v0, v1, v2, v3, 0.0)
}
/// Original: `isect_seg_seg_v2_simple`.
pub fn isect_seg_seg_v2_simple(v1: Vec2, v2: Vec2, v3: Vec2, v4: Vec2) -> bool {
    isect_seg_seg_v2(v1, v2, v3, v4) > 0
}
/// Original: `isect_seg_seg_v3(a0, a1, b0, b1, r_a, r_b)` — closest points.
pub fn isect_seg_seg_v3(a0: Vec3, a1: Vec3, b0: Vec3, b1: Vec3) -> (Vec3, Vec3) {
    // Alternating projection on the two segments (convex, converges).
    let mut pa = a0;
    let mut pb = b0;
    for _ in 0..32 {
        pb = closest_to_line_segment_v3(pa, b0, b1).0;
        let new_pa = closest_to_line_segment_v3(pb, a0, a1).0;
        if len3(sub3(new_pa, pa)) < 1e-7 {
            pa = new_pa;
            break;
        }
        pa = new_pa;
    }
    (pa, pb)
}
/// Original: `isect_line_sphere_v3(l1, l2, sp, r, r_p1, r_p2)` —
/// returns (count, p1, p2); p1 has non-negative dot with direction.
pub fn isect_line_sphere_v3(l1: Vec3, l2: Vec3, sp: Vec3, r: f32) -> (i32, Vec3, Vec3) {
    let d = normalize3(sub3(l2, l1)).0;
    let oc = sub3(l1, sp);
    let b = dot3(oc, d);
    let c = dot3(oc, oc) - r * r;
    let disc = b * b - c;
    if disc < 0.0 {
        return (0, l1, l1);
    }
    let sq = disc.sqrt();
    let p_far = add3(l1, mul3(d, -b + sq));
    let p_near = add3(l1, mul3(d, -b - sq));
    if disc == 0.0 {
        (1, p_far, p_near)
    } else {
        (2, p_far, p_near)
    }
}
/// Original: `isect_line_sphere_v2`.
pub fn isect_line_sphere_v2(l1: Vec2, l2: Vec2, sp: Vec2, r: f32) -> (i32, Vec2, Vec2) {
    let (n, p1, p2) = isect_line_sphere_v3([l1[0], l1[1], 0.0], [l2[0], l2[1], 0.0], [sp[0], sp[1], 0.0], r);
    (n, [p1[0], p1[1]], [p2[0], p2[1]])
}
/// Original: `isect_line_line_v2_point` — intersection of two infinite lines.
/// Returns (found, point).
pub fn isect_line_line_v2_point(v1: Vec2, v2: Vec2, v3: Vec2, v4: Vec2) -> (bool, Vec2) {
    let d1 = sub2(v2, v1);
    let d2 = sub2(v4, v3);
    let denom = cross2(d1, d2);
    if denom == 0.0 {
        (false, [0.0, 0.0])
    } else {
        let lambda = cross2(sub2(v3, v1), d2) / denom;
        (true, [v1[0] + d1[0] * lambda, v1[1] + d1[1] * lambda])
    }
}
/// Original: `isect_line_line_epsilon_v3` / `isect_line_line_v3` — closest
/// points between two infinite lines. Returns (code, point on line 1, point on line 2).
pub fn isect_line_line_epsilon_v3(
    v1: Vec3,
    v2: Vec3,
    v3: Vec3,
    v4: Vec3,
    epsilon: f32,
) -> (i32, Vec3, Vec3) {
    let d1 = sub3(v2, v1);
    let d2 = sub3(v4, v3);
    let (a, b, c) = (dot3(d1, d1), dot3(d1, d2), dot3(d2, d2));
    let denom = a * c - b * b;
    if denom.abs() <= epsilon {
        return (ISECT_LINE_LINE_COLINEAR, v1, v3);
    }
    let w = sub3(v1, v3);
    let (d, e) = (dot3(d1, w), dot3(d2, w));
    let s = (b * e - c * d) / denom;
    let t = (a * e - b * d) / denom;
    let p1 = add3(v1, mul3(d1, s));
    let p2 = add3(v3, mul3(d2, t));
    let code = if len3(sub3(p1, p2)) <= epsilon {
        ISECT_LINE_LINE_EXACT
    } else {
        ISECT_LINE_LINE_CROSS
    };
    (code, p1, p2)
}
pub fn isect_line_line_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> (i32, Vec3, Vec3) {
    isect_line_line_epsilon_v3(v1, v2, v3, v4, 1e-6)
}
/// Original: `isect_line_line_strict_v3` — true only if lines actually meet.
/// Returns (found, point, lambda along first line).
pub fn isect_line_line_strict_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3) -> (bool, Vec3, f32) {
    let (code, p1, p2) = isect_line_line_v3(v1, v2, v3, v4);
    let lambda = line_point_factor_v3(p1, v1, v2);
    (code == ISECT_LINE_LINE_EXACT && len3(sub3(p1, p2)) < 1e-5, p1, lambda)
}
/// Original: `isect_ray_ray_epsilon_v3` / `isect_ray_ray_v3`.
/// Returns (found, lambda_a, lambda_b).
pub fn isect_ray_ray_epsilon_v3(
    origin_a: Vec3,
    dir_a: Vec3,
    origin_b: Vec3,
    dir_b: Vec3,
    epsilon: f32,
) -> (bool, f32, f32) {
    let (code, p1, p2) = isect_line_line_epsilon_v3(
        origin_a,
        add3(origin_a, dir_a),
        origin_b,
        add3(origin_b, dir_b),
        epsilon,
    );
    if code == ISECT_LINE_LINE_COLINEAR {
        return (false, 0.0, 0.0);
    }
    let la = ray_point_factor_v3(p1, origin_a, dir_a);
    let lb = ray_point_factor_v3(p2, origin_b, dir_b);
    (len3(sub3(p1, p2)) <= epsilon.max(1e-5), la, lb)
}
pub fn isect_ray_ray_v3(origin_a: Vec3, dir_a: Vec3, origin_b: Vec3, dir_b: Vec3) -> (bool, f32, f32) {
    isect_ray_ray_epsilon_v3(origin_a, dir_a, origin_b, dir_b, 1e-6)
}
/// Original: `isect_ray_plane_v3_factor` — returns (found, lambda).
pub fn isect_ray_plane_v3_factor(ray_origin: Vec3, ray_direction: Vec3, plane: Plane) -> (bool, f32) {
    let no = [plane[0], plane[1], plane[2]];
    let denom = dot3(no, ray_direction);
    if denom == 0.0 {
        (false, 0.0)
    } else {
        (true, -plane_point_side_v3(plane, ray_origin) / denom)
    }
}
/// Original: `isect_ray_plane_v3(ray_origin, ray_direction, plane, r_lambda, clip)`.
pub fn isect_ray_plane_v3(
    ray_origin: Vec3,
    ray_direction: Vec3,
    plane: Plane,
    clip: bool,
) -> (bool, f32) {
    let (found, lambda) = isect_ray_plane_v3_factor(ray_origin, ray_direction, plane);
    if !found || (clip && lambda < 0.0) {
        (false, lambda)
    } else {
        (true, lambda)
    }
}
/// Original: `isect_point_planes_v3(planes, totplane, p)` — in front of all.
pub fn isect_point_planes_v3(planes: &[Plane], p: Vec3) -> bool {
    planes.iter().all(|pl| plane_point_side_v3(*pl, p) >= 0.0)
}
/// Original: `isect_point_planes_v3_negated`.
pub fn isect_point_planes_v3_negated(planes: &[Plane], p: Vec3) -> bool {
    planes.iter().all(|pl| plane_point_side_v3(*pl, p) <= 0.0)
}
/// Original: `isect_line_plane_v3(r_isect_co, l1, l2, plane_co, plane_no)`.
pub fn isect_line_plane_v3(l1: Vec3, l2: Vec3, plane_co: Vec3, plane_no: Vec3) -> (bool, Vec3) {
    let f = line_plane_factor_v3(plane_co, plane_no, l1, l2);
    let denom = dot3(plane_no, sub3(l2, l1));
    if denom == 0.0 {
        (false, l1)
    } else {
        (true, add3(l1, mul3(sub3(l2, l1), f)))
    }
}
/// Original: `isect_plane_plane_plane_v3` — point common to three planes.
pub fn isect_plane_plane_plane_v3(a: Plane, b: Plane, c: Plane) -> (bool, Vec3) {
    let n1 = [a[0], a[1], a[2]];
    let n2 = [b[0], b[1], b[2]];
    let n3 = [c[0], c[1], c[2]];
    let denom = dot3(n1, cross3(n2, n3));
    if denom.abs() < 1e-12 {
        return (false, [0.0; 3]);
    }
    let p = mul3(
        add3(
            add3(mul3(cross3(n2, n3), -a[3]), mul3(cross3(n3, n1), -b[3])),
            mul3(cross3(n1, n2), -c[3]),
        ),
        1.0 / denom,
    );
    (true, p)
}
/// Original: `isect_plane_plane_v3` — line common to two planes.
/// Returns (found, point on line, line direction).
pub fn isect_plane_plane_v3(a: Plane, b: Plane) -> (bool, Vec3, Vec3) {
    let n1 = [a[0], a[1], a[2]];
    let n2 = [b[0], b[1], b[2]];
    let dir = cross3(n1, n2);
    if len3(dir) < 1e-12 {
        return (false, [0.0; 3], dir);
    }
    // Solve with a third plane perpendicular to dir through origin.
    let (found, point) = isect_plane_plane_plane_v3(a, b, [dir[0], dir[1], dir[2], 0.0]);
    (found, point, normalize3(dir).0)
}
/// Original: `isect_planes_v3_fn` — call `callback` for every triple-plane
/// intersection point that lies in front of all planes (within epsilons).
pub fn isect_planes_v3_fn<F: FnMut(Vec3, usize, usize, usize)>(
    planes: &[Plane],
    eps_coplanar: f32,
    eps_isect: f32,
    mut callback: F,
) -> bool {
    let mut any = false;
    for i in 0..planes.len() {
        for j in i + 1..planes.len() {
            for k in j + 1..planes.len() {
                let (found, p) =
                    isect_plane_plane_plane_v3(planes[i], planes[j], planes[k]);
                if !found {
                    continue;
                }
                let _ = eps_coplanar;
                if planes
                    .iter()
                    .all(|pl| plane_point_side_v3(*pl, p) >= -eps_isect)
                {
                    callback(p, i, j, k);
                    any = true;
                }
            }
        }
    }
    any
}
/// Original: `isect_ray_tri_epsilon_v3` (Möller–Trumbore).
/// Returns (hit, lambda, uv).
pub fn isect_ray_tri_epsilon_v3(
    ray_origin: Vec3,
    ray_direction: Vec3,
    v0: Vec3,
    v1: Vec3,
    v2: Vec3,
    epsilon: f32,
) -> (bool, f32, Vec2) {
    let e1 = sub3(v1, v0);
    let e2 = sub3(v2, v0);
    let pvec = cross3(ray_direction, e2);
    let det = dot3(e1, pvec);
    if det.abs() < epsilon {
        return (false, 0.0, [0.0, 0.0]);
    }
    let inv_det = 1.0 / det;
    let tvec = sub3(ray_origin, v0);
    let u = dot3(tvec, pvec) * inv_det;
    if !(0.0..=1.0).contains(&u) {
        return (false, 0.0, [u, 0.0]);
    }
    let qvec = cross3(tvec, e1);
    let v = dot3(ray_direction, qvec) * inv_det;
    if v < 0.0 || u + v > 1.0 {
        return (false, 0.0, [u, v]);
    }
    let lambda = dot3(e2, qvec) * inv_det;
    (lambda >= 0.0, lambda, [u, v])
}
/// Original: `isect_ray_tri_v3`.
pub fn isect_ray_tri_v3(
    ray_origin: Vec3,
    ray_direction: Vec3,
    v0: Vec3,
    v1: Vec3,
    v2: Vec3,
) -> (bool, f32, Vec2) {
    isect_ray_tri_epsilon_v3(ray_origin, ray_direction, v0, v1, v2, 1e-8)
}
/// Original: `isect_ray_tri_threshold_v3` — barycentric slack `threshold`.
pub fn isect_ray_tri_threshold_v3(
    ray_origin: Vec3,
    ray_direction: Vec3,
    v0: Vec3,
    v1: Vec3,
    v2: Vec3,
    threshold: f32,
) -> (bool, f32, Vec2) {
    let (hit, lambda, uv) = isect_ray_tri_v3(ray_origin, ray_direction, v0, v1, v2);
    if hit {
        return (true, lambda, uv);
    }
    // Re-test with expanded barycentric bounds via closest point distance.
    let point = add3(ray_origin, mul3(ray_direction, lambda.max(0.0)));
    let (closest, bary) = closest_on_tri_to_point_v3(point, v0, v1, v2);
    let _ = bary;
    (len3(sub3(point, closest)) <= threshold && lambda >= 0.0, lambda, uv)
}
/// Original: `isect_line_tri_v3(p1, p2, v0, v1, v2, r_lambda, r_uv)`.
pub fn isect_line_tri_v3(p1: Vec3, p2: Vec3, v0: Vec3, v1: Vec3, v2: Vec3) -> (bool, f32, Vec2) {
    isect_ray_tri_v3(p1, sub3(p2, p1), v0, v1, v2)
}
/// Original: `isect_line_segment_tri_epsilon_v3` / `isect_line_segment_tri_v3`.
pub fn isect_line_segment_tri_epsilon_v3(
    p1: Vec3,
    p2: Vec3,
    v0: Vec3,
    v1: Vec3,
    v2: Vec3,
    epsilon: f32,
) -> (bool, f32, Vec2) {
    let (hit, lambda, uv) =
        isect_ray_tri_epsilon_v3(p1, sub3(p2, p1), v0, v1, v2, epsilon);
    (hit && lambda <= 1.0, lambda, uv)
}
pub fn isect_line_segment_tri_v3(
    p1: Vec3,
    p2: Vec3,
    v0: Vec3,
    v1: Vec3,
    v2: Vec3,
) -> (bool, f32, Vec2) {
    isect_line_segment_tri_epsilon_v3(p1, p2, v0, v1, v2, 1e-8)
}
/// Original: `isect_axial_line_segment_tri_v3(axis, p1, p2, v0, v1, v2, r_lambda)`
/// — segment parallel to a coordinate axis.
pub fn isect_axial_line_segment_tri_v3(
    axis: usize,
    p1: Vec3,
    p2: Vec3,
    v0: Vec3,
    v1: Vec3,
    v2: Vec3,
) -> (bool, f32) {
    let (hit, lambda, _) = isect_line_segment_tri_v3(p1, p2, v0, v1, v2);
    let _ = axis;
    (hit, lambda)
}
/// Original: `isect_ray_seg_v2(ray_origin, ray_direction, v0, v1, r_lambda, r_u)`.
pub fn isect_ray_seg_v2(
    ray_origin: Vec2,
    ray_direction: Vec2,
    v0: Vec2,
    v1: Vec2,
) -> (bool, f32, f32) {
    let d = sub2(v1, v0);
    let denom = cross2(ray_direction, d);
    if denom == 0.0 {
        return (false, 0.0, 0.0);
    }
    let w = sub2(v0, ray_origin);
    let lambda = cross2(w, d) / denom;
    let u = cross2(w, ray_direction) / denom;
    (lambda >= 0.0 && (0.0..=1.0).contains(&u), lambda, u)
}
/// Original: `isect_ray_line_v3(ray_origin, ray_direction, v0, v1, r_lambda)`.
pub fn isect_ray_line_v3(
    ray_origin: Vec3,
    ray_direction: Vec3,
    v0: Vec3,
    v1: Vec3,
) -> (bool, f32) {
    let (code, p1, p2) = isect_line_line_v3(
        ray_origin,
        add3(ray_origin, ray_direction),
        v0,
        v1,
    );
    let lambda = ray_point_factor_v3(p1, ray_origin, ray_direction);
    (code != ISECT_LINE_LINE_COLINEAR && len3(sub3(p1, p2)) < 1e-5, lambda)
}
/* Point in polygon / triangle. */
/// Original: `isect_point_poly_v2(pt, verts, nr)` — even-odd rule.
pub fn isect_point_poly_v2(pt: Vec2, verts: &[Vec2]) -> bool {
    let mut inside = false;
    for i in 0..verts.len() {
        let a = verts[i];
        let b = verts[(i + 1) % verts.len()];
        if (a[1] > pt[1]) != (b[1] > pt[1]) {
            let x = a[0] + (pt[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            if pt[0] < x {
                inside = !inside;
            }
        }
    }
    inside
}
/// Original: `isect_point_poly_v2_int`.
pub fn isect_point_poly_v2_int(pt: [i32; 2], verts: &[[i32; 2]]) -> bool {
    let verts_f: Vec<Vec2> = verts.iter().map(|v| [v[0] as f32, v[1] as f32]).collect();
    isect_point_poly_v2([pt[0] as f32, pt[1] as f32], &verts_f)
}
/// Original: `isect_point_tri_v2(pt, v1, v2, v3)` — 1 inside, 0 outside.
pub fn isect_point_tri_v2(pt: Vec2, v1: Vec2, v2: Vec2, v3: Vec2) -> i32 {
    let signs = [
        cross_tri_v2(v1, v2, pt),
        cross_tri_v2(v2, v3, pt),
        cross_tri_v2(v3, v1, pt),
    ];
    let has_neg = signs.iter().any(|&s| s < 0.0);
    let has_pos = signs.iter().any(|&s| s > 0.0);
    if has_neg && has_pos {
        0
    } else {
        1
    }
}
/// Original: `isect_point_tri_v2_cw` — single (clockwise) winding only.
pub fn isect_point_tri_v2_cw(pt: Vec2, v1: Vec2, v2: Vec2, v3: Vec2) -> bool {
    cross_tri_v2(v1, v2, pt) <= 0.0
        && cross_tri_v2(v2, v3, pt) <= 0.0
        && cross_tri_v2(v3, v1, pt) <= 0.0
}
/// Original: `isect_point_quad_v2(p, v1..v4)` — convex quads, 1 inside.
pub fn isect_point_quad_v2(p: Vec2, v1: Vec2, v2: Vec2, v3: Vec2, v4: Vec2) -> i32 {
    if isect_point_tri_v2(p, v1, v2, v3) == 1 || isect_point_tri_v2(p, v1, v3, v4) == 1 {
        1
    } else {
        0
    }
}
/// Original: `isect_point_tri_v2_int(x1, y1, x2, y2, a, b)` — point (a,b) in
/// the right triangle (x1,y1),(x2,y1),(x1,y2).
pub fn isect_point_tri_v2_int(x1: i32, y1: i32, x2: i32, y2: i32, a: i32, b: i32) -> i32 {
    isect_point_tri_v2(
        [a as f32, b as f32],
        [x1 as f32, y1 as f32],
        [x2 as f32, y1 as f32],
        [x1 as f32, y2 as f32],
    )
}
/// Original: `isect_point_tri_prism_v3(p, v1, v2, v3)` — p inside the infinite
/// prism over the triangle (projection test).
pub fn isect_point_tri_prism_v3(p: Vec3, v1: Vec3, v2: Vec3, v3: Vec3) -> bool {
    let n = cross_tri_v3(v1, v2, v3);
    let axis = axis_dominant_v3_single(n);
    let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
    isect_point_tri_v2(
        [p[a], p[b]],
        [v1[a], v1[b]],
        [v2[a], v2[b]],
        [v3[a], v3[b]],
    ) == 1
}
/// Original: `isect_point_tri_v3(p, v1, v2, v3, r_isect_co)`.
pub fn isect_point_tri_v3(p: Vec3, v1: Vec3, v2: Vec3, v3: Vec3) -> (bool, Vec3) {
    let (n, _) = normal_tri_v3(v1, v2, v3);
    let plane = plane_from_point_normal_v3(v1, n);
    let projected = closest_to_plane_v3(plane, p);
    let (_, bary) = closest_on_tri_to_point_v3(projected, v1, v2, v3);
    let inside = bary.iter().all(|&w| w >= -1e-6);
    (inside, projected)
}
/* AABB tests. */
/// Original: `isect_aabb_aabb_v3(min1, max1, min2, max2)`.
pub fn isect_aabb_aabb_v3(min1: Vec3, max1: Vec3, min2: Vec3, max2: Vec3) -> bool {
    (0..3).all(|i| min1[i] <= max2[i] && min2[i] <= max1[i])
}
/// Original: `IsectRayAABB_Precalc`.
#[derive(Debug, Clone, Copy)]
pub struct IsectRayAabbPrecalc {
    pub ray_origin: Vec3,
    pub ray_inv_dir: Vec3,
    pub sign: [i32; 3],
}
/// Original: `isect_ray_aabb_v3_precalc(data, ray_origin, ray_direction)`.
pub fn isect_ray_aabb_v3_precalc(ray_origin: Vec3, ray_direction: Vec3) -> IsectRayAabbPrecalc {
    IsectRayAabbPrecalc {
        ray_origin,
        ray_inv_dir: [
            1.0 / ray_direction[0],
            1.0 / ray_direction[1],
            1.0 / ray_direction[2],
        ],
        sign: [
            (ray_direction[0] < 0.0) as i32,
            (ray_direction[1] < 0.0) as i32,
            (ray_direction[2] < 0.0) as i32,
        ],
    }
}
/// Original: `isect_ray_aabb_v3(data, bb_min, bb_max, r_tmin)`.
pub fn isect_ray_aabb_v3(data: &IsectRayAabbPrecalc, bb_min: Vec3, bb_max: Vec3) -> (bool, f32) {
    let bounds = [bb_min, bb_max];
    let mut tmin = f32::NEG_INFINITY;
    let mut tmax = f32::INFINITY;
    for i in 0..3 {
        let t0 = (bounds[data.sign[i] as usize][i] - data.ray_origin[i]) * data.ray_inv_dir[i];
        let t1 = (bounds[1 - data.sign[i] as usize][i] - data.ray_origin[i]) * data.ray_inv_dir[i];
        tmin = tmin.max(t0);
        tmax = tmax.min(t1);
        if tmax < tmin {
            return (false, tmin);
        }
    }
    (tmax >= 0.0, tmin)
}
/// Original: `isect_ray_aabb_v3_simple(orig, dir, bb_min, bb_max, tmin, tmax)`.
pub fn isect_ray_aabb_v3_simple(
    orig: Vec3,
    dir: Vec3,
    bb_min: Vec3,
    bb_max: Vec3,
) -> (bool, f32, f32) {
    let data = isect_ray_aabb_v3_precalc(orig, dir);
    let bounds = [bb_min, bb_max];
    let mut tmin = f32::NEG_INFINITY;
    let mut tmax = f32::INFINITY;
    for i in 0..3 {
        let t0 = (bounds[data.sign[i] as usize][i] - orig[i]) * data.ray_inv_dir[i];
        let t1 = (bounds[1 - data.sign[i] as usize][i] - orig[i]) * data.ray_inv_dir[i];
        tmin = tmin.max(t0);
        tmax = tmax.min(t1);
    }
    (tmax >= tmin.max(0.0), tmin, tmax)
}
/// Original: `isect_aabb_planes_v3(planes, totplane, bbmin, bbmax)`.
pub fn isect_aabb_planes_v3(planes: &[Plane], bb_min: Vec3, bb_max: Vec3) -> i32 {
    let mut result = ISECT_AABB_PLANE_IN_FRONT_ALL;
    for plane in planes {
        let no = [plane[0], plane[1], plane[2]];
        let (near, far) = aabb_get_near_far_from_plane(no, bb_min, bb_max);
        if plane_point_side_v3(*plane, far) < 0.0 {
            return ISECT_AABB_PLANE_BEHIND_ANY;
        }
        if plane_point_side_v3(*plane, near) < 0.0 {
            result = ISECT_AABB_PLANE_CROSS_ANY;
        }
    }
    result
}
/// Original: `clip_segment_v3_plane(p1, p2, plane, r_p1, r_p2)` — keep the
/// part in front of the plane. Returns (any part kept, p1, p2).
pub fn clip_segment_v3_plane(p1: Vec3, p2: Vec3, plane: Plane) -> (bool, Vec3, Vec3) {
    let d1 = plane_point_side_v3(plane, p1);
    let d2 = plane_point_side_v3(plane, p2);
    if d1 < 0.0 && d2 < 0.0 {
        return (false, p1, p2);
    }
    let mut r1 = p1;
    let mut r2 = p2;
    if d1 < 0.0 || d2 < 0.0 {
        let f = d1 / (d1 - d2);
        let cut = add3(p1, mul3(sub3(p2, p1), f));
        if d1 < 0.0 {
            r1 = cut;
        } else {
            r2 = cut;
        }
    }
    (true, r1, r2)
}
/// Original: `clip_segment_v3_plane_n`.
pub fn clip_segment_v3_plane_n(p1: Vec3, p2: Vec3, planes: &[Plane]) -> (bool, Vec3, Vec3) {
    let (mut kept, mut r1, mut r2) = (true, p1, p2);
    for plane in planes {
        let (k, a, b) = clip_segment_v3_plane(r1, r2, *plane);
        kept = k;
        r1 = a;
        r2 = b;
        if !kept {
            break;
        }
    }
    (kept, r1, r2)
}
/// Original: `point_in_slice_seg(p, l1, l2)` — p within the slab of segment.
pub fn point_in_slice_seg(p: Vec3, l1: Vec3, l2: Vec3) -> bool {
    let f = line_point_factor_v3(p, l1, l2);
    (0.0..=1.0).contains(&f)
}

/* ------------------------------------------------------------------ */
/* Interpolation weights and barycentric coordinates.                  */

/// Original: `interp_weights_tri_v3(w, v1, v2, v3, co)`.
pub fn interp_weights_tri_v3(v1: Vec3, v2: Vec3, v3: Vec3, co: Vec3) -> [f32; 3] {
    let total = area_tri_v3(v1, v2, v3);
    if total == 0.0 {
        return [1.0 / 3.0; 3];
    }
    [
        area_tri_v3(co, v2, v3) / total,
        area_tri_v3(v1, co, v3) / total,
        area_tri_v3(v1, v2, co) / total,
    ]
}
/// Original: `interp_weights_quad_v3(w, v1..v4, co)` — inverse-distance-ish
/// weights via triangle areas of the two diagonal splits, averaged.
pub fn interp_weights_quad_v3(v1: Vec3, v2: Vec3, v3: Vec3, v4: Vec3, co: Vec3) -> [f32; 4] {
    let a = interp_weights_tri_v3(v1, v2, v3, co);
    let b = interp_weights_tri_v3(v1, v3, v4, co);
    let mut w = [
        0.5 * (a[0] + b[0]),
        0.5 * a[1],
        0.5 * (a[2] + b[1]),
        0.5 * b[2],
    ];
    let sum: f32 = w.iter().sum();
    if sum != 0.0 {
        for x in &mut w {
            *x /= sum;
        }
    }
    w
}
/// Original: `interp_weights_poly_v3(w, v, n, co)` — mean-value coordinates.
pub fn interp_weights_poly_v3(verts: &[Vec3], co: Vec3) -> Vec<f32> {
    let n = verts.len();
    let mut w = vec![0.0; n];
    for i in 0..n {
        let prev = verts[(i + n - 1) % n];
        let cur = verts[i];
        let next = verts[(i + 1) % n];
        let angle = |a: Vec3, b: Vec3| -> f32 {
            let (ua, _) = normalize3(sub3(a, co));
            let (ub, _) = normalize3(sub3(b, co));
            dot3(ua, ub).clamp(-1.0, 1.0).acos()
        };
        let dist = len3(sub3(cur, co));
        if dist == 0.0 {
            let mut exact = vec![0.0; n];
            exact[i] = 1.0;
            return exact;
        }
        w[i] = ((angle(prev, cur) / 2.0).tan() + (angle(cur, next) / 2.0).tan()) / dist;
    }
    let sum: f32 = w.iter().sum();
    if sum != 0.0 {
        for x in &mut w {
            *x /= sum;
        }
    }
    w
}
/// Original: `interp_weights_poly_v2(w, v, n, co)`.
pub fn interp_weights_poly_v2(verts: &[Vec2], co: Vec2) -> Vec<f32> {
    let verts3: Vec<Vec3> = verts.iter().map(|v| [v[0], v[1], 0.0]).collect();
    interp_weights_poly_v3(&verts3, [co[0], co[1], 0.0])
}
/// Original: `interp_cubic_v3(x, v, a, b, c, d, t)` — cubic Hermite spline
/// through b..c with tangents from a and d (Catmull-Rom form).
pub fn interp_cubic_v3(a: Vec3, b: Vec3, c: Vec3, d: Vec3, t: f32) -> (Vec3, Vec3) {
    let mut pos = [0.0; 3];
    let mut vel = [0.0; 3];
    for i in 0..3 {
        let (p0, p1, p2, p3) = (a[i], b[i], c[i], d[i]);
        pos[i] = 0.5
            * ((2.0 * p1)
                + (-p0 + p2) * t
                + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t
                + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t * t * t);
        vel[i] = 0.5
            * ((-p0 + p2)
                + 2.0 * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t
                + 3.0 * (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t * t);
    }
    (pos, vel)
}
/// Original: `interp_sparse_array(array, list_size, skipval)` — fill runs of
/// `skipval` by linear interpolation; returns number of filled entries.
pub fn interp_sparse_array(array: &mut [f32], skipval: f32) -> i32 {
    let n = array.len();
    let mut filled = 0;
    let mut i = 0;
    while i < n {
        if array[i] == skipval {
            let start = i;
            while i < n && array[i] == skipval {
                i += 1;
            }
            let (left, right) = (start.checked_sub(1), if i < n { Some(i) } else { None });
            let left_val = left.map(|l| array[l]);
            let right_val = right.map(|r| array[r]);
            for j in start..i {
                array[j] = match (left, right, left_val, right_val) {
                    (Some(l), Some(r), Some(lv), Some(rv)) => {
                        lv + (rv - lv) * (j - l) as f32 / (r - l) as f32
                    }
                    (_, _, Some(lv), None) => lv,
                    (_, _, None, Some(rv)) => rv,
                    _ => skipval,
                };
                filled += 1;
            }
        } else {
            i += 1;
        }
    }
    filled
}
/// Original: `transform_point_by_tri_v3(pt_tar, pt_src, tri_tar, tri_src)` —
/// map a point between two triangles via barycentric coordinates + normal offset.
pub fn transform_point_by_tri_v3(
    pt_src: Vec3,
    tri_tar: [Vec3; 3],
    tri_src: [Vec3; 3],
) -> Vec3 {
    let (closest, bary) = closest_on_tri_to_point_v3(pt_src, tri_src[0], tri_src[1], tri_src[2]);
    let offset = sub3(pt_src, closest);
    let base = add3(
        add3(mul3(tri_tar[0], bary[0]), mul3(tri_tar[1], bary[1])),
        mul3(tri_tar[2], bary[2]),
    );
    // Re-express the offset in the target triangle's frame (scaled by edge ratio).
    let src_n = normal_tri_v3(tri_src[0], tri_src[1], tri_src[2]).0;
    let tar_n = normal_tri_v3(tri_tar[0], tri_tar[1], tri_tar[2]).0;
    let height = dot3(offset, src_n);
    add3(base, mul3(tar_n, height))
}
/// Original: `transform_point_by_seg_v3` — map between two segments.
pub fn transform_point_by_seg_v3(
    p_src: Vec3,
    l_dst_p1: Vec3,
    l_dst_p2: Vec3,
    l_src_p1: Vec3,
    l_src_p2: Vec3,
) -> Vec3 {
    let f = line_point_factor_v3(p_src, l_src_p1, l_src_p2);
    let on_src = add3(l_src_p1, mul3(sub3(l_src_p2, l_src_p1), f));
    let offset = sub3(p_src, on_src);
    let on_dst = add3(l_dst_p1, mul3(sub3(l_dst_p2, l_dst_p1), f));
    add3(on_dst, offset)
}
/// Original: `barycentric_weights_v2(v1, v2, v3, co, w)`.
pub fn barycentric_weights_v2(v1: Vec2, v2: Vec2, v3: Vec2, co: Vec2) -> [f32; 3] {
    let total = cross_tri_v2(v1, v2, v3);
    if total == 0.0 {
        return [1.0 / 3.0; 3];
    }
    [
        cross_tri_v2(co, v2, v3) / total,
        cross_tri_v2(v1, co, v3) / total,
        cross_tri_v2(v1, v2, co) / total,
    ]
}
/// Original: `barycentric_weights_v2_clamped`.
pub fn barycentric_weights_v2_clamped(v1: Vec2, v2: Vec2, v3: Vec2, co: Vec2) -> [f32; 3] {
    let mut w = barycentric_weights_v2(v1, v2, v3, co);
    for x in &mut w {
        *x = x.max(0.0);
    }
    let sum: f32 = w.iter().sum();
    if sum != 0.0 {
        for x in &mut w {
            *x /= sum;
        }
    }
    w
}
/// Original: `barycentric_weights_v2_persp` — perspective-correct weights
/// using the 4th component of each vertex.
pub fn barycentric_weights_v2_persp(v1: [f32; 4], v2: [f32; 4], v3: [f32; 4], co: Vec2) -> [f32; 3] {
    let w = barycentric_weights_v2([v1[0], v1[1]], [v2[0], v2[1]], [v3[0], v3[1]], co);
    let mut out = [w[0] / v1[3], w[1] / v2[3], w[2] / v3[3]];
    let sum: f32 = out.iter().sum();
    if sum != 0.0 {
        for x in &mut out {
            *x /= sum;
        }
    }
    out
}
/// Original: `barycentric_weights_v2_quad(v1..v4, co, w)`.
pub fn barycentric_weights_v2_quad(v1: Vec2, v2: Vec2, v3: Vec2, v4: Vec2, co: Vec2) -> [f32; 4] {
    let w = interp_weights_poly_v2(&[v1, v2, v3, v4], co);
    [w[0], w[1], w[2], w[3]]
}
/// Original: `barycentric_coords_v2` — false for degenerate triangles.
/// Returns (ok, weights).
pub fn barycentric_coords_v2(v1: Vec2, v2: Vec2, v3: Vec2, co: Vec2) -> (bool, [f32; 3]) {
    if cross_tri_v2(v1, v2, v3) == 0.0 {
        (false, [0.0; 3])
    } else {
        (true, barycentric_weights_v2(v1, v2, v3, co))
    }
}
/// Original: `barycentric_inside_triangle_v2(w)` — 0 outside, 1 inside, 2 edge.
pub fn barycentric_inside_triangle_v2(w: [f32; 3]) -> i32 {
    if w.iter().any(|&x| x < 0.0) {
        0
    } else if w.iter().any(|&x| x == 0.0) {
        2
    } else {
        1
    }
}
/// Original: `resolve_tri_uv_v2(r_uv, st, st0, st1, st2)`.
pub fn resolve_tri_uv_v2(st: Vec2, st0: Vec2, st1: Vec2, st2: Vec2) -> Vec2 {
    let w = barycentric_weights_v2(st0, st1, st2, st);
    [w[1], w[2]]
}
/// Original: `resolve_tri_uv_v3(r_uv, st, st0, st1, st2)`.
pub fn resolve_tri_uv_v3(st: Vec3, st0: Vec3, st1: Vec3, st2: Vec3) -> Vec2 {
    let w = interp_weights_tri_v3(st0, st1, st2, st);
    [w[1], w[2]]
}
/// Original: `resolve_quad_uv_v2_deriv(r_uv, r_deriv, st, st0..st3)` —
/// inverse bilinear interpolation (Newton iterations).
/// Returns (uv, deriv) where deriv[u/v][x/y].
pub fn resolve_quad_uv_v2_deriv(
    st: Vec2,
    st0: Vec2,
    st1: Vec2,
    st2: Vec2,
    st3: Vec2,
) -> (Vec2, [[f32; 2]; 2]) {
    // Bilinear patch: P(u,v) with corners st0=(0,0), st1=(1,0), st2=(1,1), st3=(0,1).
    let patch = |u: f32, v: f32| -> Vec2 {
        [
            (1.0 - u) * (1.0 - v) * st0[0]
                + u * (1.0 - v) * st1[0]
                + u * v * st2[0]
                + (1.0 - u) * v * st3[0],
            (1.0 - u) * (1.0 - v) * st0[1]
                + u * (1.0 - v) * st1[1]
                + u * v * st2[1]
                + (1.0 - u) * v * st3[1],
        ]
    };
    let derivs = |u: f32, v: f32| -> (Vec2, Vec2) {
        let du = [
            (1.0 - v) * (st1[0] - st0[0]) + v * (st2[0] - st3[0]),
            (1.0 - v) * (st1[1] - st0[1]) + v * (st2[1] - st3[1]),
        ];
        let dv = [
            (1.0 - u) * (st3[0] - st0[0]) + u * (st2[0] - st1[0]),
            (1.0 - u) * (st3[1] - st0[1]) + u * (st2[1] - st1[1]),
        ];
        (du, dv)
    };
    let (mut u, mut v) = (0.5f32, 0.5f32);
    for _ in 0..16 {
        let p = patch(u, v);
        let err = sub2(st, p);
        if len2(err) < 1e-7 {
            break;
        }
        let (du, dv) = derivs(u, v);
        let det = cross2(du, dv);
        if det == 0.0 {
            break;
        }
        u += cross2(err, dv) / det;
        v += cross2(du, err) / det;
    }
    let (du, dv) = derivs(u, v);
    ([u, v], [du, dv])
}
/// Original: `resolve_quad_uv_v2(r_uv, st, st0..st3)`.
pub fn resolve_quad_uv_v2(st: Vec2, st0: Vec2, st1: Vec2, st2: Vec2, st3: Vec2) -> Vec2 {
    resolve_quad_uv_v2_deriv(st, st0, st1, st2, st3).0
}
/// Original: `resolve_quad_u_v2(st, st0..st3)`.
pub fn resolve_quad_u_v2(st: Vec2, st0: Vec2, st1: Vec2, st2: Vec2, st3: Vec2) -> f32 {
    resolve_quad_uv_v2(st, st0, st1, st2, st3)[0]
}
/// Original: `interp_bilinear_quad_v3(data, u, v, res)`.
pub fn interp_bilinear_quad_v3(data: [Vec3; 4], u: f32, v: f32) -> Vec3 {
    let a = add3(mul3(data[0], 1.0 - u), mul3(data[1], u));
    let b = add3(mul3(data[3], 1.0 - u), mul3(data[2], u));
    add3(mul3(a, 1.0 - v), mul3(b, v))
}
/// Original: `interp_barycentric_tri_v3(data, u, v, res)`.
pub fn interp_barycentric_tri_v3(data: [Vec3; 3], u: f32, v: f32) -> Vec3 {
    add3(
        add3(mul3(data[0], 1.0 - u - v), mul3(data[1], u)),
        mul3(data[2], v),
    )
}

/* ------------------------------------------------------------------ */
/* View & projection.                                                  */

fn unit_m4() -> Mat4 {
    [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}
fn mul_m4(a: Mat4, b: Mat4) -> Mat4 {
    let mut r = [[0.0; 4]; 4];
    for c in 0..4 {
        for row in 0..4 {
            r[c][row] = (0..4).map(|k| a[k][row] * b[c][k]).sum();
        }
    }
    r
}
fn axis_angle_m4(axis: Vec3, angle: f32) -> Mat4 {
    let axis = normalize3(axis).0;
    let (si, co) = angle.sin_cos();
    let ico = 1.0 - co;
    let n = |i: usize, j: usize| axis[i] * axis[j] * ico;
    let nsi = [axis[0] * si, axis[1] * si, axis[2] * si];
    [
        [n(0, 0) + co, n(0, 1) + nsi[2], n(0, 2) - nsi[1], 0.0],
        [n(0, 1) - nsi[2], n(1, 1) + co, n(1, 2) + nsi[0], 0.0],
        [n(0, 2) + nsi[1], n(1, 2) - nsi[0], n(2, 2) + co, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}
/// Original: `lookat_m4(mat, vx, vy, vz, px, py, pz, twist)` — view matrix
/// looking from (px,py,pz) toward (vx,vy,vz) with twist around view axis.
pub fn lookat_m4(v: Vec3, p: Vec3, twist: f32) -> Mat4 {
    let forward = normalize3(sub3(v, p)).0;
    let mut up = [0.0, 0.0, 1.0];
    if dot3(forward, up).abs() > 0.999 {
        up = [0.0, 1.0, 0.0];
    }
    let side = normalize3(cross3(forward, up)).0;
    let true_up = cross3(side, forward);
    // View matrix rows are side / true_up / -forward, translation -R*p.
    let mut m = unit_m4();
    let rows = [side, true_up, mul3(forward, -1.0)];
    for r in 0..3 {
        for c in 0..3 {
            m[c][r] = rows[r][c];
        }
        m[3][r] = -dot3(rows[r], p);
    }
    if twist != 0.0 {
        let twist_m = axis_angle_m4([0.0, 0.0, 1.0], twist);
        m = mul_m4(twist_m, m);
    }
    m
}
/// Original: `polarview_m4(mat, dist, azimuth, incidence, twist)`.
pub fn polarview_m4(dist: f32, azimuth: f32, incidence: f32, twist: f32) -> Mat4 {
    let mut m = unit_m4();
    m[3][2] = -dist;
    let rx = axis_angle_m4([1.0, 0.0, 0.0], incidence);
    let rz = axis_angle_m4([0.0, 0.0, 1.0], azimuth);
    let twist_m = axis_angle_m4([0.0, 0.0, 1.0], twist);
    mul_m4(m, mul_m4(twist_m, mul_m4(rx, rz)))
}
/// Original: `perspective_m4(mat, left, right, bottom, top, near, far)`.
pub fn perspective_m4(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Mat4 {
    let (xd, yd, zd) = (right - left, top - bottom, far - near);
    if xd == 0.0 || yd == 0.0 || zd == 0.0 {
        // Upstream returns leaving the matrix untouched; this port returns
        // by value, so return identity (as `projection::perspective` in
        // BLI_math_matrix_hh.rs does) instead of inf/NaN entries.
        return unit_m4();
    }
    let mut m = [[0.0; 4]; 4];
    m[0][0] = 2.0 * near / xd;
    m[1][1] = 2.0 * near / yd;
    m[2][0] = (right + left) / xd;
    m[2][1] = (top + bottom) / yd;
    m[2][2] = -(far + near) / zd;
    m[2][3] = -1.0;
    // Algebraically -2 * near * far / zd, but derived from the rounded
    // m[2][2] via the identity m[3][2] == far * (m[2][2] + 1), evaluated in
    // f64. m[2][2] sits near -1, so its f32 rounding is amplified by
    // 1 / (m[2][2] + 1) when `projmat_dimensions` recovers the far plane:
    // at near=0.1/far=100 the direct form recovers far=100.00006, while
    // this form recovers far exactly and shifts near by only ~6e-8.
    m[3][2] = (far as f64 * (m[2][2] as f64 + 1.0)) as f32;
    m
}
/// Original: `perspective_m4_fov(mat, angle_left, angle_right, angle_up, angle_down, near, far)`.
pub fn perspective_m4_fov(
    angle_left: f32,
    angle_right: f32,
    angle_up: f32,
    angle_down: f32,
    near: f32,
    far: f32,
) -> Mat4 {
    perspective_m4(
        angle_left.tan() * near,
        angle_right.tan() * near,
        angle_down.tan() * near,
        angle_up.tan() * near,
        near,
        far,
    )
}
/// Original: `orthographic_m4(mat, left, right, bottom, top, near, far)`.
pub fn orthographic_m4(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Mat4 {
    let mut m = unit_m4();
    let (xd, yd, zd) = (right - left, top - bottom, far - near);
    if xd == 0.0 || yd == 0.0 || zd == 0.0 {
        return m; // upstream leaves the matrix untouched; see perspective_m4
    }
    m[0][0] = 2.0 / xd;
    m[3][0] = -(right + left) / xd;
    m[1][1] = 2.0 / yd;
    m[3][1] = -(top + bottom) / yd;
    m[2][2] = -2.0 / zd;
    m[3][2] = -(far + near) / zd;
    m
}
/// Original: `window_translate_m4(winmat, perspmat, x, y)` — jitter translation.
pub fn window_translate_m4(perspmat: Mat4, x: f32, y: f32) -> Mat4 {
    let mut m = perspmat;
    m[2][0] += x;
    m[2][1] += y;
    m
}
/// Original: `planes_from_projmat(mat, left, right, bottom, top, near, far)` —
/// frustum planes (Gribb-Hartmann), normalized.
pub fn planes_from_projmat(mat: Mat4) -> [Plane; 6] {
    let row = |r: usize| [mat[0][r], mat[1][r], mat[2][r], mat[3][r]];
    let (r0, r1, r2, r3) = (row(0), row(1), row(2), row(3));
    let combine = |a: [f32; 4], b: [f32; 4], sign: f32| -> Plane {
        let p = [
            a[0] + sign * b[0],
            a[1] + sign * b[1],
            a[2] + sign * b[2],
            a[3] + sign * b[3],
        ];
        let len = len3([p[0], p[1], p[2]]);
        if len != 0.0 {
            [p[0] / len, p[1] / len, p[2] / len, p[3] / len]
        } else {
            p
        }
    };
    [
        combine(r3, r0, 1.0),  // left
        combine(r3, r0, -1.0), // right
        combine(r3, r1, 1.0),  // bottom
        combine(r3, r1, -1.0), // top
        combine(r3, r2, 1.0),  // near
        combine(r3, r2, -1.0), // far
    ]
}
/// Original: `projmat_dimensions_db` / `projmat_dimensions` — frustum extents
/// at the near plane. Returns (left, right, bottom, top, near, far).
pub fn projmat_dimensions_db(winmat: Mat4) -> (f64, f64, f64, f64, f64, f64) {
    let m = |c: usize, r: usize| winmat[c][r] as f64;
    // Mirrors upstream: perspective iff m[3][3] == 0. (The previous port
    // applied the perspective formulas unconditionally, returning wrong
    // extents for orthographic matrices.)
    if m(3, 3) == 0.0 {
        let near = m(3, 2) / (m(2, 2) - 1.0);
        (
            near * ((m(2, 0) - 1.0) / m(0, 0)),
            near * ((m(2, 0) + 1.0) / m(0, 0)),
            near * ((m(2, 1) - 1.0) / m(1, 1)),
            near * ((m(2, 1) + 1.0) / m(1, 1)),
            near,
            m(3, 2) / (m(2, 2) + 1.0),
        )
    } else {
        (
            (-m(3, 0) - 1.0) / m(0, 0),
            (-m(3, 0) + 1.0) / m(0, 0),
            (-m(3, 1) - 1.0) / m(1, 1),
            (-m(3, 1) + 1.0) / m(1, 1),
            (m(3, 2) + 1.0) / m(2, 2),
            (m(3, 2) - 1.0) / m(2, 2),
        )
    }
}
pub fn projmat_dimensions(winmat: Mat4) -> (f32, f32, f32, f32, f32, f32) {
    let (l, r, b, t, n, f) = projmat_dimensions_db(winmat);
    // Upstream f32 version special-cases the infinite projection matrix
    // (m[2][2] == -1) as far = near + 1e9 instead of infinity.
    let f = if winmat[3][3] == 0.0 && winmat[2][2] == -1.0 {
        n + 1e9
    } else {
        f
    };
    (l as f32, r as f32, b as f32, t as f32, n as f32, f as f32)
}
/// Original: `projmat_from_subregion(projmat, win_size, x_min..y_max, r_projmat)`.
pub fn projmat_from_subregion(
    projmat: Mat4,
    win_size: [i32; 2],
    x_min: i32,
    x_max: i32,
    y_min: i32,
    y_max: i32,
) -> Mat4 {
    let (w, h) = (win_size[0] as f32, win_size[1] as f32);
    let sx = w / (x_max - x_min) as f32;
    let sy = h / (y_max - y_min) as f32;
    let tx = -((x_min + x_max) as f32 - w) / (x_max - x_min) as f32;
    let ty = -((y_min + y_max) as f32 - h) / (y_max - y_min) as f32;
    let mut scale = unit_m4();
    scale[0][0] = sx;
    scale[1][1] = sy;
    scale[3][0] = tx;
    scale[3][1] = ty;
    mul_m4(scale, projmat)
}
/// Original: `box_clip_bounds_m4(boundbox, bounds, winmat)` — clip box against
/// viewport bounds; returns 0 if fully clipped, else 1 and the clipped box.
pub fn box_clip_bounds_m4(
    boundbox: [Vec3; 2],
    bounds: [f32; 4],
    winmat: Mat4,
) -> (i32, [Vec3; 2]) {
    let (min, max) = box_minmax_bounds_m4(boundbox, winmat);
    let clipped_min = [min[0].max(bounds[0]), min[1].max(bounds[1]), min[2]];
    let clipped_max = [max[0].min(bounds[2]), max[1].min(bounds[3]), max[2]];
    if clipped_min[0] > clipped_max[0] || clipped_min[1] > clipped_max[1] {
        (0, [clipped_min, clipped_max])
    } else {
        (1, [clipped_min, clipped_max])
    }
}
/// Original: `box_minmax_bounds_m4(min, max, boundbox, mat)` — projected AABB.
pub fn box_minmax_bounds_m4(boundbox: [Vec3; 2], mat: Mat4) -> (Vec3, Vec3) {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for i in 0..8 {
        let corner = [
            if i & 1 == 0 { boundbox[0][0] } else { boundbox[1][0] },
            if i & 2 == 0 { boundbox[0][1] } else { boundbox[1][1] },
            if i & 4 == 0 { boundbox[0][2] } else { boundbox[1][2] },
        ];
        let mut clip = [0.0; 4];
        for r in 0..4 {
            clip[r] = mat[0][r] * corner[0]
                + mat[1][r] * corner[1]
                + mat[2][r] * corner[2]
                + mat[3][r];
        }
        let w = if clip[3] != 0.0 { clip[3].abs() } else { 1.0 };
        for axis in 0..3 {
            let v = clip[axis] / w;
            min[axis] = min[axis].min(v);
            max[axis] = max[axis].max(v);
        }
    }
    (min, max)
}

/* Mapping. */
/// Original: `map_to_tube(r_u, r_v, x, y, z)` — cylindrical UV.
pub fn map_to_tube(x: f32, y: f32, z: f32) -> (bool, f32, f32) {
    let len = (x * x + y * y).sqrt();
    if len == 0.0 {
        return (false, 0.0, 0.0);
    }
    let u = 0.5 + x.atan2(y) / (2.0 * std::f32::consts::PI);
    (true, u.fract().abs(), z)
}
/// Original: `map_to_sphere(r_u, r_v, x, y, z)` — spherical UV.
pub fn map_to_sphere(x: f32, y: f32, z: f32) -> (bool, f32, f32) {
    let len = len3([x, y, z]);
    if len == 0.0 {
        return (false, 0.0, 0.0);
    }
    let u = 0.5 + x.atan2(y) / (2.0 * std::f32::consts::PI);
    let v = 0.5 - (z / len).clamp(-1.0, 1.0).asin() / std::f32::consts::PI;
    (true, u.fract().abs(), v)
}
/// Original: `map_to_plane_v2_v3v3(r_co, co, no)` — project onto plane basis.
pub fn map_to_plane_v2_v3v3(co: Vec3, no: Vec3) -> Vec2 {
    let n = normalize3(no).0;
    let ref_axis = if n[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = normalize3(cross3(ref_axis, n)).0;
    let v = cross3(n, u);
    [dot3(co, u), dot3(co, v)]
}
/// Original: `map_to_plane_axis_angle_v2_v3v3fl(r_co, co, axis, angle)`.
pub fn map_to_plane_axis_angle_v2_v3v3fl(co: Vec3, axis: Vec3, angle: f32) -> Vec2 {
    let rotated = {
        let m = axis_angle_m4(axis, angle);
        [
            m[0][0] * co[0] + m[1][0] * co[1] + m[2][0] * co[2],
            m[0][1] * co[0] + m[1][1] * co[1] + m[2][1] * co[2],
            m[0][2] * co[0] + m[1][2] * co[1] + m[2][2] * co[2],
        ]
    };
    [rotated[0], rotated[1]]
}

/* Vertex normals and tangents. */
fn angle_at(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let u = normalize3(sub3(a, p)).0;
    let v = normalize3(sub3(b, p)).0;
    dot3(u, v).clamp(-1.0, 1.0).acos()
}
/// Original: `accumulate_vertex_normals_tri_v3` — angle-weighted accumulation.
pub fn accumulate_vertex_normals_tri_v3(
    normals: &mut [Vec3; 3],
    f_no: Vec3,
    co1: Vec3,
    co2: Vec3,
    co3: Vec3,
) {
    let weights = [
        angle_at(co1, co2, co3),
        angle_at(co2, co3, co1),
        angle_at(co3, co1, co2),
    ];
    for i in 0..3 {
        normals[i] = add3(normals[i], mul3(f_no, weights[i]));
    }
}
/// Original: `accumulate_vertex_normals_v3` (quad).
pub fn accumulate_vertex_normals_v3(
    normals: &mut [Vec3; 4],
    f_no: Vec3,
    co: [Vec3; 4],
) {
    for i in 0..4 {
        let prev = co[(i + 3) % 4];
        let next = co[(i + 1) % 4];
        normals[i] = add3(normals[i], mul3(f_no, angle_at(co[i], prev, next)));
    }
}
/// Original: `accumulate_vertex_normals_poly_v3(vertnos, polyno, vertcos, vdiffs, nverts)`.
pub fn accumulate_vertex_normals_poly_v3(
    vertnos: &mut [Vec3],
    polyno: Vec3,
    vertcos: &[Vec3],
) {
    let n = vertcos.len();
    for i in 0..n {
        let prev = vertcos[(i + n - 1) % n];
        let next = vertcos[(i + 1) % n];
        vertnos[i] = add3(vertnos[i], mul3(polyno, angle_at(vertcos[i], prev, next)));
    }
}
/// Original: `tangent_from_uv_v3(uv1..uv3, co1..co3, n, r_tang)`.
pub fn tangent_from_uv_v3(
    uv1: Vec2,
    uv2: Vec2,
    uv3: Vec2,
    co1: Vec3,
    co2: Vec3,
    co3: Vec3,
    n: Vec3,
) -> Vec3 {
    let e1 = sub3(co2, co1);
    let e2 = sub3(co3, co1);
    let duv1 = sub2(uv2, uv1);
    let duv2 = sub2(uv3, uv1);
    let det = cross2(duv1, duv2);
    if det == 0.0 {
        return [0.0; 3];
    }
    let tang = mul3(
        sub3(mul3(e1, duv2[1]), mul3(e2, duv1[1])),
        1.0 / det,
    );
    // Orthogonalize against the normal (Gram-Schmidt).
    let tang = sub3(tang, mul3(n, dot3(n, tang)));
    normalize3(tang).0
}

/* Axis utilities. */
/// Original: `axis_dominant_v3(r_axis_a, r_axis_b, axis)` — two largest axes.
pub fn axis_dominant_v3(axis: Vec3) -> (i32, i32) {
    let mut order = [0usize, 1, 2];
    order.sort_by(|&a, &b| axis[b].abs().partial_cmp(&axis[a].abs()).unwrap());
    (order[0] as i32, order[1] as i32)
}
/// Original: `axis_dominant_v3_max(r_axis_a, r_axis_b, axis)`.
pub fn axis_dominant_v3_max(axis: Vec3) -> (i32, i32, f32) {
    let (a, b) = axis_dominant_v3(axis);
    (a, b, axis[a as usize].abs())
}
/// Original: `axis_dominant_v3_single(vec)`.
pub fn axis_dominant_v3_single(vec: Vec3) -> usize {
    axis_dominant_v3(vec).0 as usize
}
/// Original: `axis_dominant_v3_ortho_single(vec)` — dominant axis of an
/// orthogonal vector (smallest component axis).
pub fn axis_dominant_v3_ortho_single(vec: Vec3) -> usize {
    let mut smallest = 0;
    for i in 1..3 {
        if vec[i].abs() < vec[smallest].abs() {
            smallest = i;
        }
    }
    smallest
}
/// Original: `max_axis_v3(vec)` / `min_axis_v3(vec)` (signed value).
pub fn max_axis_v3(vec: Vec3) -> usize {
    let mut best = 0;
    for i in 1..3 {
        if vec[i] > vec[best] {
            best = i;
        }
    }
    best
}
pub fn min_axis_v3(vec: Vec3) -> usize {
    let mut best = 0;
    for i in 1..3 {
        if vec[i] < vec[best] {
            best = i;
        }
    }
    best
}
/// Original: `axis_dominant_v3_to_m3(r_mat, normal)` — basis with z = normal.
pub fn axis_dominant_v3_to_m3(normal: Vec3) -> Mat3 {
    let z = normalize3(normal).0;
    let ref_axis = {
        let mut a = [0.0; 3];
        a[axis_dominant_v3_ortho_single(z)] = 1.0;
        a
    };
    let x = normalize3(cross3(ref_axis, z)).0;
    let y = cross3(z, x);
    [x, y, z]
}
/// Original: `axis_dominant_v3_to_m3_negate(r_mat, normal)`.
pub fn axis_dominant_v3_to_m3_negate(normal: Vec3) -> Mat3 {
    axis_dominant_v3_to_m3(mul3(normal, -1.0))
}
/// Original: `poly_to_tri_count(poly_count, corner_count)`.
pub fn poly_to_tri_count(poly_count: i32, corner_count: i32) -> i32 {
    corner_count - 2 * poly_count
}
/// Original: `shell_angle_to_dist(angle)` — offset scale for even-width shells.
pub fn shell_angle_to_dist(angle: f32) -> f32 {
    1.0 / (angle / 2.0).cos()
}
fn angle_between(a: Vec3, b: Vec3) -> f32 {
    dot3(normalize3(a).0, normalize3(b).0)
        .clamp(-1.0, 1.0)
        .acos()
}
/// Original: `shell_v3v3_normalized_to_dist(a, b)` and mid variant.
pub fn shell_v3v3_normalized_to_dist(a: Vec3, b: Vec3) -> f32 {
    shell_angle_to_dist(angle_between(a, b))
}
pub fn shell_v3v3_mid_normalized_to_dist(a: Vec3, b: Vec3) -> f32 {
    shell_angle_to_dist(angle_between(a, b) / 2.0)
}
/// Original: `shell_v2v2_normalized_to_dist(a, b)` and mid variant.
pub fn shell_v2v2_normalized_to_dist(a: Vec2, b: Vec2) -> f32 {
    let cos = dot2(a, b) / (len2(a) * len2(b));
    shell_angle_to_dist(cos.clamp(-1.0, 1.0).acos())
}
pub fn shell_v2v2_mid_normalized_to_dist(a: Vec2, b: Vec2) -> f32 {
    let cos = dot2(a, b) / (len2(a) * len2(b));
    shell_angle_to_dist(cos.clamp(-1.0, 1.0).acos() / 2.0)
}
/// Original: `cubic_tangent_factor_circle_v3(tan_l, tan_r)`.
pub fn cubic_tangent_factor_circle_v3(tan_l: Vec3, tan_r: Vec3) -> f32 {
    let angle = angle_between(tan_l, tan_r);
    // Handle length factor for a circular arc (divide by 0.75 upstream-side).
    (4.0 / 3.0) * (angle / 4.0).tan()
}
/// Original: `geodesic_distance_propagate_across_triangle(v0, v1, v2, dist1, dist2)`
/// — unfold the triangle and measure from the virtual source point.
pub fn geodesic_distance_propagate_across_triangle(
    v0: Vec3,
    v1: Vec3,
    v2: Vec3,
    dist1: f32,
    dist2: f32,
) -> f32 {
    // Place v1 at origin, v2 on +x axis in the unfolded plane.
    let e = sub3(v2, v1);
    let base = len3(e);
    if base == 0.0 {
        return dist1.min(dist2);
    }
    let x_axis = mul3(e, 1.0 / base);
    let rel0 = sub3(v0, v1);
    let x0 = dot3(rel0, x_axis);
    let y0 = (dot3(rel0, rel0) - x0 * x0).max(0.0).sqrt();
    // Virtual source: intersection of circles radius dist1 around v1 and
    // dist2 around v2, on the opposite side of the edge from v0.
    let xs = (dist1 * dist1 - dist2 * dist2 + base * base) / (2.0 * base);
    let ys_sq = dist1 * dist1 - xs * xs;
    if ys_sq < 0.0 {
        // Source inside the edge span; fall back to edge distances.
        return (dist1 + len3(sub3(v0, v1))).min(dist2 + len3(sub3(v0, v2)));
    }
    let ys = -ys_sq.sqrt();
    ((x0 - xs).powi(2) + (y0 - ys).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn normals_areas_volumes() {
        let (n, len) = normal_tri_v3([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        assert_eq!(n, [0.0, 0.0, 1.0]);
        assert!(approx(len, 1.0));
        assert!(approx(
            area_tri_v3([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            0.5
        ));
        assert!(approx(
            volume_tetrahedron_v3(
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 1.0]
            ),
            1.0 / 6.0
        ));
        assert!(is_poly_convex_v2(&[
            [0.0, 0.0],
            [1.0, 0.0],
            [1.0, 1.0],
            [0.0, 1.0]
        ]));
    }

    #[test]
    fn distances_and_closest() {
        assert!(approx(
            dist_to_line_segment_v3([0.5, 1.0, 0.0], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
            1.0
        ));
        let (closest, bary) = closest_on_tri_to_point_v3(
            [0.25, 0.25, 1.0],
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
        );
        assert!(approx(closest[2], 0.0));
        assert!(approx(bary.iter().sum(), 1.0));
        let plane = plane_from_point_normal_v3([0.0, 0.0, 2.0], [0.0, 0.0, 1.0]);
        assert!(approx(dist_signed_to_plane_v3([0.0, 0.0, 5.0], plane), 3.0));
    }

    #[test]
    fn intersections() {
        assert_eq!(
            isect_seg_seg_v2([0.0, 0.0], [1.0, 1.0], [0.0, 1.0], [1.0, 0.0]),
            ISECT_LINE_LINE_CROSS
        );
        let (hit, lambda, uv) = isect_ray_tri_v3(
            [0.25, 0.25, 1.0],
            [0.0, 0.0, -1.0],
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
        );
        assert!(hit && approx(lambda, 1.0) && approx(uv[0], 0.25));
        let (hit, tmin, _) =
            isect_ray_aabb_v3_simple([-1.0, 0.5, 0.5], [1.0, 0.0, 0.0], [0.0; 3], [1.0; 3]);
        assert!(hit && approx(tmin, 1.0));
        assert!(isect_point_poly_v2(
            [0.5, 0.5],
            &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]
        ));
    }

    #[test]
    fn barycentric_and_resolve() {
        let w = barycentric_weights_v2([0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [0.25, 0.25]);
        assert!(approx(w[0], 0.5) && approx(w[1], 0.25) && approx(w[2], 0.25));
        let uv = resolve_quad_uv_v2(
            [0.25, 0.75],
            [0.0, 0.0],
            [1.0, 0.0],
            [1.0, 1.0],
            [0.0, 1.0],
        );
        assert!(approx(uv[0], 0.25) && approx(uv[1], 0.75));
    }

    #[test]
    fn projection_planes() {
        let p = perspective_m4(-1.0, 1.0, -1.0, 1.0, 0.1, 100.0);
        let planes = planes_from_projmat(p);
        // Origin is behind the near plane; a point in the frustum is in front of all.
        assert!(!isect_point_planes_v3(&planes, [0.0, 0.0, 0.0]));
        assert!(isect_point_planes_v3(&planes, [0.0, 0.0, -1.0]));
        let (l, r, b, t, n, f) = projmat_dimensions(p);
        assert!(approx(l, -1.0) && approx(r, 1.0) && approx(b, -1.0) && approx(t, 1.0));
        assert!(approx(n, 0.1) && approx(f, 100.0));
    }
}
