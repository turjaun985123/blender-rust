// Rust port of upstream Blender `source/blender/blenkernel/intern/annotations_geom.cc`.
//
// Upstream commit: 7d892b4e. Legacy grease-pencil/annotation stroke
// geometry: flatten the stroke to its best-fit 2D plane (axes from the
// first segment and the point at 3/4 length), triangulate the fill polygon,
// compute fill UVs (normalize to the [-1,1] box, translate, rotate about
// the centre, scale by 1/uv_scale), and accumulate arc length into
// `uv_fac`. Triangulation is an ear-clipping implementation standing in
// for `BLI_polyfill_calc`, honouring the same winding direction input.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/annotations_geom.cc";
pub const ORIGINAL_LINES: u32 = 246;
pub const STATUS: &str = "written";

pub type Vec3 = [f32; 3];
pub type Vec2 = [f32; 2];

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn normalize(v: Vec3) -> Vec3 {
    let len = dot(v, v).sqrt();
    if len == 0.0 { v } else { [v[0] / len, v[1] / len, v[2] / len] }
}
fn dist(a: Vec3, b: Vec3) -> f32 {
    dot(sub(a, b), sub(a, b)).sqrt()
}

#[derive(Clone, Debug, Default)]
pub struct StrokePoint {
    pub co: Vec3,
    pub uv_fill: Vec2,
    pub uv_fac: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Stroke {
    pub points: Vec<StrokePoint>,
    pub triangles: Vec<[u32; 3]>,
    pub uv_rotation: f32,
    pub uv_translation: Vec2,
    pub uv_scale: f32,
}

/// Upstream `stroke_2d_flat`: returns 2D points and winding direction
/// (1 = convex/CCW-ish per the signed cross sum, -1 otherwise).
pub fn stroke_2d_flat(points: &[StrokePoint]) -> (Vec<Vec2>, i32) {
    let n = points.len();
    debug_assert!(n >= 2);
    let p0 = points[0].co;
    let locx_raw = sub(points[1].co, p0);
    let p3 = points[(n as f32 * 0.75) as usize].co;
    // Two-point strokes scale the reference point to avoid a degenerate plane.
    let v3 = if n == 2 { [p3[0] * 0.001, p3[1] * 0.001, p3[2] * 0.001] } else { p3 };
    let loc3 = sub(v3, p0);
    let normal = cross(locx_raw, loc3);
    let locy_raw = cross(normal, locx_raw);
    let locx = normalize(locx_raw);
    let locy = normalize(locy_raw);

    let mut points2d = vec![[0.0f32; 2]; n];
    let tmp = sub(points[n - 1].co, p0);
    points2d[n - 1] = [dot(tmp, locx), dot(tmp, locy)];

    let mut cross_sum = 0.0f32;
    let mut prev = points2d[n - 1];
    for i in 0..n - 1 {
        let loc = sub(points[i].co, p0);
        points2d[i] = [dot(loc, locx), dot(loc, locy)];
        cross_sum += (points2d[i][0] - prev[0]) * (points2d[i][1] + prev[1]);
        prev = points2d[i];
    }
    (points2d, if cross_sum >= 0.0 { 1 } else { -1 })
}

/// Upstream `gpencil_calc_stroke_fill_uv`.
pub fn calc_stroke_fill_uv(points2d: &[Vec2], stroke: &Stroke, minv: Vec2, maxv: Vec2) -> Vec<Vec2> {
    let (s, c) = stroke.uv_rotation.sin_cos();
    let d = [maxv[0] - minv[0], maxv[1] - minv[1]];
    points2d
        .iter()
        .map(|p| {
            let mut uv = [(p[0] - minv[0]) / d[0], (p[1] - minv[1]) / d[1]];
            uv[0] += stroke.uv_translation[0];
            uv[1] += stroke.uv_translation[1];
            uv[0] -= 0.5;
            uv[1] -= 0.5;
            let (x, y) = (uv[0] * c - uv[1] * s, uv[0] * s + uv[1] * c);
            uv = [x + 0.5, y + 0.5];
            if stroke.uv_scale != 0.0 {
                uv[0] /= stroke.uv_scale;
                uv[1] /= stroke.uv_scale;
            }
            uv
        })
        .collect()
}

fn tri_area2(a: Vec2, b: Vec2, c: Vec2) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn point_in_tri(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> bool {
    let d1 = tri_area2(a, b, p);
    let d2 = tri_area2(b, c, p);
    let d3 = tri_area2(c, a, p);
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}

/// Ear-clipping polygon triangulation (upstream `BLI_polyfill_calc` role).
/// `direction` is the winding sign from [`stroke_2d_flat`]: note the
/// upstream cross sum is the negated shoelace sum, so direction 1 means
/// clockwise (negative signed area) in standard orientation.
pub fn polyfill_calc(points2d: &[Vec2], direction: i32) -> Vec<[u32; 3]> {
    let n = points2d.len();
    if n < 3 {
        return Vec::new();
    }
    // Desired signed-area sign for ears. Upstream `stroke_2d_flat`'s
    // cross sum omits the closing edge, so it can mis-sign `direction`
    // (a CCW unit square sums to exactly 0 -> direction 1); upstream
    // polyfill still emits n-2 triangles then. Verify against the full
    // signed area (the `coords_sign == 0` auto-detect path upstream)
    // and only fall back to `direction` for degenerate polygons.
    let signed_area2: f32 = (0..n)
        .map(|i| {
            let a = points2d[i];
            let b = points2d[(i + 1) % n];
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    let want = if signed_area2 > 0.0 {
        1.0f32
    } else if signed_area2 < 0.0 {
        -1.0
    } else if direction >= 0 {
        -1.0
    } else {
        1.0
    };
    let mut idx: Vec<u32> = (0..n as u32).collect();
    let mut tris = Vec::with_capacity(n - 2);
    let mut guard = 0usize;
    while idx.len() > 3 {
        guard += 1;
        if guard > n * n * 4 {
            break; // Degenerate polygon; emit what we have rather than hang.
        }
        let m = idx.len();
        let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
            let (a, b, c) = (points2d[ia as usize], points2d[ib as usize], points2d[ic as usize]);
            if tri_area2(a, b, c) * want <= 0.0 {
                continue; // Reflex or degenerate ear.
            }
            let occupied = idx.iter().any(|&j| {
                j != ia && j != ib && j != ic && point_in_tri(points2d[j as usize], a, b, c)
            });
            if occupied {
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

/// Upstream `stroke_fill_triangulate`.
pub fn stroke_fill_triangulate(stroke: &mut Stroke) {
    debug_assert!(stroke.points.len() >= 3);
    let (points2d, direction) = stroke_2d_flat(&stroke.points);
    let tris = polyfill_calc(&points2d, direction);
    // UV box is fixed at [-1,1]^2 upstream, not the stroke bounds.
    let uv = calc_stroke_fill_uv(&points2d, stroke, [-1.0, -1.0], [1.0, 1.0]);
    stroke.triangles = tris;
    for (point, uv) in stroke.points.iter_mut().zip(uv) {
        point.uv_fill = uv;
    }
}

/// Upstream `stroke_uv_update`: cumulative arc length into `uv_fac`.
pub fn stroke_uv_update(stroke: &mut Stroke) {
    if stroke.points.is_empty() {
        return;
    }
    let mut totlen = 0.0f32;
    stroke.points[0].uv_fac = 0.0;
    for i in 1..stroke.points.len() {
        totlen += dist(stroke.points[i - 1].co, stroke.points[i].co);
        stroke.points[i].uv_fac = totlen;
    }
}

/// Upstream `BKE_annotation_stroke_geometry_update`.
pub fn bke_annotation_stroke_geometry_update(stroke: Option<&mut Stroke>) {
    let Some(stroke) = stroke else { return };
    if stroke.points.len() > 2 {
        stroke_fill_triangulate(stroke);
    } else {
        stroke.triangles.clear();
    }
    stroke_uv_update(stroke);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn stroke(coords: &[[f32; 3]]) -> Stroke {
        Stroke {
            points: coords.iter().map(|&co| StrokePoint { co, ..Default::default() }).collect(),
            uv_scale: 1.0,
            ..Default::default()
        }
    }
    #[test]
    fn square_triangulates_and_uv() {
        let mut s = stroke(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]);
        bke_annotation_stroke_geometry_update(Some(&mut s));
        assert_eq!(s.triangles.len(), 2);
        assert!((s.points[3].uv_fac - 3.0).abs() < 1e-6);
        // First point projects to origin -> uv (0.5, 0.5) in the [-1,1] box.
        assert!((s.points[0].uv_fill[0] - 0.5).abs() < 1e-6);
    }
    #[test]
    fn two_points_no_triangles() {
        let mut s = stroke(&[[0.0, 0.0, 0.0], [3.0, 4.0, 0.0]]);
        bke_annotation_stroke_geometry_update(Some(&mut s));
        assert!(s.triangles.is_empty());
        assert!((s.points[1].uv_fac - 5.0).abs() < 1e-6);
        bke_annotation_stroke_geometry_update(None);
    }
    #[test]
    fn concave_polygon() {
        // Arrow/chevron shape in the XY plane.
        let mut s = stroke(&[
            [0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0],
            [1.0, 1.0, 0.0], [0.0, 2.0, 0.0],
        ]);
        bke_annotation_stroke_geometry_update(Some(&mut s));
        assert_eq!(s.triangles.len(), 3);
    }
}
