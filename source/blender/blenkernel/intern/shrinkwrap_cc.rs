//! Shrinkwrap projection kernels: nearest vertex, nearest surface,
//! axis/normal ray projection, and target-normal projection solved with
//! Newton's method on each candidate triangle (plus boundary-edge
//! handling for open meshes).
//!
//! Self-contained conversion: the target mesh, its derived topology and
//! the space transform are owned local types. Searches that upstream
//! accelerates with a BVH are exact brute-force scans here, which give
//! the same nearest hit (ties resolve to the lowest index).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/shrinkwrap.cc";
pub const ORIGINAL_LINES: usize = 1511;
pub const STATUS: &str = "written-partial: BVH acceleration replaced by exact brute-force scans; depsgraph/object lookup and evaluated-mesh fetching replaced by caller-supplied mesh and matrices; OpenSubdiv subdivided positions not evaluated (input positions used); parallel_for replaced by serial loops; boundary cache is rebuilt per tree instead of mesh-runtime cached";

// Shrink type values (DNA_modifier_enums.h, eShrinkwrap_Type).
pub const MOD_SHRINKWRAP_NEAREST_SURFACE: i32 = 0;
pub const MOD_SHRINKWRAP_PROJECT: i32 = 1;
pub const MOD_SHRINKWRAP_NEAREST_VERTEX: i32 = 2;
pub const MOD_SHRINKWRAP_TARGET_PROJECT: i32 = 3;
// Snap mode values (eShrinkwrap_Mode).
pub const MOD_SHRINKWRAP_ON_SURFACE: i32 = 0;
pub const MOD_SHRINKWRAP_INSIDE: i32 = 1;
pub const MOD_SHRINKWRAP_OUTSIDE: i32 = 2;
pub const MOD_SHRINKWRAP_OUTSIDE_SURFACE: i32 = 3;
pub const MOD_SHRINKWRAP_ABOVE_SURFACE: i32 = 4;
// Option bits (eShrinkwrap_Opts).
pub const MOD_SHRINKWRAP_PROJECT_ALLOW_POS_DIR: u8 = 1 << 0;
pub const MOD_SHRINKWRAP_PROJECT_ALLOW_NEG_DIR: u8 = 1 << 1;
pub const MOD_SHRINKWRAP_CULL_TARGET_FRONTFACE: u8 = 1 << 3;
pub const MOD_SHRINKWRAP_CULL_TARGET_BACKFACE: u8 = 1 << 4;
pub const MOD_SHRINKWRAP_KEEP_ABOVE_SURFACE: u8 = 1 << 5;
pub const MOD_SHRINKWRAP_INVERT_VGROUP: u8 = 1 << 6;
pub const MOD_SHRINKWRAP_INVERT_CULL_TARGET: u8 = 1 << 7;
pub const MOD_SHRINKWRAP_CULL_TARGET_MASK: u8 =
    MOD_SHRINKWRAP_CULL_TARGET_FRONTFACE | MOD_SHRINKWRAP_CULL_TARGET_BACKFACE;
// Projection axis bits (eShrinkwrap_ProjAxis).
pub const MOD_SHRINKWRAP_PROJECT_OVER_NORMAL: u8 = 0;
pub const MOD_SHRINKWRAP_PROJECT_OVER_X_AXIS: u8 = 1 << 0;
pub const MOD_SHRINKWRAP_PROJECT_OVER_Y_AXIS: u8 = 1 << 1;
pub const MOD_SHRINKWRAP_PROJECT_OVER_Z_AXIS: u8 = 1 << 2;

pub type Vec3 = [f32; 3];
/// Row-major 4x4 matrix acting on column vectors.
pub type Mat4 = [[f32; 4]; 4];

pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn madd(a: Vec3, b: Vec3, s: f32) -> Vec3 { add(a, scale(b, s)) }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(a: Vec3) -> f32 { dot(a, a).sqrt() }
fn len_sq(a: Vec3) -> f32 { dot(a, a) }
fn dist_sq(a: Vec3, b: Vec3) -> f32 { len_sq(sub(a, b)) }
fn normalize(a: Vec3) -> Vec3 {
    let l = len(a);
    if l > 0.0 { scale(a, 1.0 / l) } else { [0.0; 3] }
}
fn lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 { madd(a, sub(b, a), t) }
fn interp3(a: Vec3, b: Vec3, c: Vec3, w: [f32; 3]) -> Vec3 {
    add(add(scale(a, w[0]), scale(b, w[1])), scale(c, w[2]))
}
fn manhattan(a: Vec3) -> f32 { a[0].abs() + a[1].abs() + a[2].abs() }

pub fn mat4_mul_point(m: &Mat4, p: Vec3) -> Vec3 {
    let mut r = [0.0; 3];
    for i in 0..3 {
        r[i] = m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2] + m[i][3];
    }
    r
}
fn mat4_mul_dir(m: &Mat4, p: Vec3) -> Vec3 {
    let mut r = [0.0; 3];
    for i in 0..3 {
        r[i] = m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2];
    }
    r
}

/// Transform between the deformed object's local space and target space,
/// with its inverse supplied by the caller (object matrices upstream).
#[derive(Clone, Copy, Debug)]
pub struct SpaceTransform {
    pub local_to_target: Mat4,
    pub target_to_local: Mat4,
}
impl Default for SpaceTransform {
    fn default() -> Self {
        Self { local_to_target: MAT4_IDENTITY, target_to_local: MAT4_IDENTITY }
    }
}
impl SpaceTransform {
    pub fn apply(&self, p: Vec3) -> Vec3 { mat4_mul_point(&self.local_to_target, p) }
    pub fn invert(&self, p: Vec3) -> Vec3 { mat4_mul_point(&self.target_to_local, p) }
    /// Normals transform by the inverse-transpose; using the opposite
    /// matrix's 3x3 part gives exactly that direction.
    pub fn apply_normal(&self, n: Vec3) -> Vec3 {
        normalize(mat4_mul_dir(&transpose3(&self.target_to_local), n))
    }
    pub fn invert_normal(&self, n: Vec3) -> Vec3 {
        normalize(mat4_mul_dir(&transpose3(&self.local_to_target), n))
    }
}
fn transpose3(m: &Mat4) -> Mat4 {
    let mut r = MAT4_IDENTITY;
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = m[j][i];
        }
    }
    r
}

/// Target mesh with the topology the kernels need. Derived arrays
/// (edges, corners, corner triangles, normals) are filled by
/// [`Mesh::ensure_derived`] when left empty.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub edges: Vec<[usize; 2]>,
    pub faces: Vec<Vec<usize>>,
    pub corner_verts: Vec<usize>,
    pub corner_edges: Vec<i32>,
    pub corner_tris: Vec<[usize; 3]>,
    pub corner_tri_faces: Vec<usize>,
    pub vert_normals: Vec<Vec3>,
    pub face_normals: Vec<Vec3>,
    pub corner_normals: Vec<Vec3>,
    pub sharp_faces: Vec<bool>,
}

impl Mesh {
    pub fn new(positions: Vec<Vec3>, faces: Vec<Vec<usize>>) -> Self {
        Self { positions, faces, ..Default::default() }
    }

