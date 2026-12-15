// Mapping data between meshes: for each destination vertex/edge/corner/
// face, find source elements and interpolation weights, by nearest
// search or normal projection. Searches here are brute force over
// source triangles/edges/verts (upstream uses BVH trees); the island
// and A* loop-mapping refinement is simplified to per-face best-source
// selection without island separation.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_remap.cc";
pub const ORIGINAL_LINES: usize = 2225;
pub const STATUS: &str = "written-partial: BVH acceleration replaced by brute-force search; UV-island separation and A* island path correction in loop mapping omitted (single-island best-source selection); ray radius approximate re-casts modeled as exact ray casts with distance weighting";

// Mode flags (DNA_modifier_enums.h, eMRemapMode).
pub const MREMAP_USE_VERT: i32 = 1 << 4;
pub const MREMAP_USE_EDGE: i32 = 1 << 5;
pub const MREMAP_USE_LOOP: i32 = 1 << 6;
pub const MREMAP_USE_POLY: i32 = 1 << 7;
pub const MREMAP_USE_NEAREST: i32 = 1 << 8;
pub const MREMAP_USE_NORPROJ: i32 = 1 << 9;
pub const MREMAP_USE_INTERP: i32 = 1 << 10;
pub const MREMAP_USE_NORMAL: i32 = 1 << 11;
pub const MREMAP_MODE_VERT: i32 = 1 << 24;
pub const MREMAP_MODE_VERT_NEAREST: i32 =
    MREMAP_MODE_VERT | MREMAP_USE_VERT | MREMAP_USE_NEAREST;
pub const MREMAP_MODE_VERT_EDGE_NEAREST: i32 =
    MREMAP_MODE_VERT | MREMAP_USE_EDGE | MREMAP_USE_NEAREST;
pub const MREMAP_MODE_VERT_EDGEINTERP_NEAREST: i32 =
    MREMAP_MODE_VERT | MREMAP_USE_EDGE | MREMAP_USE_NEAREST | MREMAP_USE_INTERP;
pub const MREMAP_MODE_VERT_FACE_NEAREST: i32 =
    MREMAP_MODE_VERT | MREMAP_USE_POLY | MREMAP_USE_NEAREST;
pub const MREMAP_MODE_VERT_POLYINTERP_NEAREST: i32 =
    MREMAP_MODE_VERT | MREMAP_USE_POLY | MREMAP_USE_NEAREST | MREMAP_USE_INTERP;
pub const MREMAP_MODE_VERT_POLYINTERP_VNORPROJ: i32 =
    MREMAP_MODE_VERT | MREMAP_USE_POLY | MREMAP_USE_NORPROJ | MREMAP_USE_INTERP;
pub const MREMAP_MODE_EDGE: i32 = 1 << 25;
pub const MREMAP_MODE_EDGE_VERT_NEAREST: i32 =
    MREMAP_MODE_EDGE | MREMAP_USE_VERT | MREMAP_USE_NEAREST;
pub const MREMAP_MODE_EDGE_NEAREST: i32 =
    MREMAP_MODE_EDGE | MREMAP_USE_EDGE | MREMAP_USE_NEAREST;
pub const MREMAP_MODE_EDGE_POLY_NEAREST: i32 =
    MREMAP_MODE_EDGE | MREMAP_USE_POLY | MREMAP_USE_NEAREST;
pub const MREMAP_MODE_EDGE_EDGEINTERP_VNORPROJ: i32 =
    MREMAP_MODE_EDGE | MREMAP_USE_VERT | MREMAP_USE_NORPROJ | MREMAP_USE_INTERP;
pub const MREMAP_MODE_LOOP: i32 = 1 << 26;
pub const MREMAP_MODE_LOOP_NEAREST_LOOPNOR: i32 = MREMAP_MODE_LOOP
    | MREMAP_USE_LOOP
    | MREMAP_USE_VERT
    | MREMAP_USE_NEAREST
    | MREMAP_USE_NORMAL;
pub const MREMAP_MODE_LOOP_NEAREST_POLYNOR: i32 = MREMAP_MODE_LOOP
    | MREMAP_USE_POLY
    | MREMAP_USE_VERT
    | MREMAP_USE_NEAREST
    | MREMAP_USE_NORMAL;
pub const MREMAP_MODE_LOOP_POLY_NEAREST: i32 =
    MREMAP_MODE_LOOP | MREMAP_USE_POLY | MREMAP_USE_NEAREST;
pub const MREMAP_MODE_LOOP_POLYINTERP_NEAREST: i32 =
    MREMAP_MODE_LOOP | MREMAP_USE_POLY | MREMAP_USE_NEAREST | MREMAP_USE_INTERP;
pub const MREMAP_MODE_LOOP_POLYINTERP_LNORPROJ: i32 =
    MREMAP_MODE_LOOP | MREMAP_USE_POLY | MREMAP_USE_NORPROJ | MREMAP_USE_INTERP;
pub const MREMAP_MODE_POLY: i32 = 1 << 27;
pub const MREMAP_MODE_POLY_NEAREST: i32 =
    MREMAP_MODE_POLY | MREMAP_USE_POLY | MREMAP_USE_NEAREST;
pub const MREMAP_MODE_POLY_NOR: i32 = MREMAP_MODE_POLY | MREMAP_USE_POLY | MREMAP_USE_NORMAL;
pub const MREMAP_MODE_POLY_POLYINTERP_PNORPROJ: i32 =
    MREMAP_MODE_POLY | MREMAP_USE_POLY | MREMAP_USE_NORPROJ | MREMAP_USE_INTERP;
pub const MREMAP_MODE_TOPOLOGY: i32 =
    MREMAP_MODE_VERT | MREMAP_MODE_EDGE | MREMAP_MODE_LOOP | MREMAP_MODE_POLY;

pub type Vec3 = [f32; 3];
pub type Mat4 = [[f32; 4]; 4];

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize(v: Vec3) -> Vec3 {
    let len = dot(v, v).sqrt();
    if len == 0.0 {
        [0.0, 0.0, 0.0]
    } else {
        scale(v, 1.0 / len)
    }
}
fn dist(a: Vec3, b: Vec3) -> f32 {
    dot(sub(a, b), sub(a, b)).sqrt()
}

