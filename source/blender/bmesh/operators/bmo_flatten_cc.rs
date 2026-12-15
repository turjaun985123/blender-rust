//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_flatten.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Flatten vertices onto a plane per connected group: face groups first
//! (edges of grouped faces are consumed), then remaining edge-only groups.
//! Plane normal by `method`: best-fit (point-cloud covariance smallest
//! eigenvector), average area-weighted face normal, or view direction;
//! centre is the vertex centroid (best-fit centre for best-fit). Verts move
//! by `factor` towards their projection, honouring axis locks. Normal
//! method with no faces falls back to best-fit.
//! Omissions: operator slot plumbing; group calculation reproduced via
//! union-find over shared edges (faces) / shared verts (edges).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_flatten.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 166;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, HashSet};
pub type Vec3 = [f32; 3];
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }
fn normalize(a: Vec3) -> Vec3 {
    let l = length(a);
    if l > 0.0 { scale(a, 1.0 / l) } else { [0.0; 3] }
}

#[derive(Clone, Debug)]
pub struct Face { pub verts: Vec<usize>, pub alive: bool }
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vec3>,
    pub edges: Vec<[usize; 2]>,
    pub faces: Vec<Face>,
}
impl Mesh {
    pub fn face_normal(&self, face: &Face) -> Vec3 {
        let mut n = [0.0f32; 3];
        for i in 0..face.verts.len() {
            let a = self.verts[face.verts[i]];
            let b = self.verts[face.verts[(i + 1) % face.verts.len()]];
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        normalize(n)
    }
    pub fn face_area(&self, face: &Face) -> f32 {
        // Fan triangulation area sum.
        if face.verts.len() < 3 { return 0.0; }
        let origin = self.verts[face.verts[0]];
        (1..face.verts.len() - 1).map(|i| {
            0.5 * length(cross(sub(self.verts[face.verts[i]], origin),
                               sub(self.verts[face.verts[i + 1]], origin)))
        }).sum()
    }
}

/// Upstream `FlattenMethod` (`method` slot).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlattenMethod { BestFit, Normal, View }
impl FlattenMethod {
    pub fn from_slot(v: i32) -> Self {
        match v { 1 => Self::Normal, 2 => Self::View, _ => Self::BestFit }
    }
}

fn compute_centroid(mesh: &Mesh, verts: &[usize]) -> Vec3 {
    let mut c = [0.0f32; 3];
    for &v in verts { c = add(c, mesh.verts[v]); }
    if verts.is_empty() { c } else { scale(c, 1.0 / verts.len() as f32) }
}

fn compute_average_face_normal(mesh: &Mesh, faces: &[usize]) -> Vec3 {
    let mut n = [0.0f32; 3];
    for &fi in faces {
        let f = &mesh.faces[fi];
        n = add(n, scale(mesh.face_normal(f), mesh.face_area(f)));
    }
    let unit = normalize(n);
    if unit == [0.0; 3] { [0.0, 0.0, 1.0] } else { unit }
}

/// Best-fit plane normal + centre from a point cloud: smallest-eigenvalue
/// eigenvector of the covariance matrix (Jacobi iteration), as
/// `BM_verts_calc_normal_from_cloud_ex` computes.
fn normal_from_cloud(mesh: &Mesh, verts: &[usize]) -> (Vec3, Vec3) {
    let center = compute_centroid(mesh, verts);
    let mut cov = [[0.0f32; 3]; 3];
    for &v in verts {
        let d = sub(mesh.verts[v], center);
        for i in 0..3 {
            for j in 0..3 { cov[i][j] += d[i] * d[j]; }
        }
    }
    // Jacobi eigenvalue iteration for symmetric 3x3.
    let mut a = cov;
    let mut vecs = [[1.0f32, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..64 {
        // Largest off-diagonal.
        let (mut p, mut q, mut max_off) = (0usize, 1usize, 0.0f32);
        for (i, j) in [(0, 1), (0, 2), (1, 2)] {
            if a[i][j].abs() > max_off { max_off = a[i][j].abs(); p = i; q = j; }
        }
        if max_off < 1e-12 { break; }
        // Jacobi rotation angle chosen to zero a[p][q]:
        // tan(2t) = 2a_pq / (a_pp - a_qq).
        let phi = 0.5 * (2.0 * a[p][q]).atan2(a[p][p] - a[q][q]);
        let (s, c) = phi.sin_cos();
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
            let vkp = vecs[k][p];
            let vkq = vecs[k][q];
            vecs[k][p] = c * vkp - s * vkq;
            vecs[k][q] = s * vkp + c * vkq;
        }
    }
    let mut smallest = 0;
    for i in 1..3 {
        if a[i][i] < a[smallest][smallest] { smallest = i; }
    }
    let normal = normalize([vecs[0][smallest], vecs[1][smallest], vecs[2][smallest]]);
    (if normal == [0.0; 3] { [0.0, 0.0, 1.0] } else { normal }, center)
}

struct UnionFind { parent: Vec<usize> }
impl UnionFind {
    fn new(n: usize) -> Self { Self { parent: (0..n).collect() } }
    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }
    fn union(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra != rb { self.parent[ra] = rb; }
    }
    fn groups(&mut self, items: &[usize]) -> Vec<Vec<usize>> {
        let mut map: HashMap<usize, Vec<usize>> = HashMap::new();
        for &item in items {
            let root = self.find(item);
            map.entry(root).or_default().push(item);
        }
        map.into_values().collect()
    }
}

/// Slots: `geom` (faces+edges), `factor`, `method`, `lock_x/y/z`,
/// `view_normal`.
#[derive(Clone, Debug)]
pub struct FlattenParams {
    pub faces: Vec<usize>,
    pub edges: Vec<usize>,
    pub factor: f32,
    pub method: FlattenMethod,
    pub lock: [bool; 3],
    pub view_normal: Vec3,
}

/// `bmo_flatten_exec`.
pub fn flatten_exec(mesh: &mut Mesh, params: &FlattenParams) {
    let flatten_group = |mesh: &mut Mesh, verts: &[usize], faces: &[usize]| {
        if verts.is_empty() { return; }
        let mut method = params.method;
        if method == FlattenMethod::Normal && faces.is_empty() {
            method = FlattenMethod::BestFit;
        }
        let (normal, center) = match method {
            FlattenMethod::BestFit => normal_from_cloud(mesh, verts),
            FlattenMethod::Normal => (
                compute_average_face_normal(mesh, faces),
                compute_centroid(mesh, verts),
            ),
            FlattenMethod::View => (
                normalize(params.view_normal),
                compute_centroid(mesh, verts),
            ),
        };
        if normal == [0.0; 3] { return; }
        for &v in verts {
            let co = mesh.verts[v];
            let mut projected = sub(co, scale(normal, dot(sub(co, center), normal)));
            for k in 0..3 {
                if params.lock[k] { projected[k] = co[k]; }
            }
            mesh.verts[v] = add(co, scale(sub(projected, co), params.factor));
        }
    };

    // Face groups: connected through shared edges.
    let live_faces: Vec<usize> = params.faces.iter().copied()
        .filter(|&f| f < mesh.faces.len() && mesh.faces[f].alive).collect();
    let mut uf = UnionFind::new(mesh.faces.len().max(1));
    let mut edge_owner: HashMap<(usize, usize), usize> = HashMap::new();
    for &fi in &live_faces {
        let ring = &mesh.faces[fi].verts;
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            let key = (a.min(b), a.max(b));
            match edge_owner.get(&key) {
                Some(&other) => uf.union(fi, other),
                None => { edge_owner.insert(key, fi); }
            }
        }
    }
    let mut consumed_edges: HashSet<(usize, usize)> = HashSet::new();
    for group in uf.groups(&live_faces) {
        let mut verts: Vec<usize> = Vec::new();
        let mut seen: HashSet<usize> = HashSet::new();
        for &fi in &group {
            let ring = mesh.faces[fi].verts.clone();
            for i in 0..ring.len() {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                consumed_edges.insert((a.min(b), a.max(b)));
                if seen.insert(a) { verts.push(a); }
            }
        }
        flatten_group(mesh, &verts, &group);
    }