    pub fn ensure_derived(&mut self) {
        if self.corner_verts.is_empty() {
            for face in &self.faces {
                self.corner_verts.extend_from_slice(face);
            }
        }
        if self.edges.is_empty() {
            let mut seen: Vec<[usize; 2]> = Vec::new();
            for face in &self.faces {
                for i in 0..face.len() {
                    let a = face[i];
                    let b = face[(i + 1) % face.len()];
                    let e = if a < b { [a, b] } else { [b, a] };
                    if !seen.contains(&e) {
                        seen.push(e);
                    }
                }
            }
            self.edges = seen;
        }
        if self.corner_edges.len() != self.corner_verts.len() {
            self.corner_edges = vec![-1; self.corner_verts.len()];
            let mut corner = 0usize;
            for face in &self.faces {
                for i in 0..face.len() {
                    let a = face[i];
                    let b = face[(i + 1) % face.len()];
                    self.corner_edges[corner] = self
                        .edges
                        .iter()
                        .position(|e| (e[0] == a && e[1] == b) || (e[0] == b && e[1] == a))
                        .map(|p| p as i32)
                        .unwrap_or(-1);
                    corner += 1;
                }
            }
        }
        if self.corner_tris.is_empty() {
            let mut corner = 0usize;
            for (fi, face) in self.faces.iter().enumerate() {
                if face.len() >= 3 {
                    for i in 1..face.len() - 1 {
                        self.corner_tris.push([corner, corner + i, corner + i + 1]);
                        self.corner_tri_faces.push(fi);
                    }
                }
                corner += face.len();
            }
        }
        if self.face_normals.len() != self.faces.len() {
            self.face_normals = self
                .faces
                .iter()
                .map(|f| {
                    if f.len() < 3 {
                        [0.0; 3]
                    } else {
                        // Newell's method, robust for n-gons.
                        let mut n = [0.0; 3];
                        for i in 0..f.len() {
                            let a = self.positions[f[i]];
                            let b = self.positions[f[(i + 1) % f.len()]];
                            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
                            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
                            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
                        }
                        normalize(n)
                    }
                })
                .collect();
        }
        if self.vert_normals.len() != self.positions.len() {
            let mut acc = vec![[0.0f32; 3]; self.positions.len()];
            for tri in &self.corner_tris {
                let v = [
                    self.corner_verts[tri[0]],
                    self.corner_verts[tri[1]],
                    self.corner_verts[tri[2]],
                ];
                let n = cross(
                    sub(self.positions[v[1]], self.positions[v[0]]),
                    sub(self.positions[v[2]], self.positions[v[0]]),
                );
                for &vi in &v {
                    acc[vi] = add(acc[vi], n);
                }
            }
            self.vert_normals = acc.into_iter().map(normalize).collect();
        }
    }