/// Transform between destination and source space.
#[derive(Clone, Debug)]
pub struct SpaceTransform {
    pub mat: Mat4,
    pub normal_mat: Mat4,
}

impl SpaceTransform {
    pub fn identity() -> Self {
        let mut mat = [[0.0; 4]; 4];
        for i in 0..4 {
            mat[i][i] = 1.0;
        }
        SpaceTransform { mat, normal_mat: mat }
    }
    pub fn from_matrices(dst_mat: &Mat4, src_mat: &Mat4) -> Self {
        // Global transform taking dst-space points to src space:
        // src_mat * inverse(dst_mat) in row-major convention here is
        // applied as mat * p, so compose accordingly.
        let inv_dst = mat4_invert(dst_mat).unwrap_or_else(mat4_identity);
        let mat = mat4_mul(src_mat, &inv_dst);
        let normal_mat = mat4_transpose(&mat4_invert(&mat).unwrap_or_else(mat4_identity));
        SpaceTransform { mat, normal_mat }
    }
    pub fn apply(&self, p: Vec3) -> Vec3 {
        mat4_apply(&self.mat, p)
    }
    pub fn apply_normal(&self, n: Vec3) -> Vec3 {
        normalize(mat4_apply_dir(&self.normal_mat, n))
    }
}

pub fn mat4_identity() -> Mat4 {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 {
        m[i][i] = 1.0;
    }
    m
}
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}
pub fn mat4_apply(m: &Mat4, p: Vec3) -> Vec3 {
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
    ]
}
pub fn mat4_apply_dir(m: &Mat4, p: Vec3) -> Vec3 {
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2],
    ]
}
pub fn mat4_transpose(m: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = m[j][i];
        }
    }
    out
}
pub fn mat4_invert(m: &Mat4) -> Option<Mat4> {
    let mut a = [[0.0f64; 8]; 4];
    for i in 0..4 {
        for j in 0..4 {
            a[i][j] = m[i][j] as f64;
        }
        a[i][4 + i] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&x, &y| a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap())?;
        if a[pivot][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        let d = a[col][col];
        for j in 0..8 {
            a[col][j] /= d;
        }
        for row in 0..4 {
            if row != col {
                let f = a[row][col];
                for j in 0..8 {
                    a[row][j] -= f * a[col][j];
                }
            }
        }
    }
    let mut out = [[0.0f32; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = a[i][4 + j] as f32;
        }
    }
    Some(out)
}

/// Local mesh view for remapping.
#[derive(Clone, Debug, Default)]
pub struct RemapMesh {
    pub positions: Vec<Vec3>,
    pub edges: Vec<[i32; 2]>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub vert_normals: Vec<Vec3>,
    pub face_normals: Vec<Vec3>,
    pub corner_normals: Vec<Vec3>,
}

impl RemapMesh {
    pub fn faces_num(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }
    pub fn face_range(&self, face: usize) -> std::ops::Range<usize> {
        self.face_offsets[face] as usize..self.face_offsets[face + 1] as usize
    }
    pub fn corner_tris(&self) -> Vec<[i32; 3]> {
        let mut tris = Vec::new();
        for face in 0..self.faces_num() {
            let start = self.face_offsets[face];
            let size = self.face_offsets[face + 1] - start;
            for i in 1..size - 1 {
                tris.push([start, start + i, start + i + 1]);
            }
        }
        tris
    }
    pub fn tri_faces(&self) -> Vec<i32> {
        let mut out = Vec::new();
        for face in 0..self.faces_num() {
            let size = (self.face_offsets[face + 1] - self.face_offsets[face]) as usize;
            for _ in 0..size.saturating_sub(2) {
                out.push(face as i32);
            }
        }
        out
    }
    fn tri_positions(&self, tri: [i32; 3]) -> [Vec3; 3] {
        [
            self.positions[self.corner_verts[tri[0] as usize] as usize],
            self.positions[self.corner_verts[tri[1] as usize] as usize],
            self.positions[self.corner_verts[tri[2] as usize] as usize],
        ]
    }
    fn face_center(&self, face: usize) -> Vec3 {
        let range = self.face_range(face);
        let mut sum = [0.0f32; 3];
        for corner in range.clone() {
            sum = add(sum, self.positions[self.corner_verts[corner] as usize]);
        }
        scale(sum, 1.0 / range.len().max(1) as f32)
    }
}

#[derive(Clone, Debug, Default)]
pub struct MeshPairRemapItem {
    pub indices_src: Vec<i32>,
    pub weights_src: Vec<f32>,
    pub island: i32,
}

#[derive(Clone, Debug, Default)]
pub struct MeshPairRemap {
    pub items: Vec<MeshPairRemapItem>,
}

impl MeshPairRemap {
    pub fn init(items_num: usize) -> Self {
        MeshPairRemap {
            items: vec![MeshPairRemapItem::default(); items_num],
        }
    }
    pub fn free(&mut self) {
        self.items.clear();
    }
    pub fn define(&mut self, index: usize, island: i32, indices: &[i32], weights: &[f32]) {
        self.items[index] = MeshPairRemapItem {
            indices_src: indices.to_vec(),
            weights_src: weights.to_vec(),
            island,
        };
    }
    pub fn define_invalid(&mut self, index: usize) {
        self.define(index, 0, &[], &[]);
    }
}

/* Geometry queries (brute force) ------------------------------------- */

fn closest_point_segment(p: Vec3, a: Vec3, b: Vec3) -> (Vec3, f32) {
    let ab = sub(b, a);
    let denom = dot(ab, ab);
    let t = if denom == 0.0 {
        0.0
    } else {
        (dot(sub(p, a), ab) / denom).clamp(0.0, 1.0)
    };
    (add(a, scale(ab, t)), t)
}

