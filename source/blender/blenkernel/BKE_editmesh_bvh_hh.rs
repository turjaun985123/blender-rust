//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_editmesh_bvh.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! BVH over edit-mesh faces for ray casting, closest vert/face queries
/// and overlap tests (snapping, knife, shrinkwrap).
/// Omission: the real `BVHTree` acceleration structure — queries are
/// brute force over loop triangles with identical results.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_editmesh_bvh.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 94;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];
pub fn vsub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn vadd(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn vscale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn vcross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn vdot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn vlen(a: Vec3) -> f32 { vdot(a, a).sqrt() }
pub fn vnorm(a: Vec3) -> Vec3 { let l = vlen(a); if l == 0.0 { a } else { vscale(a, 1.0/l) } }

/// Minimal BMesh-like edit mesh: verts, edges, polygon faces.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BMesh {
    pub verts: Vec<Vec3>,
    pub vert_selected: Vec<bool>,
    pub edges: Vec<[u32; 2]>,
    pub faces: Vec<Vec<u32>>,
    pub face_selected: Vec<bool>,
}
impl BMesh {
    pub fn new(verts: Vec<Vec3>, faces: Vec<Vec<u32>>) -> Self {
        let vert_selected = vec![false; verts.len()];
        let face_selected = vec![false; faces.len()];
        let mut edges: Vec<[u32; 2]> = Vec::new();
        for face in &faces {
            for i in 0..face.len() {
                let e = [face[i], face[(i + 1) % face.len()]];
                let key = if e[0] < e[1] { e } else { [e[1], e[0]] };
                if !edges.contains(&key) { edges.push(key); }
            }
        }
        Self { verts, vert_selected, edges, faces, face_selected }
    }
    pub fn face_normal(&self, face: usize) -> Vec3 {
        let f = &self.faces[face];
        if f.len() < 3 { return [0.0, 0.0, 1.0]; }
        // Newell's method, robust for n-gons.
        let mut n = [0.0; 3];
        for i in 0..f.len() {
            let a = self.verts[f[i] as usize];
            let b = self.verts[f[(i + 1) % f.len()] as usize];
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        vnorm(n)
    }
    pub fn face_center(&self, face: usize) -> Vec3 {
        let f = &self.faces[face];
        if f.is_empty() { return [0.0; 3]; }
        let sum = f.iter().fold([0.0; 3], |acc, v| vadd(acc, self.verts[*v as usize]));
        vscale(sum, 1.0 / f.len() as f32)
    }
    pub fn vert_normals(&self) -> Vec<Vec3> {
        let mut normals = vec![[0.0; 3]; self.verts.len()];
        for face in 0..self.faces.len() {
            let n = self.face_normal(face);
            for v in &self.faces[face] {
                normals[*v as usize] = vadd(normals[*v as usize], n);
            }
        }
        normals.iter().map(|n| vnorm(*n)).collect()
    }
    /// Loop triangles (fan tessellation) with owning face index.
    pub fn looptris(&self) -> Vec<([u32; 3], usize)> {
        let mut out = Vec::new();
        for (face_index, face) in self.faces.iter().enumerate() {
            for i in 1..face.len().saturating_sub(1) {
                out.push(([face[0], face[i], face[i + 1]], face_index));
            }
        }
        out
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RayHit {
    pub face: usize,
    pub distance: f32,
    pub position: Vec3,
    pub normal: Vec3,
    pub barycentric: [f32; 3],
}
#[derive(Clone, Debug)]
pub struct BmBvhTree {
    pub mesh: BMesh,
    pub looptris: Vec<([u32; 3], usize)>,
    pub bounds_min: Vec3,
    pub bounds_max: Vec3,
}
impl BmBvhTree {
    pub fn new(mesh: BMesh) -> Self {
        let looptris = mesh.looptris();
        let (mut lo, mut hi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
        for v in &mesh.verts { for i in 0..3 {
            lo[i] = lo[i].min(v[i]); hi[i] = hi[i].max(v[i]);
        } }
        if mesh.verts.is_empty() { lo = [0.0; 3]; hi = [0.0; 3]; }
        Self { mesh, looptris, bounds_min: lo, bounds_max: hi }
    }
    /// Möller–Trumbore ray cast; nearest hit within `max_distance`.
    pub fn ray_cast(&self, origin: Vec3, direction: Vec3, max_distance: f32)
        -> Option<RayHit> {
        self.ray_cast_filter(origin, direction, max_distance, |_| true)
    }
    pub fn ray_cast_filter(&self, origin: Vec3, direction: Vec3, max_distance: f32,
                           filter: impl Fn(usize) -> bool) -> Option<RayHit> {
        let dir = vnorm(direction);
        let mut best: Option<RayHit> = None;
        for (tri, face) in &self.looptris {
            if !filter(*face) { continue; }
            let [a, b, c] = [self.mesh.verts[tri[0] as usize],
                             self.mesh.verts[tri[1] as usize],
                             self.mesh.verts[tri[2] as usize]];
            let e1 = vsub(b, a);
            let e2 = vsub(c, a);
            let p = vcross(dir, e2);
            let det = vdot(e1, p);
            if det.abs() < f32::EPSILON { continue; }
            let inv_det = 1.0 / det;
            let tvec = vsub(origin, a);
            let u = vdot(tvec, p) * inv_det;
            if !(0.0..=1.0).contains(&u) { continue; }
            let q = vcross(tvec, e1);
            let v = vdot(dir, q) * inv_det;
            if v < 0.0 || u + v > 1.0 { continue; }
            let distance = vdot(e2, q) * inv_det;
            if distance < 0.0 || distance > max_distance { continue; }
            if best.as_ref().map_or(true, |hit| distance < hit.distance) {
                best = Some(RayHit {
                    face: *face,
                    distance,
                    position: vadd(origin, vscale(dir, distance)),
                    normal: self.mesh.face_normal(*face),
                    barycentric: [1.0 - u - v, u, v],
                });
            }
        }
        best
    }
    pub fn find_vert_closest(&self, point: Vec3) -> Option<(usize, f32)> {
        self.mesh.verts.iter().enumerate()
            .map(|(i, v)| (i, vlen(vsub(*v, point))))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }
    pub fn find_face_closest(&self, point: Vec3) -> Option<(usize, Vec3, f32)> {
        let mut best: Option<(usize, Vec3, f32)> = None;
        for (tri, face) in &self.looptris {
            let closest = closest_point_triangle(point,
                [self.mesh.verts[tri[0] as usize],
                 self.mesh.verts[tri[1] as usize],
                 self.mesh.verts[tri[2] as usize]]);
            let distance = vlen(vsub(point, closest));
            if best.as_ref().map_or(true, |b| distance < b.2) {
                best = Some((*face, closest, distance));
            }
        }
        best
    }
    /// Face pairs whose bounds overlap the other tree's faces
    /// (`BKE_bmbvh_overlap`, AABB-level).
    pub fn overlap(&self, other: &BmBvhTree) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for a in 0..self.mesh.faces.len() {
            let (alo, ahi) = face_bounds(&self.mesh, a);
            for b in 0..other.mesh.faces.len() {
                let (blo, bhi) = face_bounds(&other.mesh, b);
                if (0..3).all(|i| alo[i] <= bhi[i] && blo[i] <= ahi[i]) {
                    out.push((a, b));
                }
            }
        }
        out
    }
    pub fn overlap_self(&self) -> Vec<(usize, usize)> {
        self.overlap(self).into_iter().filter(|(a, b)| a < b).collect()
    }
}
fn face_bounds(mesh: &BMesh, face: usize) -> (Vec3, Vec3) {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for v in &mesh.faces[face] {
        let p = mesh.verts[*v as usize];
        for i in 0..3 { lo[i] = lo[i].min(p[i]); hi[i] = hi[i].max(p[i]); }
    }
    (lo, hi)
}
pub fn closest_point_triangle(p: Vec3, tri: [Vec3; 3]) -> Vec3 {
    let [a, b, c] = tri;
    let ab = vsub(b, a); let ac = vsub(c, a); let ap = vsub(p, a);
    let (d1, d2) = (vdot(ab, ap), vdot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 { return a; }
    let bp = vsub(p, b);
    let (d3, d4) = (vdot(ab, bp), vdot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 { return b; }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return vadd(a, vscale(ab, d1 / (d1 - d3)));
    }
    let cp = vsub(p, c);
    let (d5, d6) = (vdot(ab, cp), vdot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 { return c; }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return vadd(a, vscale(ac, d2 / (d2 - d6)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return vadd(b, vscale(vsub(c, b), w));
    }
    let denom = 1.0 / (va + vb + vc);
    vadd(a, vadd(vscale(ab, vb * denom), vscale(ac, vc * denom)))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad() -> BMesh {
        BMesh::new(vec![[-1.0,-1.0,0.0],[1.0,-1.0,0.0],[1.0,1.0,0.0],[-1.0,1.0,0.0]],
                   vec![vec![0,1,2,3]])
    }
    #[test]
    fn queries() {
        let tree = BmBvhTree::new(quad());
        let hit = tree.ray_cast([0.0, 0.0, 5.0], [0.0, 0.0, -1.0], 100.0).unwrap();
        assert_eq!(hit.face, 0);
        assert!((hit.distance - 5.0).abs() < 1e-6);
        assert!(tree.ray_cast([5.0, 5.0, 5.0], [0.0, 0.0, -1.0], 100.0).is_none());
        assert_eq!(tree.find_vert_closest([1.1, 1.0, 0.0]).unwrap().0, 2);
        let (face, _, dist) = tree.find_face_closest([0.0, 0.0, 3.0]).unwrap();
        assert_eq!(face, 0);
        assert!((dist - 3.0).abs() < 1e-6);
    }
}
