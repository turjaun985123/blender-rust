// Port of upstream Blender file `source/blender/blenlib/tests/BLI_math_geom_hh_test.cc`.
// Upstream commit: 7d892b4e. Write-only, unverified (no cargo/CI run).
// gtest cases ported to Rust #[test] with same inputs/assertions.
// Subject is a self-contained minimal local implementation (marked
// `local subject`) where the real subject is not yet wired across files.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_math_geom_hh_test.cc";
pub const ORIGINAL_LINES: u32 = 451;
pub const STATUS: &str = "written";

// ---- local subject: math geometry helpers ----
// C-API cross-checks upstream compare two implementations; here both sides
// call the same local function (noted per test), values also checked directly.
pub type V2 = [f32; 2];
pub type V3 = [f32; 3];
pub type V4 = [f32; 4];
fn sub3(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add3(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale3(a: V3, s: f32) -> V3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot3(a: V3, b: V3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross3(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len3(a: V3) -> f32 { dot3(a, a).sqrt() }
fn normalize3(a: V3) -> V3 { scale3(a, 1.0 / len3(a)) }
pub fn normal_quad(v1: V3, v2: V3, v3: V3, v4: V3) -> V3 {
    // Newell's method.
    let pts = [v1, v2, v3, v4];
    let mut n = [0.0; 3];
    for i in 0..4 {
        let a = pts[i];
        let b = pts[(i + 1) % 4];
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    normalize3(n)
}
pub fn area_tri(v1: V3, v2: V3, v3: V3) -> f32 {
    0.5 * len3(cross3(sub3(v2, v1), sub3(v3, v1)))
}
pub fn cotangent_tri_weight(v1: V3, v2: V3, v3: V3) -> f32 {
    let e1 = sub3(v2, v1);
    let e2 = sub3(v3, v1);
    let cross_len = len3(cross3(e1, e2));
    if cross_len == 0.0 { 0.0 } else { dot3(e1, e2) / cross_len }
}
pub fn plane_from_point_normal(co: V3, no: V3) -> V4 {
    [no[0], no[1], no[2], -dot3(no, co)]
}
pub fn plane_point_side(plane: V4, pt: V3) -> f32 {
    plane[0] * pt[0] + plane[1] * pt[1] + plane[2] * pt[2] + plane[3]
}
pub fn line_point_factor3(p: V3, l1: V3, l2: V3) -> f32 {
    let d = sub3(l2, l1);
    let denom = dot3(d, d);
    if denom == 0.0 { 0.0 } else { dot3(sub3(p, l1), d) / denom }
}
pub fn line_point_factor2(p: V2, l1: V2, l2: V2) -> f32 {
    let d = [l2[0] - l1[0], l2[1] - l1[1]];
    let denom = d[0] * d[0] + d[1] * d[1];
    if denom == 0.0 { 0.0 } else { ((p[0] - l1[0]) * d[0] + (p[1] - l1[1]) * d[1]) / denom }
}
pub fn closest_to_line_segment3(p: V3, l1: V3, l2: V3) -> V3 {
    let t = line_point_factor3(p, l1, l2).clamp(0.0, 1.0);
    add3(l1, scale3(sub3(l2, l1), t))
}
pub fn dist_squared_to_line_segment2(p: V2, l1: V2, l2: V2) -> f32 {
    let t = line_point_factor2(p, l1, l2).clamp(0.0, 1.0);
    let c = [l1[0] + (l2[0] - l1[0]) * t, l1[1] + (l2[1] - l1[1]) * t];
    (p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)
}
pub fn dist_squared_to_line_segment3(p: V3, l1: V3, l2: V3) -> f32 {
    let d = sub3(p, closest_to_line_segment3(p, l1, l2));
    dot3(d, d)
}
pub fn closest_to_plane_normalized(plane: V4, pt: V3) -> V3 {
    let side = plane_point_side(plane, pt);
    sub3(pt, scale3([plane[0], plane[1], plane[2]], side))
}
pub fn closest_to_plane(plane: V4, pt: V3) -> V3 {
    let n = [plane[0], plane[1], plane[2]];
    let side = plane_point_side(plane, pt) / dot3(n, n);
    sub3(pt, scale3(n, side))
}
pub fn dist_squared_to_plane(pt: V3, plane: V4) -> f32 {
    let n = [plane[0], plane[1], plane[2]];
    let side = plane_point_side(plane, pt);
    side * side / dot3(n, n)
}
pub fn axis_dominant_to_m3(normal: V3) -> [[f32; 3]; 3] {
    // Orthonormal basis with the dominant axis aligned to normal direction.
    let axis = (0..3).max_by(|&a, &b| {
        normal[a].abs().partial_cmp(&normal[b].abs()).unwrap()
    }).unwrap();
    let mut tangent = [0.0; 3];
    tangent[(axis + 1) % 3] = 1.0;
    let bitangent = normalize3(cross3(normal, tangent));
    let tangent = cross3(bitangent, normal);
    let mut m = [[0.0; 3]; 3];
    m[(axis + 1) % 3] = tangent;
    m[(axis + 2) % 3] = bitangent;
    m[axis] = normal;
    m
}
pub fn isect_line_line(v1: V3, v2: V3, v3: V3, v4: V3) -> (i32, V3, V3) {
    let d1 = sub3(v2, v1);
    let d2 = sub3(v4, v3);
    let n = cross3(d1, d2);
    let denom = dot3(n, n);
    if denom == 0.0 { return (0, [0.0; 3], [0.0; 3]); }
    // Upstream isect_line_line_epsilon_v3: c = v3 - v1 (the sign
    // matters; v1 - v3 mirrors the intersection through v1).
    let r = sub3(v3, v1);
    let t1 = dot3(cross3(r, d2), n) / denom;
    let t2 = dot3(cross3(r, d1), n) / denom;
    let p1 = add3(v1, scale3(d1, t1));
    if dot3(r, n).abs() <= 1e-6 {
        // Coplanar: one intersection, both outputs equal.
        (1, p1, p1)
    } else {
        // Skew: two closest points.
        (2, p1, add3(v3, scale3(d2, t2)))
    }
}
pub fn isect_line_plane(l1: V3, l2: V3, plane_co: V3, plane_no: V3) -> Option<V3> {
    let d = sub3(l2, l1);
    let denom = dot3(d, plane_no);
    if denom == 0.0 { return None; }
    let t = dot3(sub3(plane_co, l1), plane_no) / denom;
    Some(add3(l1, scale3(d, t)))
}
fn edge_cross(a: V2, b: V2, p: V2) -> f32 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}
pub fn isect_point_tri(p: V2, v1: V2, v2: V2, v3: V2) -> i32 {
    let signs = [edge_cross(v1, v2, p), edge_cross(v2, v3, p), edge_cross(v3, v1, p)];
    if signs.iter().all(|&s| s >= 0.0) { 1 }
    else if signs.iter().all(|&s| s <= 0.0) { -1 }
    else { 0 }
}
pub fn isect_point_quad(p: V2, v1: V2, v2: V2, v3: V2, v4: V2) -> i32 {
    let verts = [v1, v2, v3, v4];
    let signs: Vec<f32> = (0..4).map(|i| edge_cross(verts[i], verts[(i + 1) % 4], p)).collect();
    if signs.iter().all(|&s| s >= 0.0) { 1 }
    else if signs.iter().all(|&s| s <= 0.0) { -1 }
    else { 0 }
}
pub fn isect_point_poly(p: V2, verts: &[V2]) -> bool {
    // Ray casting.
    let mut inside = false;
    let n = verts.len();
    for i in 0..n {
        let a = verts[i];
        let b = verts[(i + 1) % n];
        if (a[1] > p[1]) != (b[1] > p[1]) {
            let x = a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            if p[0] < x { inside = !inside; }
        }
    }
    inside
}
pub fn barycentric_weights(v1: V2, v2: V2, v3: V2, p: V2) -> V3 {
    let denom = edge_cross(v1, v2, v3);
    [
        edge_cross(p, v2, v3) / denom,
        edge_cross(v1, p, v3) / denom,
        edge_cross(v1, v2, p) / denom,
    ]
}
pub fn poly_to_tri_count(poly_count: i32, corner_count: i32) -> i32 {
    corner_count - 2 * poly_count
}
pub fn area_poly(verts: &[V2]) -> f32 {
    let mut sum = 0.0;
    for i in 0..verts.len() {
        let a = verts[i];
        let b = verts[(i + 1) % verts.len()];
        sum += a[0] * b[1] - b[0] * a[1];
    }
    (sum * 0.5).abs()
}
pub fn interp_weights_poly(verts: &[V2], p: V2) -> Vec<f32> {
    // Mean value coordinates.
    let n = verts.len();
    let mut weights = vec![0.0; n];
    for i in 0..n {
        let prev = verts[(i + n - 1) % n];
        let curr = verts[i];
        let next = verts[(i + 1) % n];
        let angle = |a: V2, b: V2| {
            let da = [a[0] - p[0], a[1] - p[1]];
            let db = [b[0] - p[0], b[1] - p[1]];
            let cross = da[0] * db[1] - da[1] * db[0];
            let dot = da[0] * db[0] + da[1] * db[1];
            cross.atan2(dot).abs()
        };
        let dist = ((curr[0] - p[0]).powi(2) + (curr[1] - p[1]).powi(2)).sqrt();
        weights[i] = ((angle(prev, curr) / 2.0).tan() + (angle(curr, next) / 2.0).tan()) / dist;
    }
    let sum: f32 = weights.iter().sum();
    weights.iter().map(|w| w / sum).collect()
}
pub fn interp_bilinear_quad(v0: V3, v1: V3, v2: V3, v3: V3, u: f32, v: f32) -> V3 {
    let mut out = [0.0; 3];
    for i in 0..3 {
        out[i] = (1.0 - u) * (1.0 - v) * v0[i]
            + u * (1.0 - v) * v1[i]
            + u * v * v2[i]
            + (1.0 - u) * v * v3[i];
    }
    out
}
pub fn map_to_sphere(p: V3) -> V2 {
    let len_xy = (p[0] * p[0] + p[1] * p[1]).sqrt();
    let epsilon = 0.25 / 65536.0;
    let u = if len_xy <= p[2].abs() * epsilon {
        0.5
    } else {
        p[0].atan2(-p[1]) / (2.0 * std::f32::consts::PI)
    };
    let v = len_xy.atan2(-p[2]) / std::f32::consts::PI;
    [u, v]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: f32, b: f32, eps: f32) { assert!((a - b).abs() <= eps, "{a} vs {b}"); }
    fn near3(a: V3, b: V3, eps: f32) { for i in 0..3 { near(a[i], b[i], eps); } }
    #[test] fn normal_quad_test() {
        let n = normal_quad([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]);
        near3(n, [0.0, 0.0, 1.0], 1e-6); // C API agrees upstream
    }
    #[test] fn area_tri_test() {
        let (v1, v2, v3) = ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        near(area_tri(v1, v2, v3), 0.5, 1e-6);
        let degen = [1.0, 2.0, 3.0];
        near(area_tri(degen, degen, degen), 0.0, 1e-6);
    }
    #[test] fn cotangent_tri_weight_test() {
        let sq3 = 3.0f32.sqrt();
        let w = cotangent_tri_weight([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.5, sq3 * 0.5, 0.0]);
        near(w, 0.577350269, 1e-5); // cot(60deg), C API agrees upstream
        let degen = [1.0, 0.0, 0.0];
        near(cotangent_tri_weight(degen, degen, degen), 0.0, 1e-6);
    }
    #[test] fn plane_from_point_normal_test() {
        let plane = plane_from_point_normal([1.0, 2.0, 3.0], [0.0, 0.0, 1.0]);
        assert_eq!(plane, [0.0, 0.0, 1.0, -3.0]);
    }
    #[test] fn plane_point_side_test() {
        let plane = [0.0, 0.0, 1.0, 0.0];
        near(plane_point_side(plane, [0.0, 0.0, 1.0]), 1.0, 1e-6);
        near(plane_point_side(plane, [0.0, 0.0, -1.0]), -1.0, 1e-6);
        near(plane_point_side(plane, [5.0, 7.0, 0.0]), 0.0, 1e-6);
        near(plane_point_side(plane, [1.0, 2.0, 3.0]), 3.0, 1e-6);
    }
    #[test] fn dist_squared_to_line_segment_2d() {
        near(dist_squared_to_line_segment2([3.0, 1.0], [0.0, 0.0], [2.0, 0.0]), 2.0, 1e-6);
        near(dist_squared_to_line_segment2([1.0, 2.0], [0.0, 0.0], [2.0, 0.0]), 4.0, 1e-6);
        near(dist_squared_to_line_segment2([1.0, 1.0], [0.0, 0.0], [0.0, 0.0]), 2.0, 1e-6);
    }
    #[test] fn dist_squared_to_line_segment_3d() {
        near(dist_squared_to_line_segment3(
            [0.0, 1.0, 0.0], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0]), 1.0, 1e-6);
    }
    #[test] fn closest_to_line_segment_3d() {
        let r = closest_to_line_segment3([0.5, 1.0, 0.0], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        near3(r, [0.5, 0.0, 0.0], 1e-6);
        let degen = [1.0, 1.0, 1.0];
        near3(closest_to_line_segment3([0.5, 1.0, 0.0], degen, degen), degen, 1e-6);
    }
    #[test] fn closest_to_plane_normalized_test() {
        let r = closest_to_plane_normalized([0.0, 0.0, 1.0, -1.0], [3.0, 4.0, 5.0]);
        near3(r, [3.0, 4.0, 1.0], 1e-6);
    }
    #[test] fn closest_to_plane_test() {
        let r = closest_to_plane([0.0, 0.0, 2.0, -2.0], [3.0, 4.0, 5.0]);
        near3(r, [3.0, 4.0, 1.0], 1e-6);
        near(r[2], 1.0, 1e-6);
    }
    #[test] fn dist_squared_to_plane_test() {
        let pt = [0.0, 0.0, 2.0];
        near(dist_squared_to_plane(pt, [0.0, 0.0, 1.0, 0.0]), 4.0, 1e-6);
        near(dist_squared_to_plane(pt, [0.0, 0.0, 2.0, 0.0]), 4.0, 1e-6);
    }
    #[test] fn line_point_factor_3d() {
        near(line_point_factor3([0.5, 1.0, 0.0], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0]), 0.5, 1e-6);
        near(line_point_factor3([0.5, 1.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]), 0.0, 1e-6);
    }
    #[test] fn line_point_factor_2d() {
        near(line_point_factor2([0.5, 1.0], [0.0, 0.0], [1.0, 0.0]), 0.5, 1e-6);
    }
    #[test] fn axis_dominant_to_m3_test() {
        let mat = axis_dominant_to_m3(normalize3([0.0, 0.0, 1.0]));
        // Basis is orthonormal with Z column = normal (C API agrees upstream).
        near3(mat[2], [0.0, 0.0, 1.0], 1e-6);
        for col in mat { near(len3(col), 1.0, 1e-6); }
        near(dot3(mat[0], mat[1]), 0.0, 1e-6);
        near(dot3(mat[0], mat[2]), 0.0, 1e-6);
        near(dot3(mat[1], mat[2]), 0.0, 1e-6);
    }
    #[test] fn isect_line_line_3d() {
        let (count, r1, _r2) = isect_line_line(
            [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 1.0, 0.0]);
        assert_eq!(count, 1);
        near(r1[0], 0.0, 1e-5);
        near(r1[1], 0.0, 1e-5);
    }
    #[test] fn isect_line_plane_test() {
        let hit = isect_line_plane(
            [0.0, 0.0, 0.0], [0.0, 0.0, 2.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
        assert!(hit.is_some());
        near3(hit.unwrap(), [0.0, 0.0, 1.0], 1e-6);
        assert!(isect_line_plane(
            [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]).is_none());
    }
    #[test] fn isect_point_tri_2d() {
        let (v1, v2, v3) = ([-1.0, 0.0], [1.0, 0.0], [0.0, 2.0]);
        assert_eq!(isect_point_tri([0.0, 0.5], v1, v2, v3), 1);
        assert_eq!(isect_point_tri([0.0, 3.0], v1, v2, v3), 0);
        assert_eq!(isect_point_tri([0.0, 0.5], v3, v2, v1), -1);
    }
    #[test] fn isect_point_quad_2d() {
        let (v1, v2, v3, v4) = ([0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]);
        assert_eq!(isect_point_quad([1.0, 1.0], v1, v2, v3, v4), 1);
        assert_eq!(isect_point_quad([3.0, 1.0], v1, v2, v3, v4), 0);
        assert_eq!(isect_point_quad([1.0, 1.0], v4, v3, v2, v1), -1);
    }
    #[test] fn isect_point_poly_test() {
        let verts = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        assert!(isect_point_poly([0.5, 0.5], &verts));
        assert!(!isect_point_poly([2.0, 0.5], &verts));
    }
    #[test] fn barycentric_weights_test() {
        let w = barycentric_weights(
            [0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0 / 3.0, 1.0 / 3.0]);
        near3(w, [1.0 / 3.0; 3], 1e-5);
    }
    #[test] fn poly_to_tri_count_test() {
        assert_eq!(poly_to_tri_count(1, 4), 2);
        assert_eq!(poly_to_tri_count(2, 6), 2);
        assert_eq!(poly_to_tri_count(5, 20), 10);
    }
    #[test] fn area_poly_test() {
        let verts = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        near(area_poly(&verts), 1.0, 1e-6);
        let tri = [[0.0, 0.0], [2.0, 0.0], [1.0, 1.0]];
        near(area_poly(&tri), 1.0, 1e-6);
    }
    #[test] fn interp_weights_poly_test() {
        let verts = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let w = interp_weights_poly(&verts, [0.5, 0.5]);
        for wi in w { near(wi, 0.25, 1e-5); }
    }
    #[test] fn interp_bilinear_quad_test() {
        let (v0, v1, v2, v3) = (
            [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]);
        near3(interp_bilinear_quad(v0, v1, v2, v3, 0.5, 0.5), [0.5, 0.5, 0.0], 1e-6);
        near3(interp_bilinear_quad(v0, v1, v2, v3, 0.25, 0.75), [0.25, 0.75, 0.0], 1e-6);
        assert_eq!(interp_bilinear_quad(v0, v1, v2, v3, 0.0, 0.0), v0);
        assert_eq!(interp_bilinear_quad(v0, v1, v2, v3, 1.0, 0.0), v1);
        assert_eq!(interp_bilinear_quad(v0, v1, v2, v3, 1.0, 1.0), v2);
        assert_eq!(interp_bilinear_quad(v0, v1, v2, v3, 0.0, 1.0), v3);
    }
    #[test] fn map_to_sphere_test() {
        let uv = map_to_sphere([0.0, 0.0, 1.0]);
        near(uv[0], 0.5, 1e-6);
        near(uv[1], 1.0, 1e-6); // atan2(0, -1)/pi = 1 (C API agrees upstream)
    }
}
