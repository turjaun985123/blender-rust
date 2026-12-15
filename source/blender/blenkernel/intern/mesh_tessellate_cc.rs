//! Face tessellation: turning polygons into corner triangles. Triangles
//! pass through, quads split on a diagonal (flipped when that diagonal is
//! degenerate), and n-gons are projected to 2D and ear-clipped.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_tessellate.cc";
pub const ORIGINAL_LINES: usize = 267;
pub const STATUS: &str = "written";

pub type Vec3 = [f32; 3];

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize(v: Vec3) -> Vec3 {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len == 0.0 {
        [0.0, 0.0, 0.0]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

/// Newell normal of a polygon given by vertex positions.
pub fn polygon_normal(positions: &[Vec3]) -> Vec3 {
    let mut n = [0.0f32; 3];
    if positions.is_empty() {
        return [0.0, 0.0, 1.0];
    }
    let mut prev = positions[positions.len() - 1];
    for &curr in positions {
        n[0] += (prev[1] - curr[1]) * (prev[2] + curr[2]);
        n[1] += (prev[2] - curr[2]) * (prev[0] + curr[0]);
        n[2] += (prev[0] - curr[0]) * (prev[1] + curr[1]);
        prev = curr;
    }
    let n = normalize(n);
    if n == [0.0, 0.0, 0.0] {
        [0.0, 0.0, 1.0]
    } else {
        n
    }
}

/// Whether splitting quad (a,b,c,d) along a-c would be degenerate because
/// b, a, d style collinearity makes one side vanish; then b-d is better.
/// Approximation of the upstream fast check: flip when either a-c triangle
/// has near-zero area while a b-d triangle does not.
pub fn is_quad_flip_first_third(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> bool {
    fn area2(x: Vec3, y: Vec3, z: Vec3) -> f32 {
        let cr = cross(sub(y, x), sub(z, x));
        cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]
    }
    let ac = area2(a, b, c).min(area2(a, c, d));
    let bd = area2(b, c, d).min(area2(b, d, a));
    ac < 1e-12 && bd > ac
}

/// Orthonormal basis whose third axis opposes `normal`, so projected 2D
/// polygons wind counter-clockwise for ear clipping.
fn dominant_axis_basis(normal: Vec3) -> (Vec3, Vec3) {
    let axis = if normal[0].abs() <= normal[1].abs() && normal[0].abs() <= normal[2].abs() {
        [1.0, 0.0, 0.0]
    } else if normal[1].abs() <= normal[2].abs() {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let u = normalize(cross(axis, normal));
    let v = cross(normal, u);
    // Negate v so the projection flips winding like the upstream
    // negate-dominant-axis matrix, giving positive 2D cross products.
    (u, [-v[0], -v[1], -v[2]])
}

fn cross2(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn point_in_tri_2d(p: [f32; 2], a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> bool {
    let d1 = cross2(a, b, p);
    let d2 = cross2(b, c, p);
    let d3 = cross2(c, a, p);
    let neg = d1 < -1e-12 || d2 < -1e-12 || d3 < -1e-12;
    let pos = d1 > 1e-12 || d2 > 1e-12 || d3 > 1e-12;
    !(neg && pos)
}

/// Ear-clip a simple 2D polygon, returning index triples into it.
/// Falls back to a fan if no ear is found (degenerate input), so the
/// output always has `n - 2` triangles.
pub fn polyfill_calc_2d(points: &[[f32; 2]]) -> Vec<[usize; 3]> {
    let n = points.len();
    if n < 3 {
        return Vec::new();
    }
    // Signed area decides winding; work with CCW order internally.
    let mut area = 0.0f32;
    for i in 0..n {
        let a = points[i];
        let b = points[(i + 1) % n];
        area += a[0] * b[1] - b[0] * a[1];
    }
    let mut order: Vec<usize> = (0..n).collect();
    if area < 0.0 {
        order.reverse();
    }
    let mut tris = Vec::with_capacity(n - 2);
    let mut guard = 0usize;
    while order.len() > 3 {
        guard += 1;
        if guard > n * n + 16 {
            break;
        }
        let m = order.len();
        let mut clipped = false;
        for i in 0..m {
            let ia = order[(i + m - 1) % m];
            let ib = order[i];
            let ic = order[(i + 1) % m];
            if cross2(points[ia], points[ib], points[ic]) <= 1e-12 {
                continue; // reflex or degenerate corner
            }
            let mut ear = true;
            for &j in &order {
                if j == ia || j == ib || j == ic {
                    continue;
                }
                if point_in_tri_2d(points[j], points[ia], points[ib], points[ic]) {
                    ear = false;
                    break;
                }
            }
            if ear {
                tris.push([ia, ib, ic]);
                order.remove(i);
                clipped = true;
                break;
            }
        }
        if !clipped {
            break;
        }
    }
    if order.len() == 3 {
        tris.push([order[0], order[1], order[2]]);
    } else {
        // Degenerate remainder: fan it to keep the triangle count right.
        for i in 1..order.len().saturating_sub(1) {
            tris.push([order[0], order[i], order[i + 1]]);
        }
    }
    tris
}

/// Tessellate one face, appending corner-index triples. `face_start` is
/// the first corner of the face; corner vertex indices are global.
pub fn tessellate_face(
    corner_verts: &[i32],
    positions: &[Vec3],
    face_start: usize,
    face_size: usize,
    normal_precalc: Option<Vec3>,
    out: &mut Vec<[i32; 3]>,
) {
    let corner = |i: usize| (face_start + i) as i32;
    match face_size {
        0..=2 => {}
        3 => out.push([corner(0), corner(1), corner(2)]),
        4 => {
            let p = |i: usize| positions[corner_verts[face_start + i] as usize];
            if is_quad_flip_first_third(p(0), p(1), p(2), p(3)) {
                out.push([corner(0), corner(1), corner(3)]);
                out.push([corner(1), corner(2), corner(3)]);
            } else {
                out.push([corner(0), corner(1), corner(2)]);
                out.push([corner(0), corner(2), corner(3)]);
            }
        }
        _ => {
            let face_positions: Vec<Vec3> = (0..face_size)
                .map(|i| positions[corner_verts[face_start + i] as usize])
                .collect();
            let normal = normal_precalc.unwrap_or_else(|| polygon_normal(&face_positions));
            let (u, v) = dominant_axis_basis(normal);
            let proj: Vec<[f32; 2]> = face_positions
                .iter()
                .map(|p| {
                    [
                        p[0] * u[0] + p[1] * u[1] + p[2] * u[2],
                        p[0] * v[0] + p[1] * v[1] + p[2] * v[2],
                    ]
                })
                .collect();
            for tri in polyfill_calc_2d(&proj) {
                out.push([corner(tri[0]), corner(tri[1]), corner(tri[2])]);
            }
        }
    }
}

pub fn face_triangles_num(face_size: usize) -> usize {
    face_size.saturating_sub(2)
}

/// Triangle count for faces before `face_index` given corner offsets.
pub fn poly_to_tri_count(face_index: usize, corner_offset: usize) -> usize {
    // Each face contributes size-2; summed: corners - 2*faces.
    corner_offset - 2 * face_index
}

pub fn corner_tris_calc(
    positions: &[Vec3],
    face_offsets: &[i32],
    corner_verts: &[i32],
) -> Vec<[i32; 3]> {
    corner_tris_calc_impl(positions, face_offsets, corner_verts, None)
}

pub fn corner_tris_calc_with_normals(
    positions: &[Vec3],
    face_offsets: &[i32],
    corner_verts: &[i32],
    face_normals: &[Vec3],
) -> Vec<[i32; 3]> {
    corner_tris_calc_impl(positions, face_offsets, corner_verts, Some(face_normals))
}

fn corner_tris_calc_impl(
    positions: &[Vec3],
    face_offsets: &[i32],
    corner_verts: &[i32],
    face_normals: Option<&[Vec3]>,
) -> Vec<[i32; 3]> {
    let faces_num = face_offsets.len().saturating_sub(1);
    let total: usize = (0..faces_num)
        .map(|f| face_triangles_num((face_offsets[f + 1] - face_offsets[f]) as usize))
        .sum();
    let mut tris = Vec::with_capacity(total);
    for face in 0..faces_num {
        let start = face_offsets[face] as usize;
        let size = (face_offsets[face + 1] - face_offsets[face]) as usize;
        let normal = face_normals.map(|n| n[face]);
        tessellate_face(corner_verts, positions, start, size, normal, &mut tris);
    }
    tris
}

pub fn corner_tris_calc_face_indices(face_offsets: &[i32]) -> Vec<i32> {
    let faces_num = face_offsets.len().saturating_sub(1);
    let mut tri_faces = Vec::new();
    for face in 0..faces_num {
        let size = (face_offsets[face + 1] - face_offsets[face]) as usize;
        for _ in 0..face_triangles_num(size) {
            tri_faces.push(face as i32);
        }
    }
    tri_faces
}

pub fn vert_tris_from_corner_tris(corner_verts: &[i32], corner_tris: &[[i32; 3]]) -> Vec<[i32; 3]> {
    corner_tris
        .iter()
        .map(|tri| {
            [
                corner_verts[tri[0] as usize],
                corner_verts[tri[1] as usize],
                corner_verts[tri[2] as usize],
            ]
        })
        .collect()
}

/// For each side of a corner triangle, the real mesh edge index or -1
/// when the side is a tessellation diagonal. Result slot `i` is the edge
/// from corner `i` to the next corner in the triangle.
pub fn corner_tri_get_real_edges(
    edges: &[[i32; 2]],
    corner_verts: &[i32],
    corner_edges: &[i32],
    corner_tri: [i32; 3],
) -> [i32; 3] {
    let mut real = [-1i32; 3];
    for i in 0..3 {
        let next = (i + 1) % 3;
        // Upstream stores into slot of the *previous* corner; keep the
        // same convention: slot i holds edge corner_tri[i]->next via the
        // corner that starts that side in face order. We instead fill by
        // side start, which is the documented local convention.
        let c1 = corner_tri[i] as usize;
        let c2 = corner_tri[next] as usize;
        let v1 = corner_verts[c1];
        let v2 = corner_verts[c2];
        let edge_i = corner_edges[c1];
        if edge_i >= 0 && (edge_i as usize) < edges.len() {
            let e = edges[edge_i as usize];
            if (v1 == e[0] && v2 == e[1]) || (v1 == e[1] && v2 == e[0]) {
                real[i] = edge_i;
            }
        }
    }
    real
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quad_and_ngon_counts() {
        let positions = vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [2.0, 0.0, 0.0],
            [3.0, 0.0, 0.0],
            [3.0, 1.0, 0.0],
            [2.5, 1.5, 0.0],
            [2.0, 1.0, 0.0],
        ];
        let offsets = vec![0, 4, 9];
        let corner_verts: Vec<i32> = (0..9).collect();
        let tris = corner_tris_calc(&positions, &offsets, &corner_verts);
        assert_eq!(tris.len(), 2 + 3);
        assert_eq!(corner_tris_calc_face_indices(&offsets), vec![0, 0, 1, 1, 1]);
        let vt = vert_tris_from_corner_tris(&corner_verts, &tris);
        assert_eq!(vt[0], tris[0]);
    }

    #[test]
    fn concave_ngon_ear_clips() {
        // Arrow/chevron shape.
        let pts = vec![
            [0.0, 0.0],
            [2.0, 0.0],
            [2.0, 2.0],
            [1.0, 1.0],
            [0.0, 2.0],
        ];
        let tris = polyfill_calc_2d(&pts);
        assert_eq!(tris.len(), 3);
        for tri in tris {
            assert!(cross2(pts[tri[0]], pts[tri[1]], pts[tri[2]]) > 0.0);
        }
    }

    #[test]
    fn real_edges_mark_diagonal() {
        let edges = vec![[0, 1], [1, 2], [2, 3], [3, 0]];
        let corner_verts = vec![0, 1, 2, 3];
        let corner_edges = vec![0, 1, 2, 3];
        let real = corner_tri_get_real_edges(&edges, &corner_verts, &corner_edges, [0, 1, 2]);
        assert_eq!(real, [0, 1, -1]);
    }
}