    // Edge groups: input edges not part of any grouped face, connected
    // through shared verts.
    let live_edges: Vec<usize> = params.edges.iter().copied()
        .filter(|&e| e < mesh.edges.len())
        .filter(|&e| {
            let [a, b] = mesh.edges[e];
            !consumed_edges.contains(&(a.min(b), a.max(b)))
        })
        .collect();
    let mut uf = UnionFind::new(mesh.edges.len().max(1));
    let mut vert_owner: HashMap<usize, usize> = HashMap::new();
    for &ei in &live_edges {
        for v in mesh.edges[ei] {
            match vert_owner.get(&v) {
                Some(&other) => uf.union(ei, other),
                None => { vert_owner.insert(v, ei); }
            }
        }
    }
    for group in uf.groups(&live_edges) {
        let mut verts: Vec<usize> = Vec::new();
        let mut seen: HashSet<usize> = HashSet::new();
        for &ei in &group {
            for v in mesh.edges[ei] {
                if seen.insert(v) { verts.push(v); }
            }
        }
        flatten_group(mesh, &verts, &[]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bent_quad() -> Mesh {
        Mesh {
            verts: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.4], [0.0, 1.0, 0.0]],
            edges: vec![[0, 1], [1, 2], [2, 3], [3, 0]],
            faces: vec![Face { verts: vec![0, 1, 2, 3], alive: true }],
        }
    }
    fn params(method: FlattenMethod) -> FlattenParams {
        FlattenParams { faces: vec![0], edges: vec![], factor: 1.0,
            method, lock: [false; 3], view_normal: [0.0, 0.0, 1.0] }
    }
    #[test]
    fn view_method_flattens_to_z_plane() {
        let mut mesh = bent_quad();
        flatten_exec(&mut mesh, &params(FlattenMethod::View));
        let z = mesh.verts[0][2];
        assert!(mesh.verts.iter().all(|v| (v[2] - z).abs() < 1e-6));
    }
    #[test]
    fn best_fit_makes_coplanar_and_lock_holds() {
        let mut mesh = bent_quad();
        let mut p = params(FlattenMethod::BestFit);
        p.lock[2] = true;
        let orig_z: Vec<f32> = mesh.verts.iter().map(|v| v[2]).collect();
        flatten_exec(&mut mesh, &p);
        assert_eq!(mesh.verts.iter().map(|v| v[2]).collect::<Vec<_>>(), orig_z);

        let mut mesh = bent_quad();
        flatten_exec(&mut mesh, &params(FlattenMethod::Normal));
        let n = normalize(cross(sub(mesh.verts[1], mesh.verts[0]),
                                 sub(mesh.verts[3], mesh.verts[0])));
        assert!(dot(sub(mesh.verts[2], mesh.verts[0]), n).abs() < 1e-4);
    }
    #[test]
    fn edge_only_group_uses_best_fit_fallback() {
        let mut mesh = bent_quad();
        mesh.faces.clear();
        flatten_exec(&mut mesh, &FlattenParams {
            faces: vec![], edges: vec![0, 1, 2, 3], factor: 1.0,
            method: FlattenMethod::Normal, lock: [false; 3],
            view_normal: [0.0, 0.0, 1.0],
        });
        let n = normalize(cross(sub(mesh.verts[1], mesh.verts[0]),
                                 sub(mesh.verts[3], mesh.verts[0])));
        assert!(dot(sub(mesh.verts[2], mesh.verts[0]), n).abs() < 1e-3);
    }
}