    fn tri_verts(&self, tri: [usize; 3]) -> [usize; 3] {
        [
            self.corner_verts[tri[0]],
            self.corner_verts[tri[1]],
            self.corner_verts[tri[2]],
        ]
    }
    /// Mesh edge index for each side of a corner triangle, or -1 for a
    /// triangulation diagonal.
    fn tri_real_edges(&self, tri: [usize; 3]) -> [i32; 3] {
        let v = self.tri_verts(tri);
        let mut out = [-1; 3];
        for i in 0..3 {
            let e = self.corner_edges[tri[i]];
            if e >= 0 {
                let edge = self.edges[e as usize];
                let (a, b) = (v[i], v[(i + 1) % 3]);
                if (edge[0] == a && edge[1] == b) || (edge[0] == b && edge[1] == a) {
                    out[i] = e;
                }
            }
        }
        out
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BoundaryVertData {
    pub direction: Vec3,
    pub normal_plane: Vec3,
}

#[derive(Clone, Debug, Default)]
pub struct BoundaryData {
    pub edge_is_boundary: Vec<bool>,
    pub tri_has_boundary: Vec<bool>,
    pub vert_boundary_id: Vec<i32>,
    pub boundary_verts: Vec<BoundaryVertData>,
}
impl BoundaryData {
    pub fn has_boundary(&self) -> bool { !self.edge_is_boundary.is_empty() }
}

/// Prepared target: owned mesh plus optional boundary data.
#[derive(Clone, Debug)]
pub struct ShrinkwrapTreeData {
    pub mesh: Mesh,
    pub boundary: Option<BoundaryData>,
    pub has_normals: bool,
}

pub fn shrinkwrap_needs_normals(shrink_type: i32, shrink_mode: i32) -> bool {
    shrink_type == MOD_SHRINKWRAP_TARGET_PROJECT
        || (shrink_type != MOD_SHRINKWRAP_NEAREST_VERTEX
            && shrink_mode == MOD_SHRINKWRAP_ABOVE_SURFACE)
}

/// Build the prepared target; `None` mirrors the upstream early-outs
/// (no vertices, or no faces for surface modes).
pub fn shrinkwrap_init_tree(
    mut mesh: Mesh,
    shrink_type: i32,
    shrink_mode: i32,
    force_normals: bool,
) -> Option<ShrinkwrapTreeData> {
    if mesh.positions.is_empty() {
        return None;
    }
    mesh.ensure_derived();
    if shrink_type != MOD_SHRINKWRAP_NEAREST_VERTEX && mesh.faces.is_empty() {
        return None;
    }
    let has_normals = force_normals || shrinkwrap_needs_normals(shrink_type, shrink_mode);
    let boundary = if shrink_type == MOD_SHRINKWRAP_TARGET_PROJECT {
        Some(build_boundary_data(&mesh))
    } else {
        None
    };
    Some(ShrinkwrapTreeData { mesh, boundary, has_normals })
}

fn merge_vert_dir(
    verts: &mut [BoundaryVertData],
    status: &mut [i8],
    index: usize,
    edge_dir: Vec3,
    side: i8,
) {
    let direction = &mut verts[index].direction;
    // Flip the contribution when it would cancel the accumulated one:
    // second edge sharing the same endpoint role, or a later edge
    // pointing against the running average.
    let flip = if status[index] >= 0 {
        status[index] == side
    } else {
        dot(*direction, edge_dir) < 0.0
    };
    *direction = if flip { sub(*direction, edge_dir) } else { add(*direction, edge_dir) };
    status[index] = if status[index] == 0 { side } else { -1 };
}

pub fn build_boundary_data(mesh: &Mesh) -> BoundaryData {
    // Count incident faces per edge, capped at two.
    let mut edge_mode = vec![0i8; mesh.edges.len()];
    for &e in &mesh.corner_edges {
        if e >= 0 && edge_mode[e as usize] < 2 {
            edge_mode[e as usize] += 1;
        }
    }
    let edge_is_boundary: Vec<bool> = edge_mode.iter().map(|&m| m == 1).collect();
    if !edge_is_boundary.iter().any(|&b| b) {
        return BoundaryData::default();
    }
    let tri_has_boundary: Vec<bool> = mesh
        .corner_tris
        .iter()
        .map(|&tri| {
            mesh.tri_real_edges(tri)
                .iter()
                .any(|&e| e >= 0 && edge_is_boundary[e as usize])
        })
        .collect();
    let mut vert_boundary_id = vec![0i32; mesh.positions.len()];
    for (i, edge) in mesh.edges.iter().enumerate() {
        if edge_is_boundary[i] {
            vert_boundary_id[edge[0]] = 1;
            vert_boundary_id[edge[1]] = 1;
        }
    }
    let mut count = 0i32;
    for id in vert_boundary_id.iter_mut() {
        if *id != 0 {
            *id = count;
            count += 1;
        } else {
            *id = -1;
        }
    }
    let mut boundary_verts = vec![BoundaryVertData::default(); count as usize];
    let mut status = vec![0i8; count as usize];
    for (i, edge) in mesh.edges.iter().enumerate() {
        if edge_is_boundary[i] {
            let dir = normalize(sub(mesh.positions[edge[1]], mesh.positions[edge[0]]));
            merge_vert_dir(
                &mut boundary_verts,
                &mut status,
                vert_boundary_id[edge[0]] as usize,
                dir,
                1,
            );
            merge_vert_dir(
                &mut boundary_verts,
                &mut status,
                vert_boundary_id[edge[1]] as usize,
                dir,
                2,
            );
        }
    }
    for (i, &bid) in vert_boundary_id.iter().enumerate() {
        if bid >= 0 {
            let vdata = &mut boundary_verts[bid as usize];
            vdata.direction = normalize(vdata.direction);
            let n = mesh.vert_normals[i];
            let tmp = cross(n, vdata.direction);
            vdata.normal_plane = normalize(cross(tmp, n));
        }
    }
    BoundaryData { edge_is_boundary, tri_has_boundary, vert_boundary_id, boundary_verts }
}

/// Closest point on a triangle (region tests after Ericson).
pub fn closest_on_tri(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let ab = sub(b, a);
    let ac = sub(c, a);
    let ap = sub(p, a);
    let d1 = dot(ab, ap);
    let d2 = dot(ac, ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub(p, b);
    let d3 = dot(ab, bp);
    let d4 = dot(ac, bp);
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return madd(a, ab, d1 / (d1 - d3));
    }
    let cp = sub(p, c);
    let d5 = dot(ab, cp);
    let d6 = dot(ac, cp);
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return madd(a, ac, d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return madd(b, sub(c, b), (d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let denom = 1.0 / (va + vb + vc);
    madd(madd(a, ab, vb * denom), ac, vc * denom)
}

/// Barycentric weights of the projection of `p` onto triangle plane.
pub fn interp_weights_tri(a: Vec3, b: Vec3, c: Vec3, p: Vec3) -> [f32; 3] {
    let v0 = sub(b, a);
    let v1 = sub(c, a);
    let v2 = sub(p, a);
    let d00 = dot(v0, v0);
    let d01 = dot(v0, v1);
    let d11 = dot(v1, v1);
    let d20 = dot(v2, v0);
    let d21 = dot(v2, v1);
    let denom = d00 * d11 - d01 * d01;
    if denom.abs() < f32::EPSILON {
        return [1.0, 0.0, 0.0];
    }
    let v = (d11 * d20 - d01 * d21) / denom;
    let w = (d00 * d21 - d01 * d20) / denom;
    [1.0 - v - w, v, w]
}

/// Ray/triangle test; returns (distance, barycentric weights).
fn ray_tri(origin: Vec3, dir: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<(f32, [f32; 3])> {
    let e1 = sub(b, a);
    let e2 = sub(c, a);
    let pv = cross(dir, e2);
    let det = dot(e1, pv);
    if det.abs() < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let tv = sub(origin, a);
    let u = dot(tv, pv) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let qv = cross(tv, e1);
    let v = dot(dir, qv) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = dot(e2, qv) * inv;
    if t < 0.0 {
        return None;
    }
    Some((t, [1.0 - u - v, u, v]))
}

#[derive(Clone, Copy, Debug)]
pub struct RayHit {
    pub index: i32,
    pub co: Vec3,
    pub no: Vec3,
    pub dist: f32,
}
impl Default for RayHit {
    fn default() -> Self {
        Self { index: -1, co: [0.0; 3], no: [0.0; 3], dist: f32::MAX }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct NearestHit {
    pub index: i32,
    pub co: Vec3,
    pub no: Vec3,
    pub dist_sq: f32,
}
impl Default for NearestHit {
    fn default() -> Self {
        Self { index: -1, co: [0.0; 3], no: [0.0; 3], dist_sq: f32::MAX }
    }
}

/// Cast one ray against the target, honouring face culling. `hit.dist`
/// is the current best distance and is only tightened.
pub fn shrinkwrap_project_normal(
    options: u8,
    vert: Vec3,
    dir: Vec3,
    transform: Option<&SpaceTransform>,
    tree: &ShrinkwrapTreeData,
    hit: &mut RayHit,
) -> bool {
    let (co, no) = match transform {
        Some(t) => (t.apply(vert), t.apply_normal(dir)),
        None => (vert, dir),
    };
    let mesh = &tree.mesh;
    let mut best: Option<(f32, usize, Vec3, Vec3)> = None;
    for (i, tri) in mesh.corner_tris.iter().enumerate() {
        let v = mesh.tri_verts(*tri);
        let (a, b, c) = (mesh.positions[v[0]], mesh.positions[v[1]], mesh.positions[v[2]]);
        if let Some((t, _w)) = ray_tri(co, no, a, b, c) {
            if t <= hit.dist && best.map(|(bt, _, _, _)| t < bt).unwrap_or(true) {
                let face_no = normalize(cross(sub(b, a), sub(c, a)));
                best = Some((t, i, madd(co, no, t), face_no));
            }
        }
    }
    let Some((t, index, hit_co, mut hit_no)) = best else {
        return false;
    };
    if let Some(tr) = transform {
        hit_no = tr.invert_normal(hit_no);
    }
    if options & MOD_SHRINKWRAP_CULL_TARGET_MASK != 0 {
        let d = dot(dir, hit_no);
        if ((options & MOD_SHRINKWRAP_CULL_TARGET_FRONTFACE != 0) && d <= 0.0)
            || ((options & MOD_SHRINKWRAP_CULL_TARGET_BACKFACE != 0) && d >= 0.0)
        {
            return false;
        }
    }
    hit.index = index as i32;
    hit.dist = t;
    hit.no = hit_no;
    hit.co = match transform {
        Some(tr) => tr.invert(hit_co),
        None => hit_co,
    };
    true
}

// ---- Target-normal projection: Newton solve on one triangle ----

struct TargetProjectTriData {
    vtri_co: [Vec3; 3],
    vtri_no: [Vec3; 3],
    point_co: Vec3,
    n0_minus_n2: Vec3,
    n1_minus_n2: Vec3,
    c0_minus_c2: Vec3,
    c1_minus_c2: Vec3,
    co_interp: Vec3,
    no_interp: Vec3,
}

impl TargetProjectTriData {
    /// Residual of `surface(w) + l * normal(w) - point = 0` for
    /// x = [w0, w1, l], w2 = 1 - w0 - w1.
    fn deviation(&mut self, x: [f32; 3]) -> Vec3 {
        let w = [x[0], x[1], 1.0 - x[0] - x[1]];
        self.co_interp = interp3(self.vtri_co[0], self.vtri_co[1], self.vtri_co[2], w);
        self.no_interp = interp3(self.vtri_no[0], self.vtri_no[1], self.vtri_no[2], w);
        sub(madd(self.co_interp, self.no_interp, x[2]), self.point_co)
    }
    /// Jacobian columns: derivatives w.r.t. w0, w1, l.
    fn jacobian(&self, x: [f32; 3]) -> [Vec3; 3] {
        [
            madd(self.c0_minus_c2, self.n0_minus_n2, x[2]),
            madd(self.c1_minus_c2, self.n1_minus_n2, x[2]),
            madd(madd(self.vtri_no[2], self.n0_minus_n2, x[0]), self.n1_minus_n2, x[1]),
        ]
    }
}

fn target_project_tri_clamp(x: &mut [f32; 3]) {
    x[0] = x[0].max(0.0);
    x[1] = x[1].max(0.0);
    if x[0] + x[1] > 1.0 {
        x[0] /= x[0] + x[1];
        x[1] = 1.0 - x[0];
    }
}

/// Keep a Newton step (subtracted from x) inside the barycentric
/// triangle, sliding along a boundary when already on it. Returns
/// false when the solution clearly lies outside this triangle.
fn target_project_tri_correct(x: [f32; 3], step: &mut [f32; 3], x_next: &mut [f32; 3]) -> bool {
    let epsilon = 1e-5f32;
    let dir_epsilon = 0.5f32;
    let mut fixed = false;
    let mut locked = false;
    let sum = x[0] + x[1];
    let sstep = -(step[0] + step[1]);
    if sum + sstep > 1.0 {
        let ldist = 1.0 - sum;
        if ldist < epsilon * std::f32::consts::SQRT_2 {
            let step_len = (step[0] * step[0] + step[1] * step[1]).sqrt();
            if step_len > epsilon && sstep > step_len * dir_epsilon * std::f32::consts::SQRT_2 {
                return false;
            }
            let adj = (sum + sstep - 1.0) * 0.5;
            step[0] += adj;
            step[1] += adj;
            fixed = true;
            locked = true;
        } else {
            let f = ldist / sstep;
            for s in step.iter_mut() {
                *s *= f;
            }
            fixed = true;
        }
    }
    for i in 0..2 {
        if step[i] > x[i] {
            if x[i] < epsilon {
                let step_len = (step[0] * step[0] + step[1] * step[1]).sqrt();
                if step_len > epsilon && (locked || step[i] > step_len * dir_epsilon) {
                    return false;
                }
                step[i] = x[i];
                fixed = true;
            } else {
                let f = x[i] / step[i];
                for s in step.iter_mut() {
                    *s *= f;
                }
                fixed = true;
            }
        }
    }
    if fixed {
        *x_next = [x[0] - step[0], x[1] - step[1], x[2] - step[2]];
        target_project_tri_clamp(x_next);
    }
    true
}

/// Solve a 3x3 system given by columns; None when singular.
fn solve3(cols: [Vec3; 3], rhs: Vec3) -> Option<[f32; 3]> {
    // Rows of the matrix.
    let m = [
        [cols[0][0], cols[1][0], cols[2][0]],
        [cols[0][1], cols[1][1], cols[2][1]],
        [cols[0][2], cols[1][2], cols[2][2]],
    ];
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    if det.abs() < 1e-20 {
        return None;
    }
    let inv = 1.0 / det;
    let mut x = [0.0; 3];
    for col in 0..3 {
        let mut mm = m;
        for row in 0..3 {
            mm[row][col] = rhs[row];
        }
        x[col] = (mm[0][0] * (mm[1][1] * mm[2][2] - mm[1][2] * mm[2][1])
            - mm[0][1] * (mm[1][0] * mm[2][2] - mm[1][2] * mm[2][0])
            + mm[0][2] * (mm[1][0] * mm[2][1] - mm[1][1] * mm[2][0]))
            * inv;
    }
    Some(x)
}

fn target_project_solve_point_tri(
    vtri_co: [Vec3; 3],
    vtri_no: [Vec3; 3],
    point_co: Vec3,
    hit_co: Vec3,
    hit_dist_sq: f32,
) -> Option<(Vec3, Vec3)> {
    let dist = hit_dist_sq.sqrt();
    let magnitude = dist
        + manhattan(vtri_co[0])
        + manhattan(vtri_co[1])
        + manhattan(vtri_co[2]);
    let epsilon = magnitude * 1.0e-6;
    let w = interp_weights_tri(vtri_co[0], vtri_co[1], vtri_co[2], hit_co);
    let no = interp3(vtri_no[0], vtri_no[1], vtri_no[2], w);
    let mut x = [w[0], w[1], if dot(sub(point_co, hit_co), no) < 0.0 { -dist } else { dist }];
    let mut data = TargetProjectTriData {
        vtri_co,
        vtri_no,
        point_co,
        n0_minus_n2: sub(vtri_no[0], vtri_no[2]),
        n1_minus_n2: sub(vtri_no[1], vtri_no[2]),
        c0_minus_c2: sub(vtri_co[0], vtri_co[2]),
        c1_minus_c2: sub(vtri_co[1], vtri_co[2]),
        co_interp: [0.0; 3],
        no_interp: [0.0; 3],
    };
    target_project_tri_clamp(&mut x);
    // Newton iterations with the boundary-aware step correction.
    for _ in 0..20 {
        let delta = data.deviation(x);
        if delta.iter().all(|d| d.abs() <= epsilon) {
            return Some((data.co_interp, data.no_interp));
        }
        let mut step = solve3(data.jacobian(x), delta)?;
        let mut x_next = [x[0] - step[0], x[1] - step[1], x[2] - step[2]];
        if !target_project_tri_correct(x, &mut step, &mut x_next) {
            return None;
        }
        x = x_next;
    }
    let delta = data.deviation(x);
    if delta.iter().all(|d| d.abs() <= epsilon * 10.0) {
        Some((data.co_interp, data.no_interp))
    } else {
        None
    }
}

fn update_hit(nearest: &mut NearestHit, index: usize, co: Vec3, hit_co: Vec3, hit_no: Vec3) -> bool {
    let d = dist_sq(hit_co, co);
    if d < nearest.dist_sq {
        nearest.index = index as i32;
        nearest.dist_sq = d;
        nearest.co = hit_co;
        nearest.no = normalize(hit_no);
        true
    } else {
        false
    }
}

/// Boundary edge treated as a thin cylinder: solve for the edge
/// parameter where the interpolated in-plane normal is perpendicular
/// to the offset from the query point.
fn target_project_edge(
    tree: &ShrinkwrapTreeData,
    index: usize,
    co: Vec3,
    nearest: &mut NearestHit,
    eidx: usize,
) {
    let mesh = &tree.mesh;
    let Some(boundary) = &tree.boundary else { return };
    let edge = mesh.edges[eidx];
    let vedge_co = [mesh.positions[edge[0]], mesh.positions[edge[1]]];
    let bid = [
        boundary.vert_boundary_id[edge[0]],
        boundary.vert_boundary_id[edge[1]],
    ];
    if bid[0] < 0 || bid[1] < 0 {
        return;
    }
    let mut vedge_dir = [
        boundary.boundary_verts[bid[0] as usize].normal_plane,
        boundary.boundary_verts[bid[1] as usize].normal_plane,
    ];
    let dir = sub(vedge_co[1], vedge_co[0]);
    for i in 0..2 {
        if dot(boundary.boundary_verts[bid[i] as usize].direction, dir) < 0.0 {
            vedge_dir[i] = scale(vedge_dir[i], -1.0);
        }
    }
    let d0v0 = dot(vedge_dir[0], vedge_co[0]);
    let d0v1 = dot(vedge_dir[0], vedge_co[1]);
    let d1v0 = dot(vedge_dir[1], vedge_co[0]);
    let d1v1 = dot(vedge_dir[1], vedge_co[1]);
    let d0co = dot(vedge_dir[0], co);
    let a = d0v1 - d0v0 + d1v0 - d1v1;
    if a == 0.0 {
        return;
    }
    let b = 2.0 * d0v0 - d0v1 - d0co - d1v0 + dot(vedge_dir[1], co);
    let c = d0co - d0v0;
    let det = b * b - 4.0 * a * c;
    if det < 0.0 {
        return;
    }
    let sdet = det.sqrt();
    let roots: &[f32] = if det > 0.0 { &[1.0, -1.0] } else { &[0.0] };
    for &sign in roots {
        let mut x = (-b + sign * sdet) / (2.0 * a);
        if (-1e-6..=1.0 + 1e-6).contains(&x) {
            x = x.clamp(0.0, 1.0);
            let hit_co = lerp(vedge_co[0], vedge_co[1], x);
            let hit_no = lerp(mesh.vert_normals[edge[0]], mesh.vert_normals[edge[1]], x);
            update_hit(nearest, index, co, hit_co, hit_no);
        }
    }
}

fn mesh_corner_tri_target_project(
    tree: &ShrinkwrapTreeData,
    index: usize,
    co: Vec3,
    nearest: &mut NearestHit,
) {
    let mesh = &tree.mesh;
    let v = mesh.tri_verts(mesh.corner_tris[index]);
    let vtri_co = [mesh.positions[v[0]], mesh.positions[v[1]], mesh.positions[v[2]]];
    let raw_hit = closest_on_tri(co, vtri_co[0], vtri_co[1], vtri_co[2]);
    let d = dist_sq(co, raw_hit);
    if d >= nearest.dist_sq {
        return;
    }
    let vtri_no = [mesh.vert_normals[v[0]], mesh.vert_normals[v[1]], mesh.vert_normals[v[2]]];
    if let Some((hit_co, hit_no)) =
        target_project_solve_point_tri(vtri_co, vtri_no, co, raw_hit, d)
    {
        update_hit(nearest, index, co, hit_co, hit_no);
    } else if let Some(boundary) = &tree.boundary {
        if boundary.has_boundary() && boundary.tri_has_boundary[index] {
            for e in mesh.tri_real_edges(mesh.corner_tris[index]) {
                if e >= 0 && boundary.edge_is_boundary[e as usize] {
                    target_project_edge(tree, index, co, nearest, e as usize);
                }
            }
        }
    }
}

/// Find the nearest surface point (or vertex / target-projected point)
/// to `co`, tightening `nearest`.
pub fn shrinkwrap_find_nearest_surface(
    tree: &ShrinkwrapTreeData,
    nearest: &mut NearestHit,
    co: Vec3,
    shrink_type: i32,
) {
    let mesh = &tree.mesh;
    if shrink_type == MOD_SHRINKWRAP_NEAREST_VERTEX {
        for (i, &p) in mesh.positions.iter().enumerate() {
            let d = dist_sq(co, p);
            if d < nearest.dist_sq {
                nearest.index = i as i32;
                nearest.dist_sq = d;
                nearest.co = p;
            }
        }
        return;
    }
    if shrink_type == MOD_SHRINKWRAP_TARGET_PROJECT {
        for i in 0..mesh.corner_tris.len() {
            mesh_corner_tri_target_project(tree, i, co, nearest);
        }
        if nearest.index >= 0 {
            return;
        }
        // Fall through to plain nearest when the solve found nothing.
    }
    for (i, tri) in mesh.corner_tris.iter().enumerate() {
        let v = mesh.tri_verts(*tri);
        let hit = closest_on_tri(co, mesh.positions[v[0]], mesh.positions[v[1]], mesh.positions[v[2]]);
        let d = dist_sq(co, hit);
        if d < nearest.dist_sq {
            nearest.index = i as i32;
            nearest.dist_sq = d;
            nearest.co = hit;
            nearest.no = normalize(cross(
                sub(mesh.positions[v[1]], mesh.positions[v[0]]),
                sub(mesh.positions[v[2]], mesh.positions[v[0]]),
            ));
        }
    }
}

/// Smooth (interpolated) normal at a hit, or the face normal for
/// sharp/flat faces, falling back to the hit normal.
pub fn shrinkwrap_compute_smooth_normal(
    tree: &ShrinkwrapTreeData,
    transform: Option<&SpaceTransform>,
    corner_tri_idx: usize,
    hit_co: Vec3,
    hit_no: Vec3,
) -> Vec3 {
    let mesh = &tree.mesh;
    let tri = mesh.corner_tris[corner_tri_idx];
    let face_i = mesh.corner_tri_faces[corner_tri_idx];
    let smooth = mesh.sharp_faces.is_empty() || mesh.sharp_faces[face_i];
    if smooth {
        let v = mesh.tri_verts(tri);
        let no = if !mesh.corner_normals.is_empty() {
            [mesh.corner_normals[tri[0]], mesh.corner_normals[tri[1]], mesh.corner_normals[tri[2]]]
        } else {
            [mesh.vert_normals[v[0]], mesh.vert_normals[v[1]], mesh.vert_normals[v[2]]]
        };
        let tmp_co = match transform {
            Some(t) => t.apply(hit_co),
            None => hit_co,
        };
        let w = interp_weights_tri(mesh.positions[v[0]], mesh.positions[v[1]], mesh.positions[v[2]], tmp_co);
        let r = interp3(no[0], no[1], no[2], w);
        match transform {
            Some(t) => t.invert_normal(r),
            None => normalize(r),
        }
    } else if !mesh.face_normals.is_empty() {
        let r = mesh.face_normals[face_i];
        match transform {
            Some(t) => t.invert_normal(r),
            None => r,
        }
    } else {
        hit_no
    }
}

fn snap_with_side(
    point_co: Vec3,
    hit_co: Vec3,
    hit_no: Vec3,
    goal_dist: f32,
    mut force_sign: f32,
    force_snap: bool,
) -> Vec3 {
    let delta = sub(point_co, hit_co);
    let dist = len(delta);
    if dist < f32::EPSILON {
        if force_snap || goal_dist > 0.0 {
            madd(hit_co, hit_no, goal_dist * force_sign)
        } else {
            hit_co
        }
    } else {
        let dsign = dot(delta, hit_no).signum();
        if force_sign == 0.0 {
            force_sign = dsign;
        }
        if force_snap || dsign * dist * force_sign < goal_dist {
            let mut dir = scale(delta, dsign / dist);
            // Near the surface, blend toward the hit normal for stability.
            let dist_epsilon = (goal_dist.abs() + manhattan(hit_co)) * 1e-4;
            if dist < dist_epsilon {
                dir = lerp(hit_no, dir, dist / dist_epsilon);
            }
            madd(hit_co, dir, goal_dist * force_sign)
        } else {
            point_co
        }
    }
}

/// Offset a hit point according to the snap mode and keep-distance.
pub fn shrinkwrap_snap_point_to_surface(
    tree: &ShrinkwrapTreeData,
    transform: Option<&SpaceTransform>,
    mode: i32,
    hit_idx: usize,
    hit_co: Vec3,
    hit_no: Vec3,
    goal_dist: f32,
    point_co: Vec3,
) -> Vec3 {
    match mode {
        MOD_SHRINKWRAP_ON_SURFACE => {
            if goal_dist != 0.0 {
                snap_with_side(point_co, hit_co, hit_no, goal_dist, 0.0, true)
            } else {
                hit_co
            }
        }
        MOD_SHRINKWRAP_INSIDE => snap_with_side(point_co, hit_co, hit_no, goal_dist, -1.0, false),
        MOD_SHRINKWRAP_OUTSIDE => snap_with_side(point_co, hit_co, hit_no, goal_dist, 1.0, false),
        MOD_SHRINKWRAP_OUTSIDE_SURFACE => {
            if goal_dist != 0.0 {
                snap_with_side(point_co, hit_co, hit_no, goal_dist, 1.0, true)
            } else {
                hit_co
            }
        }
        MOD_SHRINKWRAP_ABOVE_SURFACE => {
            if goal_dist != 0.0 {
                let no = shrinkwrap_compute_smooth_normal(tree, transform, hit_idx, hit_co, hit_no);
                madd(hit_co, no, goal_dist)
            } else {
                hit_co
            }
        }
        _ => hit_co,
    }
}

/// Modifier parameters (DNA ShrinkwrapModifierData fields used here).
#[derive(Clone, Copy, Debug)]
pub struct ShrinkwrapParams {
    pub keep_dist: f32,
    pub shrink_type: i32,
    pub shrink_opts: u8,
    pub shrink_mode: i32,
    pub proj_limit: f32,
    pub proj_axis: u8,
    pub subsurf_levels: u8,
    pub invert_vgroup: bool,
}
impl Default for ShrinkwrapParams {
    fn default() -> Self {
        Self {
            keep_dist: 0.0,
            shrink_type: MOD_SHRINKWRAP_NEAREST_SURFACE,
            shrink_opts: MOD_SHRINKWRAP_PROJECT_ALLOW_POS_DIR,
            shrink_mode: MOD_SHRINKWRAP_ON_SURFACE,
            proj_limit: 0.0,
            proj_axis: MOD_SHRINKWRAP_PROJECT_OVER_NORMAL,
            subsurf_levels: 0,
            invert_vgroup: false,
        }
    }
}

/// Per-vertex deform weights: (group index, weight) pairs per vertex.
/// Missing data or group means full weight, matching the safe lookup.
pub type DeformWeights = Vec<Vec<(i32, f32)>>;

pub fn defvert_weight(dvert: Option<&DeformWeights>, i: usize, vgroup: i32, invert: bool) -> f32 {
    let Some(dvert) = dvert else { return 1.0 };
    if vgroup < 0 {
        return 1.0;
    }
    let w = dvert
        .get(i)
        .and_then(|pairs| pairs.iter().find(|(g, _)| *g == vgroup).map(|(_, w)| *w))
        .unwrap_or(0.0);
    if invert { 1.0 - w } else { w }
}

/// Everything one deform pass needs; positions are mutated in place.
pub struct ShrinkwrapCalcData<'a> {
    pub params: ShrinkwrapParams,
    /// Evaluated positions/normals of the deformed mesh (projection
    /// over normal reads these); falls back to the output positions.
    pub vert_positions: Option<&'a [Vec3]>,
    pub vert_normals: Option<&'a [Vec3]>,
    pub dvert: Option<&'a DeformWeights>,
    pub vgroup: i32,
    pub local_to_target: SpaceTransform,
    pub tree: &'a ShrinkwrapTreeData,
    pub aux_tree: Option<&'a ShrinkwrapTreeData>,
    pub local_to_aux: SpaceTransform,
}

fn calc_nearest_vertex(calc: &ShrinkwrapCalcData, positions: &mut [Vec3]) {
    for i in 0..positions.len() {
        let mut weight = defvert_weight(calc.dvert, i, calc.vgroup, calc.params.invert_vgroup);
        if weight == 0.0 {
            continue;
        }
        let src = calc.vert_positions.map(|p| p[i]).unwrap_or(positions[i]);
        let tmp = calc.local_to_target.apply(src);
        let mut nearest = NearestHit::default();
        shrinkwrap_find_nearest_surface(calc.tree, &mut nearest, tmp, MOD_SHRINKWRAP_NEAREST_VERTEX);
        if nearest.index >= 0 {
            // Scale the blend so the result keeps keep_dist from the hit.
            let dist_sq = dist_sq(tmp, nearest.co);
            if dist_sq > f32::EPSILON {
                let dist = dist_sq.sqrt();
                weight *= (dist - calc.params.keep_dist) / dist;
            }
            let back = calc.local_to_target.invert(nearest.co);
            positions[i] = lerp(positions[i], back, weight);
        }
    }
}

fn calc_nearest_surface_point(calc: &ShrinkwrapCalcData, positions: &mut [Vec3]) {
    // The previous hit seeds the next search bound (except for target
    // projection, where the extra constraints void the heuristic).
    let mut nearest = NearestHit::default();
    for i in 0..positions.len() {
        let weight = defvert_weight(calc.dvert, i, calc.vgroup, calc.params.invert_vgroup);
        if weight == 0.0 {
            continue;
        }
        let src = calc.vert_positions.map(|p| p[i]).unwrap_or(positions[i]);
        let tmp = calc.local_to_target.apply(src);
        if nearest.index != -1 {
            if calc.params.shrink_type == MOD_SHRINKWRAP_TARGET_PROJECT {
                nearest = NearestHit::default();
            } else {
                nearest.dist_sq = dist_sq(tmp, nearest.co);
            }
        } else {
            nearest.dist_sq = f32::MAX;
        }
        shrinkwrap_find_nearest_surface(calc.tree, &mut nearest, tmp, calc.params.shrink_type);
        if nearest.index >= 0 {
            let snapped = shrinkwrap_snap_point_to_surface(
                calc.tree,
                None,
                calc.params.shrink_mode,
                nearest.index as usize,
                nearest.co,
                nearest.no,
                calc.params.keep_dist,
                tmp,
            );
            let back = calc.local_to_target.invert(snapped);
            positions[i] = lerp(positions[i], back, weight);
        }
    }
}

fn calc_normal_projection(calc: &ShrinkwrapCalcData, positions: &mut [Vec3]) {
    let opts = calc.params.shrink_opts;
    if opts & (MOD_SHRINKWRAP_PROJECT_ALLOW_POS_DIR | MOD_SHRINKWRAP_PROJECT_ALLOW_NEG_DIR) == 0 {
        return;
    }
    let mut proj_axis = [0.0; 3];
    if calc.params.proj_axis == MOD_SHRINKWRAP_PROJECT_OVER_NORMAL {
        if calc.vert_positions.is_none() || calc.vert_normals.is_none() {
            return;
        }
    } else {
        if calc.params.proj_axis & MOD_SHRINKWRAP_PROJECT_OVER_X_AXIS != 0 {
            proj_axis[0] = 1.0;
        }
        if calc.params.proj_axis & MOD_SHRINKWRAP_PROJECT_OVER_Y_AXIS != 0 {
            proj_axis[1] = 1.0;
        }
        if calc.params.proj_axis & MOD_SHRINKWRAP_PROJECT_OVER_Z_AXIS != 0 {
            proj_axis[2] = 1.0;
        }
        proj_axis = normalize(proj_axis);
        if len_sq(proj_axis) < f32::EPSILON {
            return;
        }
    }
    let proj_limit_sq = calc.params.proj_limit * calc.params.proj_limit;
    let mut hit = RayHit::default();
    for i in 0..positions.len() {
        let weight = defvert_weight(calc.dvert, i, calc.vgroup, calc.params.invert_vgroup);
        if weight == 0.0 {
            continue;
        }
        let (tmp_co, tmp_no) =
            if calc.vert_positions.is_some()
                && calc.params.proj_axis == MOD_SHRINKWRAP_PROJECT_OVER_NORMAL
            {
                (calc.vert_positions.unwrap()[i], calc.vert_normals.unwrap()[i])
            } else {
                (positions[i], proj_axis)
            };
        hit.index = -1;
        hit.dist = f32::MAX;
        let mut is_aux = false;
        if opts & MOD_SHRINKWRAP_PROJECT_ALLOW_POS_DIR != 0 {
            if let Some(aux) = calc.aux_tree {
                if shrinkwrap_project_normal(0, tmp_co, tmp_no, Some(&calc.local_to_aux), aux, &mut hit) {
                    is_aux = true;
                }
            }
            if shrinkwrap_project_normal(
                opts,
                tmp_co,
                tmp_no,
                Some(&calc.local_to_target),
                calc.tree,
                &mut hit,
            ) {
                is_aux = false;
            }
        }
        if opts & MOD_SHRINKWRAP_PROJECT_ALLOW_NEG_DIR != 0 {
            let inv_no = scale(tmp_no, -1.0);
            let mut options = opts;
            if options & MOD_SHRINKWRAP_INVERT_CULL_TARGET != 0
                && options & MOD_SHRINKWRAP_CULL_TARGET_MASK != 0
            {
                options ^= MOD_SHRINKWRAP_CULL_TARGET_MASK;
            }
            if let Some(aux) = calc.aux_tree {
                if shrinkwrap_project_normal(0, tmp_co, inv_no, Some(&calc.local_to_aux), aux, &mut hit) {
                    is_aux = true;
                }
            }
            if shrinkwrap_project_normal(
                options,
                tmp_co,
                inv_no,
                Some(&calc.local_to_target),
                calc.tree,
                &mut hit,
            ) {
                is_aux = false;
            }
        }
        if proj_limit_sq != 0.0
            && hit.index != -1
            && dist_sq(hit.co, positions[i]) > proj_limit_sq
        {
            hit.index = -1;
        }
        if hit.index != -1 {
            let (tree, transform) = if is_aux {
                (calc.aux_tree.unwrap(), &calc.local_to_aux)
            } else {
                (calc.tree, &calc.local_to_target)
            };
            let snapped = shrinkwrap_snap_point_to_surface(
                tree,
                Some(transform),
                calc.params.shrink_mode,
                hit.index as usize,
                hit.co,
                hit.no,
                calc.params.keep_dist,
                tmp_co,
            );
            positions[i] = lerp(positions[i], snapped, weight);
        }
    }
}

/// Subdivided positions for projection-over-normal. Without OpenSubdiv
/// in this self-contained file the input positions are returned; the
/// caller-visible effect is projection from the coarse surface.
pub fn shrinkwrap_calc_subdivided_positions(positions: &[Vec3], _level: u8) -> Vec<Vec3> {
    positions.to_vec()
}

/// Main deform entry: dispatch on shrink type.
pub fn shrinkwrap_modifier_deform(calc: &ShrinkwrapCalcData, positions: &mut [Vec3]) {
    match calc.params.shrink_type {
        MOD_SHRINKWRAP_NEAREST_SURFACE | MOD_SHRINKWRAP_TARGET_PROJECT => {
            calc_nearest_surface_point(calc, positions)
        }
        MOD_SHRINKWRAP_PROJECT => calc_normal_projection(calc, positions),
        MOD_SHRINKWRAP_NEAREST_VERTEX => calc_nearest_vertex(calc, positions),
        _ => {}
    }
}

/// Convenience wrapper building calc data from plain arguments
/// (the params-deform path used by grease-pencil style callers).
#[allow(clippy::too_many_arguments)]
pub fn shrinkwrap_params_deform(
    params: ShrinkwrapParams,
    tree: &ShrinkwrapTreeData,
    aux_tree: Option<&ShrinkwrapTreeData>,
    local_to_target: SpaceTransform,
    local_to_aux: SpaceTransform,
    vert_positions: Option<&[Vec3]>,
    vert_normals: Option<&[Vec3]>,
    dvert: Option<&DeformWeights>,
    vgroup: i32,
    positions: &mut [Vec3],
) {
    let calc = ShrinkwrapCalcData {
        params,
        vert_positions,
        vert_normals,
        dvert,
        vgroup,
        local_to_target,
        tree,
        aux_tree,
        local_to_aux,
    };
    shrinkwrap_modifier_deform(&calc, positions);
}

/// Snap a whole mesh onto the nearest surface of a target.
pub fn shrinkwrap_mesh_nearest_surface_deform(
    positions: &mut [Vec3],
    target: Mesh,
    local_to_target: SpaceTransform,
) {
    let params = ShrinkwrapParams {
        shrink_type: MOD_SHRINKWRAP_NEAREST_SURFACE,
        shrink_mode: MOD_SHRINKWRAP_ON_SURFACE,
        keep_dist: 0.0,
        ..Default::default()
    };
    if let Some(tree) = shrinkwrap_init_tree(target, params.shrink_type, params.shrink_mode, false) {
        shrinkwrap_params_deform(
            params,
            &tree,
            None,
            local_to_target,
            SpaceTransform::default(),
            None,
            None,
            None,
            -1,
            positions,
        );
    }
}

/// Re-project remeshed vertices along their normals, both directions,
/// with the experimentally chosen voxel-size projection limit.
pub fn shrinkwrap_remesh_target_project(
    positions: &mut [Vec3],
    vert_normals: &[Vec3],
    target: Mesh,
    remesh_voxel_size: f32,
) {
    let params = ShrinkwrapParams {
        shrink_type: MOD_SHRINKWRAP_PROJECT,
        shrink_mode: MOD_SHRINKWRAP_ON_SURFACE,
        shrink_opts: MOD_SHRINKWRAP_PROJECT_ALLOW_NEG_DIR
            | MOD_SHRINKWRAP_PROJECT_ALLOW_POS_DIR,
        keep_dist: 0.0,
        proj_limit: remesh_voxel_size * 5.0,
        ..Default::default()
    };
    if let Some(tree) = shrinkwrap_init_tree(target, params.shrink_type, params.shrink_mode, false) {
        let src = positions.to_vec();
        shrinkwrap_params_deform(
            params,
            &tree,
            None,
            SpaceTransform::default(),
            SpaceTransform::default(),
            Some(&src),
            Some(vert_normals),
            None,
            -1,
            positions,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_mesh() -> Mesh {
        Mesh::new(
            vec![[-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], [1.0, 1.0, 0.0], [-1.0, 1.0, 0.0]],
            vec![vec![0, 1, 2, 3]],
        )
    }
    fn tree_for(ty: i32) -> ShrinkwrapTreeData {
        shrinkwrap_init_tree(quad_mesh(), ty, MOD_SHRINKWRAP_ON_SURFACE, false).unwrap()
    }

    #[test]
    fn needs_normals_rules() {
        assert!(shrinkwrap_needs_normals(MOD_SHRINKWRAP_TARGET_PROJECT, 0));
        assert!(shrinkwrap_needs_normals(
            MOD_SHRINKWRAP_NEAREST_SURFACE,
            MOD_SHRINKWRAP_ABOVE_SURFACE
        ));
        assert!(!shrinkwrap_needs_normals(
            MOD_SHRINKWRAP_NEAREST_VERTEX,
            MOD_SHRINKWRAP_ABOVE_SURFACE
        ));
        assert!(!shrinkwrap_needs_normals(MOD_SHRINKWRAP_PROJECT, 0));
    }

    #[test]
    fn nearest_surface_snaps_to_plane() {
        let tree = tree_for(MOD_SHRINKWRAP_NEAREST_SURFACE);
        let mut pos = vec![[0.25, -0.5, 2.0]];
        shrinkwrap_params_deform(
            ShrinkwrapParams::default(),
            &tree,
            None,
            SpaceTransform::default(),
            SpaceTransform::default(),
            None,
            None,
            None,
            -1,
            &mut pos,
        );
        assert!((pos[0][2]).abs() < 1e-6);
        assert!((pos[0][0] - 0.25).abs() < 1e-6);
    }

    #[test]
    fn nearest_vertex_with_keep_dist() {
        let tree = tree_for(MOD_SHRINKWRAP_NEAREST_VERTEX);
        let params = ShrinkwrapParams {
            shrink_type: MOD_SHRINKWRAP_NEAREST_VERTEX,
            keep_dist: 1.0,
            ..Default::default()
        };
        let mut pos = vec![[1.0, 1.0, 3.0]];
        shrinkwrap_params_deform(
            params,
            &tree,
            None,
            SpaceTransform::default(),
            SpaceTransform::default(),
            None,
            None,
            None,
            -1,
            &mut pos,
        );
        // Distance 3 to the corner, keep 1: move 2/3 of the way.
        assert!((pos[0][2] - 1.0).abs() < 1e-5);
    }

    #[test]
    fn project_over_z_axis_both_directions() {
        let tree = tree_for(MOD_SHRINKWRAP_PROJECT);
        let params = ShrinkwrapParams {
            shrink_type: MOD_SHRINKWRAP_PROJECT,
            proj_axis: MOD_SHRINKWRAP_PROJECT_OVER_Z_AXIS,
            shrink_opts: MOD_SHRINKWRAP_PROJECT_ALLOW_NEG_DIR,
            ..Default::default()
        };
        let mut pos = vec![[0.0, 0.0, 5.0], [0.0, 0.0, -5.0]];
        shrinkwrap_params_deform(
            params,
            &tree,
            None,
            SpaceTransform::default(),
            SpaceTransform::default(),
            None,
            None,
            None,
            -1,
            &mut pos,
        );
        assert!(pos[0][2].abs() < 1e-6);
        assert!((pos[1][2] + 5.0).abs() < 1e-6, "no hit in -z from below");
    }

    #[test]
    fn boundary_data_for_open_quad() {
        let mut mesh = quad_mesh();
        mesh.ensure_derived();
        let boundary = build_boundary_data(&mesh);
        assert!(boundary.has_boundary());
        assert_eq!(boundary.boundary_verts.len(), 4);
        assert!(boundary.edge_is_boundary.iter().all(|&b| b));
        assert!(boundary.tri_has_boundary.iter().all(|&b| b));
    }

    #[test]
    fn target_project_on_flat_quad() {
        let tree = tree_for(MOD_SHRINKWRAP_TARGET_PROJECT);
        let params = ShrinkwrapParams {
            shrink_type: MOD_SHRINKWRAP_TARGET_PROJECT,
            ..Default::default()
        };
        let mut pos = vec![[0.1, 0.2, 1.5]];
        shrinkwrap_params_deform(
            params,
            &tree,
            None,
            SpaceTransform::default(),
            SpaceTransform::default(),
            None,
            None,
            None,
            -1,
            &mut pos,
        );
        assert!(pos[0][2].abs() < 1e-4, "got {:?}", pos[0]);
    }

    #[test]
    fn snap_modes_inside_outside() {
        let tree = tree_for(MOD_SHRINKWRAP_NEAREST_SURFACE);
        // Point above surface, OUTSIDE with goal 0.5: already outside
        // farther than goal, unchanged.
        let r = shrinkwrap_snap_point_to_surface(
            &tree,
            None,
            MOD_SHRINKWRAP_OUTSIDE,
            0,
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            0.5,
            [0.0, 0.0, 2.0],
        );
        assert_eq!(r, [0.0, 0.0, 2.0]);
        // INSIDE pushes it below by the goal distance.
        let r = shrinkwrap_snap_point_to_surface(
            &tree,
            None,
            MOD_SHRINKWRAP_INSIDE,
            0,
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            0.5,
            [0.0, 0.0, 2.0],
        );
        assert!((r[2] + 0.5).abs() < 1e-6);
    }

    #[test]
    fn weight_lookup_and_invert() {
        let dvert: DeformWeights = vec![vec![(2, 0.25)], vec![]];
        assert_eq!(defvert_weight(Some(&dvert), 0, 2, false), 0.25);
        assert_eq!(defvert_weight(Some(&dvert), 0, 2, true), 0.75);
        assert_eq!(defvert_weight(Some(&dvert), 1, 2, false), 0.0);
        assert_eq!(defvert_weight(None, 0, 2, false), 1.0);
        assert_eq!(defvert_weight(Some(&dvert), 0, -1, false), 1.0);
    }

    #[test]
    fn closest_on_tri_regions() {
        let a = [0.0, 0.0, 0.0];
        let b = [1.0, 0.0, 0.0];
        let c = [0.0, 1.0, 0.0];
        assert_eq!(closest_on_tri([-1.0, -1.0, 1.0], a, b, c), a);
        let p = closest_on_tri([0.25, 0.25, 2.0], a, b, c);
        assert!((p[2]).abs() < 1e-6 && (p[0] - 0.25).abs() < 1e-6);
    }
}