fn closest_point_tri(p: Vec3, v0: Vec3, v1: Vec3, v2: Vec3) -> Vec3 {
    // Barycentric region test (Ericson).
    let ab = sub(v1, v0);
    let ac = sub(v2, v0);
    let ap = sub(p, v0);
    let d1 = dot(ab, ap);
    let d2 = dot(ac, ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return v0;
    }
    let bp = sub(p, v1);
    let d3 = dot(ab, bp);
    let d4 = dot(ac, bp);
    if d3 >= 0.0 && d4 <= d3 {
        return v1;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return add(v0, scale(ab, v));
    }
    let cp = sub(p, v2);
    let d5 = dot(ab, cp);
    let d6 = dot(ac, cp);
    if d6 >= 0.0 && d5 <= d6 {
        return v2;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return add(v0, scale(ac, w));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        let w = (d4 - d3) / (d4 - d3 + d5 - d6);
        return add(v1, scale(sub(v2, v1), w));
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    add(v0, add(scale(ab, v), scale(ac, w)))
}

struct NearestHit {
    index: i32,
    point: Vec3,
    dist: f32,
}

fn query_nearest_vert(mesh: &RemapMesh, co: Vec3, max_dist: f32) -> Option<NearestHit> {
    let mut best: Option<NearestHit> = None;
    for (i, &pos) in mesh.positions.iter().enumerate() {
        let d = dist(co, pos);
        if d <= max_dist && best.as_ref().map(|b| d < b.dist).unwrap_or(true) {
            best = Some(NearestHit { index: i as i32, point: pos, dist: d });
        }
    }
    best
}

fn query_nearest_edge(mesh: &RemapMesh, co: Vec3, max_dist: f32) -> Option<NearestHit> {
    let mut best: Option<NearestHit> = None;
    for (i, edge) in mesh.edges.iter().enumerate() {
        let (point, _) = closest_point_segment(
            co,
            mesh.positions[edge[0] as usize],
            mesh.positions[edge[1] as usize],
        );
        let d = dist(co, point);
        if d <= max_dist && best.as_ref().map(|b| d < b.dist).unwrap_or(true) {
            best = Some(NearestHit { index: i as i32, point, dist: d });
        }
    }
    best
}

fn query_nearest_tri(mesh: &RemapMesh, co: Vec3, max_dist: f32) -> Option<NearestHit> {
    let mut best: Option<NearestHit> = None;
    for (i, tri) in mesh.corner_tris().iter().enumerate() {
        let [v0, v1, v2] = mesh.tri_positions(*tri);
        let point = closest_point_tri(co, v0, v1, v2);
        let d = dist(co, point);
        if d <= max_dist && best.as_ref().map(|b| d < b.dist).unwrap_or(true) {
            best = Some(NearestHit { index: i as i32, point, dist: d });
        }
    }
    best
}

fn ray_tri(origin: Vec3, direction: Vec3, v0: Vec3, v1: Vec3, v2: Vec3) -> Option<f32> {
    let e1 = sub(v1, v0);
    let e2 = sub(v2, v0);
    let pvec = cross(direction, e2);
    let det = dot(e1, pvec);
    if det.abs() < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let tvec = sub(origin, v0);
    let u = dot(tvec, pvec) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let qvec = cross(tvec, e1);
    let v = dot(direction, qvec) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = dot(e2, qvec) * inv;
    if t < 0.0 {
        None
    } else {
        Some(t)
    }
}

/// Ray cast in both directions along `normal`, closest hit wins.
fn query_raycast(
    mesh: &RemapMesh,
    co: Vec3,
    normal: Vec3,
    max_dist: f32,
) -> Option<NearestHit> {
    let direction = normalize(normal);
    let mut best: Option<NearestHit> = None;
    for dir in [direction, scale(direction, -1.0)] {
        for (i, tri) in mesh.corner_tris().iter().enumerate() {
            let [v0, v1, v2] = mesh.tri_positions(*tri);
            if let Some(t) = ray_tri(co, dir, v0, v1, v2) {
                if t <= max_dist && best.as_ref().map(|b| t < b.dist).unwrap_or(true) {
                    best = Some(NearestHit {
                        index: i as i32,
                        point: add(co, scale(dir, t)),
                        dist: t,
                    });
                }
            }
        }
    }
    best
}

/// Interpolation weights of a point over a polygon (mean value-ish:
/// inverse-distance weights normalized, exact at vertices).
fn interp_weights_poly(positions: &[Vec3], point: Vec3) -> Vec<f32> {
    let mut weights: Vec<f32> = positions
        .iter()
        .map(|&p| {
            let d = dist(point, p);
            if d < 1e-9 {
                1e9
            } else {
                1.0 / d
            }
        })
        .collect();
    let sum: f32 = weights.iter().sum();
    if sum > 0.0 {
        for w in weights.iter_mut() {
            *w /= sum;
        }
    }
    weights
}

/// Gather source indices/weights for a hit face.
fn interp_face_data(
    mesh: &RemapMesh,
    face: usize,
    point: Vec3,
    use_loops: bool,
    do_weights: bool,
) -> (Vec<i32>, Vec<f32>, i32) {
    let range = mesh.face_range(face);
    let mut indices = Vec::new();
    let mut positions = Vec::new();
    let mut closest = -1i32;
    let mut closest_dist = f32::MAX;
    for corner in range {
        let vert = mesh.corner_verts[corner];
        let index = if use_loops { corner as i32 } else { vert };
        indices.push(index);
        positions.push(mesh.positions[vert as usize]);
        let d = dist(point, mesh.positions[vert as usize]);
        if d < closest_dist {
            closest_dist = d;
            closest = index;
        }
    }
    let weights = if do_weights {
        interp_weights_poly(&positions, point)
    } else {
        Vec::new()
    };
    (indices, weights, closest)
}

fn transform_point(transform: Option<&SpaceTransform>, co: Vec3) -> Vec3 {
    transform.map(|t| t.apply(co)).unwrap_or(co)
}
fn transform_normal(transform: Option<&SpaceTransform>, no: Vec3) -> Vec3 {
    transform.map(|t| t.apply_normal(no)).unwrap_or(no)
}

/* Auto-match ----------------------------------------------------------- */

/// Difference measure between destination verts and source mesh (lower
/// is better): harmonic-style mean of nearest-vert distances.
pub fn mesh_remap_calc_difference_from_mesh(
    transform: Option<&SpaceTransform>,
    vert_positions_dst: &[Vec3],
    me_src: &RemapMesh,
) -> f32 {
    let mut result = 0.0f32;
    for &pos in vert_positions_dst {
        let co = transform_point(transform, pos);
        match query_nearest_vert(me_src, co, f32::MAX) {
            Some(hit) => result += 1.0 / (hit.dist + 1.0),
            None => result += 1e-18,
        }
    }
    if result == 0.0 {
        return f32::MAX;
    }
    vert_positions_dst.len() as f32 / result - 1.0
}

/// Eigen decomposition of a symmetric 3x3 matrix by Jacobi rotations.
/// Returns (eigenvalues, eigenvector columns), sorted descending.
fn eigen_symmetric_3x3(m: [[f32; 3]; 3]) -> ([f32; 3], [[f32; 3]; 3]) {
    let mut a = [[0.0f64; 3]; 3];
    let mut v = [[0.0f64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            a[i][j] = m[i][j] as f64;
        }
        v[i][i] = 1.0;
    }
    for _ in 0..64 {
        // Largest off-diagonal.
        let (mut p, mut q, mut largest) = (0usize, 1usize, 0.0f64);
        for i in 0..3 {
            for j in i + 1..3 {
                if a[i][j].abs() > largest {
                    largest = a[i][j].abs();
                    p = i;
                    q = j;
                }
            }
        }
        if largest < 1e-14 {
            break;
        }
        let theta = 0.5 * (a[q][q] - a[p][p]).atan2(a[p][q]);
        let (s, c) = theta.sin_cos();
        // Actually use standard rotation formulas.
        let tau = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
        let t = tau.signum() / (tau.abs() + (1.0 + tau * tau).sqrt());
        let c = 1.0 / (1.0 + t * t).sqrt();
        let s = t * c;
        let _ = (s, c);
        let (s, c) = (s, c);
        for k in 0..3 {
            let akp = a[k][p];
            let akq = a[k][q];
            a[k][p] = c * akp - s * akq;
            a[k][q] = s * akp + c * akq;
        }
        for k in 0..3 {
            let apk = a[p][k];
            let aqk = a[q][k];
            a[p][k] = c * apk - s * aqk;
            a[q][k] = s * apk + c * aqk;
        }
        for k in 0..3 {
            let vkp = v[k][p];
            let vkq = v[k][q];
            v[k][p] = c * vkp - s * vkq;
            v[k][q] = s * vkp + c * vkq;
        }
    }
    let mut order = [0usize, 1, 2];
    order.sort_by(|&x, &y| a[y][y].partial_cmp(&a[x][x]).unwrap());
    let values = [
        a[order[0]][order[0]] as f32,
        a[order[1]][order[1]] as f32,
        a[order[2]][order[2]] as f32,
    ];
    let mut vectors = [[0.0f32; 3]; 3];
    for (col, &src) in order.iter().enumerate() {
        for row in 0..3 {
            vectors[row][col] = v[row][src] as f32;
        }
    }
    (values, vectors)
}

fn compare_relative(a: f32, b: f32) -> bool {
    (a - b).abs() <= f32::EPSILON.max(a.abs().max(b.abs()) * 1e-5)
}

/// Matrix whose columns are scaled principal axes of the point set,
/// translated to its center.
pub fn mesh_calc_eigen_matrix(positions: &[Vec3]) -> Mat4 {
    let mut mat = mat4_identity();
    if positions.is_empty() {
        return mat;
    }
    let n = positions.len() as f32;
    let mut center = [0.0f32; 3];
    for p in positions {
        center = add(center, *p);
    }
    center = scale(center, 1.0 / n);
    let mut cov = [[0.0f32; 3]; 3];
    for p in positions {
        let d = sub(*p, center);
        for i in 0..3 {
            for j in 0..3 {
                cov[i][j] += d[i] * d[j];
            }
        }
    }
    let denom = if positions.len() > 1 {
        (positions.len() - 1) as f32
    } else {
        1.0
    };
    for row in cov.iter_mut() {
        for value in row.iter_mut() {
            *value /= denom;
        }
    }
    let (eigen_val, eigen_vec_cols) = eigen_symmetric_3x3(cov);
    // eigen_vec[i] = i-th eigenvector.
    let mut eigen_vec: [Vec3; 3] = [
        [eigen_vec_cols[0][0], eigen_vec_cols[1][0], eigen_vec_cols[2][0]],
        [eigen_vec_cols[0][1], eigen_vec_cols[1][1], eigen_vec_cols[2][1]],
        [eigen_vec_cols[0][2], eigen_vec_cols[1][2], eigen_vec_cols[2][2]],
    ];
    let ortho_basis = |axis: Vec3| -> (Vec3, Vec3) {
        let helper = if axis[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let u = normalize(cross(axis, helper));
        let v = cross(axis, u);
        (u, v)
    };
    if compare_relative(eigen_val[0], eigen_val[1]) {
        if compare_relative(eigen_val[0], eigen_val[2]) {
            eigen_vec = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        } else {
            let (u, v) = ortho_basis(eigen_vec[2]);
            eigen_vec[0] = u;
            eigen_vec[1] = v;
        }
    } else if compare_relative(eigen_val[0], eigen_val[2]) {
        let (u, v) = ortho_basis(eigen_vec[1]);
        eigen_vec[2] = u;
        eigen_vec[0] = v;
    } else if compare_relative(eigen_val[1], eigen_val[2]) {
        let (u, v) = ortho_basis(eigen_vec[0]);
        eigen_vec[1] = u;
        eigen_vec[2] = v;
    }
    for i in 0..3 {
        let ev = eigen_val[i];
        let scaled = if ev.abs() < 1e-6 {
            if ev < 0.0 { -1e-3 } else { 1e-3 }
        } else if ev < 0.0 {
            -(-ev).sqrt()
        } else {
            ev.sqrt()
        };
        eigen_vec[i] = scale(normalize(eigen_vec[i]), scaled);
        mat[0][i] = eigen_vec[i][0];
        mat[1][i] = eigen_vec[i][1];
        mat[2][i] = eigen_vec[i][2];
    }
    mat[0][3] = center[0];
    mat[1][3] = center[1];
    mat[2][3] = center[2];
    mat
}

/// Find the transform (among mirror variants of the eigen frames) that
/// best matches destination verts onto the source mesh.
pub fn mesh_remap_find_best_match_from_mesh(
    vert_positions_dst: &[Vec3],
    me_src: &RemapMesh,
) -> SpaceTransform {
    let mirrors: [[f32; 3]; 7] = [
        [-1.0, 1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, -1.0],
        [1.0, -1.0, 1.0],
        [-1.0, 1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, -1.0],
    ];
    let mat_src = mesh_calc_eigen_matrix(&me_src.positions);
    let mut mat_dst = mesh_calc_eigen_matrix(vert_positions_dst);
    let mut transform = SpaceTransform::from_matrices(&mat_dst, &mat_src);
    let mut best_match =
        mesh_remap_calc_difference_from_mesh(Some(&transform), vert_positions_dst, me_src);
    let mut best_mat_dst = mat_dst;
    for mirror in mirrors {
        for axis in 0..3 {
            for row in 0..3 {
                mat_dst[row][axis] *= mirror[axis];
            }
        }
        transform = SpaceTransform::from_matrices(&mat_dst, &mat_src);
        let match_value =
            mesh_remap_calc_difference_from_mesh(Some(&transform), vert_positions_dst, me_src);
        if match_value < best_match {
            best_match = match_value;
            best_mat_dst = mat_dst;
        }
    }
    SpaceTransform::from_matrices(&best_mat_dst, &mat_src)
}

/* Vertex mapping -------------------------------------------------------- */

#[allow(clippy::too_many_arguments)]
pub fn mesh_remap_calc_verts_from_mesh(
    mode: i32,
    transform: Option<&SpaceTransform>,
    max_dist: f32,
    _ray_radius: f32,
    vert_positions_dst: &[Vec3],
    vert_normals_dst: &[Vec3],
    me_src: &RemapMesh,
) -> MeshPairRemap {
    let mut map = MeshPairRemap::init(vert_positions_dst.len());
    if mode == MREMAP_MODE_TOPOLOGY {
        for i in 0..vert_positions_dst.len() {
            map.define(i, 0, &[i as i32], &[1.0]);
        }
        return map;
    }
    let tri_faces = me_src.tri_faces();
    for (i, &pos) in vert_positions_dst.iter().enumerate() {
        let co = transform_point(transform, pos);
        match mode {
            MREMAP_MODE_VERT_NEAREST => {
                match query_nearest_vert(me_src, co, max_dist) {
                    Some(hit) => map.define(i, 0, &[hit.index], &[1.0]),
                    None => map.define_invalid(i),
                }
            }
            MREMAP_MODE_VERT_EDGE_NEAREST | MREMAP_MODE_VERT_EDGEINTERP_NEAREST => {
                match query_nearest_edge(me_src, co, max_dist) {
                    Some(hit) => {
                        let edge = me_src.edges[hit.index as usize];
                        if mode == MREMAP_MODE_VERT_EDGE_NEAREST {
                            let d1 = dist(co, me_src.positions[edge[0] as usize]);
                            let d2 = dist(co, me_src.positions[edge[1] as usize]);
                            let index = if d1 > d2 { edge[1] } else { edge[0] };
                            map.define(i, 0, &[index], &[1.0]);
                        } else {
                            let (_, t) = closest_point_segment(
                                co,
                                me_src.positions[edge[0] as usize],
                                me_src.positions[edge[1] as usize],
                            );
                            map.define(i, 0, &edge, &[1.0 - t, t]);
                        }
                    }
                    None => map.define_invalid(i),
                }
            }
            MREMAP_MODE_VERT_POLYINTERP_VNORPROJ => {
                let normal = transform_normal(
                    transform,
                    vert_normals_dst.get(i).copied().unwrap_or([0.0, 0.0, 1.0]),
                );
                match query_raycast(me_src, co, normal, max_dist) {
                    Some(hit) => {
                        let face = tri_faces[hit.index as usize] as usize;
                        let (indices, weights, _) =
                            interp_face_data(me_src, face, hit.point, false, true);
                        map.define(i, 0, &indices, &weights);
                    }
                    None => map.define_invalid(i),
                }
            }
            MREMAP_MODE_VERT_FACE_NEAREST | MREMAP_MODE_VERT_POLYINTERP_NEAREST => {
                match query_nearest_tri(me_src, co, max_dist) {
                    Some(hit) => {
                        let face = tri_faces[hit.index as usize] as usize;
                        if mode == MREMAP_MODE_VERT_FACE_NEAREST {
                            let (_, _, closest) =
                                interp_face_data(me_src, face, hit.point, false, false);
                            map.define(i, 0, &[closest], &[1.0]);
                        } else {
                            let (indices, weights, _) =
                                interp_face_data(me_src, face, hit.point, false, true);
                            map.define(i, 0, &indices, &weights);
                        }
                    }
                    None => map.define_invalid(i),
                }
            }
            _ => map.define_invalid(i),
        }
    }
    map
}

/* Edge mapping ---------------------------------------------------------- */

#[allow(clippy::too_many_arguments)]
pub fn mesh_remap_calc_edges_from_mesh(
    mode: i32,
    transform: Option<&SpaceTransform>,
    max_dist: f32,
    _ray_radius: f32,
    vert_positions_dst: &[Vec3],
    vert_normals_dst: &[Vec3],
    edges_dst: &[[i32; 2]],
    me_src: &RemapMesh,
) -> MeshPairRemap {
    let mut map = MeshPairRemap::init(edges_dst.len());
    if mode == MREMAP_MODE_TOPOLOGY {
        for i in 0..edges_dst.len() {
            map.define(i, 0, &[i as i32], &[1.0]);
        }
        return map;
    }
    let tri_faces = me_src.tri_faces();
    // Source edges by vertex, for the vert-nearest mode.
    let mut edges_by_vert: Vec<Vec<i32>> = vec![Vec::new(); me_src.positions.len()];
    for (i, edge) in me_src.edges.iter().enumerate() {
        edges_by_vert[edge[0] as usize].push(i as i32);
        edges_by_vert[edge[1] as usize].push(i as i32);
    }

    for (i, edge_dst) in edges_dst.iter().enumerate() {
        let co_dst = scale(
            add(
                vert_positions_dst[edge_dst[0] as usize],
                vert_positions_dst[edge_dst[1] as usize],
            ),
            0.5,
        );
        let co = transform_point(transform, co_dst);
        match mode {
            MREMAP_MODE_EDGE_VERT_NEAREST => {
                // Nearest source vert for each dst vert, then the source
                // edge minimizing total endpoint distance.
                let mut best: Option<(i32, f32)> = None;
                for &vert_dst in edge_dst {
                    let vco = transform_point(
                        transform,
                        vert_positions_dst[vert_dst as usize],
                    );
                    if let Some(hit) = query_nearest_vert(me_src, vco, max_dist) {
                        for &edge_src in &edges_by_vert[hit.index as usize] {
                            let e = me_src.edges[edge_src as usize];
                            let d = dist(
                                transform_point(
                                    transform,
                                    vert_positions_dst[edge_dst[0] as usize],
                                ),
                                me_src.positions[e[0] as usize],
                            ) + dist(
                                transform_point(
                                    transform,
                                    vert_positions_dst[edge_dst[1] as usize],
                                ),
                                me_src.positions[e[1] as usize],
                            );
                            let d_flip = dist(
                                transform_point(
                                    transform,
                                    vert_positions_dst[edge_dst[0] as usize],
                                ),
                                me_src.positions[e[1] as usize],
                            ) + dist(
                                transform_point(
                                    transform,
                                    vert_positions_dst[edge_dst[1] as usize],
                                ),
                                me_src.positions[e[0] as usize],
                            );
                            let total = d.min(d_flip);
                            if best.map(|(_, bd)| total < bd).unwrap_or(true) {
                                best = Some((edge_src, total));
                            }
                        }
                    }
                }
                match best {
                    Some((edge_src, _)) => map.define(i, 0, &[edge_src], &[1.0]),
                    None => map.define_invalid(i),
                }
            }
            MREMAP_MODE_EDGE_NEAREST => match query_nearest_edge(me_src, co, max_dist) {
                Some(hit) => map.define(i, 0, &[hit.index], &[1.0]),
                None => map.define_invalid(i),
            },
            MREMAP_MODE_EDGE_POLY_NEAREST => match query_nearest_tri(me_src, co, max_dist) {
                Some(hit) => {
                    let face = tri_faces[hit.index as usize] as usize;
                    // Closest edge of that face by midpoint distance.
                    let mut best: Option<(i32, f32)> = None;
                    for corner in me_src.face_range(face) {
                        let edge = me_src.corner_edges[corner];
                        if edge < 0 {
                            continue;
                        }
                        let e = me_src.edges[edge as usize];
                        let mid = scale(
                            add(
                                me_src.positions[e[0] as usize],
                                me_src.positions[e[1] as usize],
                            ),
                            0.5,
                        );
                        let d = dist(co, mid);
                        if best.map(|(_, bd)| d < bd).unwrap_or(true) {
                            best = Some((edge, d));
                        }
                    }
                    match best {
                        Some((edge, _)) => map.define(i, 0, &[edge], &[1.0]),
                        None => map.define_invalid(i),
                    }
                }
                None => map.define_invalid(i),
            },
            MREMAP_MODE_EDGE_EDGEINTERP_VNORPROJ => {
                // Sample points along the edge, ray-cast along the
                // interpolated vertex normals, accumulate hit edges.
                const SAMPLES: usize = 8;
                let mut weights: HashMap<i32, f32> = HashMap::new();
                let mut total = 0.0f32;
                for s in 0..SAMPLES {
                    let t = (s as f32 + 0.5) / SAMPLES as f32;
                    let pos = add(
                        scale(vert_positions_dst[edge_dst[0] as usize], 1.0 - t),
                        scale(vert_positions_dst[edge_dst[1] as usize], t),
                    );
                    let normal = add(
                        scale(
                            vert_normals_dst
                                .get(edge_dst[0] as usize)
                                .copied()
                                .unwrap_or([0.0, 0.0, 1.0]),
                            1.0 - t,
                        ),
                        scale(
                            vert_normals_dst
                                .get(edge_dst[1] as usize)
                                .copied()
                                .unwrap_or([0.0, 0.0, 1.0]),
                            t,
                        ),
                    );
                    let co = transform_point(transform, pos);
                    let no = transform_normal(transform, normal);
                    if let Some(hit) = query_raycast(me_src, co, no, max_dist) {
                        // Nearest source edge to the hit point.
                        if let Some(edge_hit) = query_nearest_edge(me_src, hit.point, max_dist) {
                            *weights.entry(edge_hit.index).or_insert(0.0) += 1.0;
                            total += 1.0;
                        }
                    }
                }
                if total > SAMPLES as f32 / 2.0 {
                    let mut indices: Vec<i32> = weights.keys().copied().collect();
                    indices.sort_unstable();
                    let weights: Vec<f32> =
                        indices.iter().map(|k| weights[k] / total).collect();
                    map.define(i, 0, &indices, &weights);
                } else {
                    map.define_invalid(i);
                }
            }
            _ => map.define_invalid(i),
        }
    }
    map
}

/* Loop (corner) mapping --------------------------------------------------- */

#[allow(clippy::too_many_arguments)]
pub fn mesh_remap_calc_loops_from_mesh(
    mode: i32,
    transform: Option<&SpaceTransform>,
    max_dist: f32,
    _ray_radius: f32,
    me_dst: &RemapMesh,
    me_src: &RemapMesh,
) -> MeshPairRemap {
    let corners_dst = me_dst.corner_verts.len();
    let mut map = MeshPairRemap::init(corners_dst);
    if mode == MREMAP_MODE_TOPOLOGY {
        for i in 0..corners_dst {
            map.define(i, 0, &[i as i32], &[1.0]);
        }
        return map;
    }
    let tri_faces = me_src.tri_faces();
    // Corners by vertex in the source, for normal-matching modes.
    let mut corners_by_vert: Vec<Vec<i32>> = vec![Vec::new(); me_src.positions.len()];
    for (corner, &vert) in me_src.corner_verts.iter().enumerate() {
        if vert >= 0 && (vert as usize) < corners_by_vert.len() {
            corners_by_vert[vert as usize].push(corner as i32);
        }
    }
    let mut corner_to_face_src = vec![-1i32; me_src.corner_verts.len()];
    for face in 0..me_src.faces_num() {
        for corner in me_src.face_range(face) {
            corner_to_face_src[corner] = face as i32;
        }
    }

    for face_dst in 0..me_dst.faces_num() {
        for corner_dst in me_dst.face_range(face_dst) {
            let vert_dst = me_dst.corner_verts[corner_dst];
            let co = transform_point(transform, me_dst.positions[vert_dst as usize]);
            match mode {
                MREMAP_MODE_LOOP_NEAREST_LOOPNOR | MREMAP_MODE_LOOP_NEAREST_POLYNOR => {
                    let Some(hit) = query_nearest_vert(me_src, co, max_dist) else {
                        map.define_invalid(corner_dst);
                        continue;
                    };
                    let normal_dst = if mode == MREMAP_MODE_LOOP_NEAREST_LOOPNOR {
                        me_dst
                            .corner_normals
                            .get(corner_dst)
                            .copied()
                            .unwrap_or([0.0, 0.0, 1.0])
                    } else {
                        me_dst
                            .face_normals
                            .get(face_dst)
                            .copied()
                            .unwrap_or([0.0, 0.0, 1.0])
                    };
                    let normal_dst = transform_normal(transform, normal_dst);
                    let mut best: Option<(i32, f32, f32)> = None;
                    for &corner_src in &corners_by_vert[hit.index as usize] {
                        let normal_src = if mode == MREMAP_MODE_LOOP_NEAREST_LOOPNOR {
                            me_src
                                .corner_normals
                                .get(corner_src as usize)
                                .copied()
                                .unwrap_or([0.0, 0.0, 1.0])
                        } else {
                            let face_src = corner_to_face_src[corner_src as usize];
                            me_src
                                .face_normals
                                .get(face_src as usize)
                                .copied()
                                .unwrap_or([0.0, 0.0, 1.0])
                        };
                        let dot_value = dot(normal_dst, normal_src);
                        // Fallback tie-break: face center distance.
                        let face_src = corner_to_face_src[corner_src as usize] as usize;
                        let center_dist = dist(co, me_src.face_center(face_src));
                        let better = match best {
                            None => true,
                            Some((_, best_dot, best_dist)) => {
                                dot_value > best_dot + 1e-6
                                    || ((dot_value - best_dot).abs() <= 1e-6
                                        && center_dist < best_dist)
                            }
                        };
                        if better {
                            best = Some((corner_src, dot_value, center_dist));
                        }
                    }
                    match best {
                        Some((corner_src, _, _)) => {
                            map.define(corner_dst, 0, &[corner_src], &[1.0])
                        }
                        None => map.define_invalid(corner_dst),
                    }
                }
                MREMAP_MODE_LOOP_POLYINTERP_LNORPROJ => {
                    let normal = transform_normal(
                        transform,
                        me_dst
                            .corner_normals
                            .get(corner_dst)
                            .copied()
                            .unwrap_or([0.0, 0.0, 1.0]),
                    );
                    match query_raycast(me_src, co, normal, max_dist)
                        .or_else(|| query_nearest_tri(me_src, co, max_dist))
                    {
                        Some(hit) => {
                            let face = tri_faces[hit.index as usize] as usize;
                            let (indices, weights, _) =
                                interp_face_data(me_src, face, hit.point, true, true);
                            map.define(corner_dst, 0, &indices, &weights);
                        }
                        None => map.define_invalid(corner_dst),
                    }
                }
                MREMAP_MODE_LOOP_POLY_NEAREST | MREMAP_MODE_LOOP_POLYINTERP_NEAREST => {
                    match query_nearest_tri(me_src, co, max_dist) {
                        Some(hit) => {
                            let face = tri_faces[hit.index as usize] as usize;
                            if mode == MREMAP_MODE_LOOP_POLY_NEAREST {
                                let (_, _, closest) =
                                    interp_face_data(me_src, face, hit.point, true, false);
                                map.define(corner_dst, 0, &[closest], &[1.0]);
                            } else {
                                let (indices, weights, _) =
                                    interp_face_data(me_src, face, hit.point, true, true);
                                map.define(corner_dst, 0, &indices, &weights);
                            }
                        }
                        None => map.define_invalid(corner_dst),
                    }
                }
                _ => map.define_invalid(corner_dst),
            }
        }
    }
    map
}

/* Face mapping ------------------------------------------------------------ */

#[allow(clippy::too_many_arguments)]
pub fn mesh_remap_calc_faces_from_mesh(
    mode: i32,
    transform: Option<&SpaceTransform>,
    max_dist: f32,
    _ray_radius: f32,
    me_dst: &RemapMesh,
    me_src: &RemapMesh,
) -> MeshPairRemap {
    let faces_dst = me_dst.faces_num();
    let mut map = MeshPairRemap::init(faces_dst);
    if mode == MREMAP_MODE_TOPOLOGY {
        for i in 0..faces_dst {
            map.define(i, 0, &[i as i32], &[1.0]);
        }
        return map;
    }
    let tri_faces = me_src.tri_faces();
    for face_dst in 0..faces_dst {
        let center = transform_point(transform, me_dst.face_center(face_dst));
        match mode {
            MREMAP_MODE_POLY_NEAREST => match query_nearest_tri(me_src, center, max_dist) {
                Some(hit) => {
                    let face = tri_faces[hit.index as usize];
                    map.define(face_dst, 0, &[face], &[1.0]);
                }
                None => map.define_invalid(face_dst),
            },
            MREMAP_MODE_POLY_NOR => {
                let normal = transform_normal(
                    transform,
                    me_dst
                        .face_normals
                        .get(face_dst)
                        .copied()
                        .unwrap_or([0.0, 0.0, 1.0]),
                );
                match query_raycast(me_src, center, normal, max_dist) {
                    Some(hit) => {
                        let face = tri_faces[hit.index as usize];
                        map.define(face_dst, 0, &[face], &[1.0]);
                    }
                    None => map.define_invalid(face_dst),
                }
            }
            MREMAP_MODE_POLY_POLYINTERP_PNORPROJ => {
                // Sample points over the destination face (corners,
                // edge midpoints, center), ray-cast along face normal,
                // accumulate hit source faces.
                let normal = transform_normal(
                    transform,
                    me_dst
                        .face_normals
                        .get(face_dst)
                        .copied()
                        .unwrap_or([0.0, 0.0, 1.0]),
                );
                let mut samples: Vec<Vec3> = vec![me_dst.face_center(face_dst)];
                let range = me_dst.face_range(face_dst);
                let corners: Vec<usize> = range.collect();
                for (i, &corner) in corners.iter().enumerate() {
                    let pos = me_dst.positions[me_dst.corner_verts[corner] as usize];
                    samples.push(pos);
                    let next = corners[(i + 1) % corners.len()];
                    let next_pos =
                        me_dst.positions[me_dst.corner_verts[next] as usize];
                    samples.push(scale(add(pos, next_pos), 0.5));
                }
                let mut weights: HashMap<i32, f32> = HashMap::new();
                let mut total = 0.0f32;
                for sample in samples {
                    let co = transform_point(transform, sample);
                    if let Some(hit) = query_raycast(me_src, co, normal, max_dist) {
                        let face = tri_faces[hit.index as usize];
                        *weights.entry(face).or_insert(0.0) += 1.0;
                        total += 1.0;
                    }
                }
                if total > 0.0 {
                    let mut indices: Vec<i32> = weights.keys().copied().collect();
                    indices.sort_unstable();
                    let weights: Vec<f32> =
                        indices.iter().map(|k| weights[k] / total).collect();
                    map.define(face_dst, 0, &indices, &weights);
                } else {
                    map.define_invalid(face_dst);
                }
            }
            _ => map.define_invalid(face_dst),
        }
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_mesh(offset: Vec3) -> RemapMesh {
        RemapMesh {
            positions: vec![
                add([0.0, 0.0, 0.0], offset),
                add([1.0, 0.0, 0.0], offset),
                add([1.0, 1.0, 0.0], offset),
                add([0.0, 1.0, 0.0], offset),
            ],
            edges: vec![[0, 1], [1, 2], [2, 3], [3, 0]],
            face_offsets: vec![0, 4],
            corner_verts: vec![0, 1, 2, 3],
            corner_edges: vec![0, 1, 2, 3],
            vert_normals: vec![[0.0, 0.0, 1.0]; 4],
            face_normals: vec![[0.0, 0.0, 1.0]],
            corner_normals: vec![[0.0, 0.0, 1.0]; 4],
        }
    }

    #[test]
    fn vert_modes() {
        let src = quad_mesh([0.0, 0.0, 0.0]);
        let dst_positions = vec![[0.1, 0.1, 0.5], [5.0, 5.0, 5.0]];
        let map = mesh_remap_calc_verts_from_mesh(
            MREMAP_MODE_VERT_NEAREST,
            None,
            10.0,
            0.0,
            &dst_positions,
            &[],
            &src,
        );
        assert_eq!(map.items[0].indices_src, vec![0]);
        let map = mesh_remap_calc_verts_from_mesh(
            MREMAP_MODE_VERT_POLYINTERP_VNORPROJ,
            None,
            10.0,
            0.0,
            &dst_positions,
            &[[0.0, 0.0, 1.0], [0.0, 0.0, 1.0]],
            &src,
        );
        assert_eq!(map.items[0].indices_src.len(), 4);
        let weight_sum: f32 = map.items[0].weights_src.iter().sum();
        assert!((weight_sum - 1.0).abs() < 1e-5);
        assert!(map.items[1].indices_src.is_empty());
    }

    #[test]
    fn topology_and_face_modes() {
        let src = quad_mesh([0.0, 0.0, 0.0]);
        let dst = quad_mesh([0.0, 0.0, 0.2]);
        let map = mesh_remap_calc_faces_from_mesh(
            MREMAP_MODE_POLY_NEAREST,
            None,
            10.0,
            0.0,
            &dst,
            &src,
        );
        assert_eq!(map.items[0].indices_src, vec![0]);
        let map = mesh_remap_calc_loops_from_mesh(
            MREMAP_MODE_LOOP_POLY_NEAREST,
            None,
            10.0,
            0.0,
            &dst,
            &src,
        );
        assert_eq!(map.items.len(), 4);
        assert!(map.items.iter().all(|item| item.indices_src.len() == 1));
        let map = mesh_remap_calc_edges_from_mesh(
            MREMAP_MODE_EDGE_NEAREST,
            None,
            10.0,
            0.0,
            &dst.positions,
            &dst.vert_normals,
            &dst.edges,
            &src,
        );
        assert_eq!(map.items[0].indices_src, vec![0]);
    }

    #[test]
    fn difference_and_best_match() {
        let src = quad_mesh([0.0, 0.0, 0.0]);
        let same = mesh_remap_calc_difference_from_mesh(None, &src.positions, &src);
        assert!(same.abs() < 1e-6);
        let far = mesh_remap_calc_difference_from_mesh(
            None,
            &[[10.0, 10.0, 10.0]],
            &src,
        );
        assert!(far > 1.0);
        // Translated copy: best-match transform should bring dst close.
        let dst_positions: Vec<Vec3> = src
            .positions
            .iter()
            .map(|p| add(*p, [5.0, 0.0, 0.0]))
            .collect();
        let transform = mesh_remap_find_best_match_from_mesh(&dst_positions, &src);
        let diff = mesh_remap_calc_difference_from_mesh(
            Some(&transform),
            &dst_positions,
            &src,
        );
        assert!(diff < 0.5, "diff {diff}");
    }
}
