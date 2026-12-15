//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_bvh.hh` (commit 7d892b4e).
//! BVH tree over mesh tris/points/edges for ray and closest queries.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_bvh.hh";
pub const ORIGINAL_LINES: u32 = 179;
pub const STATUS: &str = "written-partial: Embree backend replaced by brute-force queries over owned geometry; index mapping and query semantics preserved";

/// Ray; direction need not be normalized.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    pub origin: [f32; 3],
    pub direction: [f32; 3],
    /// Scale factor for the direction (ray length if normalized).
    pub dist_max: f32,
}
impl Default for Ray {
    fn default() -> Self { Self { origin: [0.0; 3], direction: [0.0; 3], dist_max: f32::MAX } }
}
impl Ray {
    pub fn new(origin: [f32; 3], direction: [f32; 3]) -> Self {
        Self { origin, direction, dist_max: f32::MAX }
    }
    pub fn with_radius(origin: [f32; 3], direction: [f32; 3], radius: f32) -> Self {
        Self { origin, direction, dist_max: radius }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RayHit {
    /// Geometric normal, not normalized.
    pub normal: [f32; 3],
    /// Triangle barycentric coordinates of the hit.
    pub bary_coord: [f32; 3],
    /// Index of the hit element (triangle).
    pub index: i32,
    pub distance: f32,
}
impl RayHit {
    pub fn position(&self, ray: &Ray) -> [f32; 3] {
        [0, 1, 2].map(|i| ray.origin[i] + ray.direction[i] * self.distance)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClosestPointResult {
    pub position: [f32; 3],
    /// Barycentric coordinates; only used for triangle trees.
    pub bary_coord: [f32; 3],
    pub index: u32,
    /// Currently unused upstream.
    pub geom_id: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ElemType { #[default] Tris, Points, Edges }
/// Mesh stand-in for tree construction.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub vert_positions: Vec<[f32; 3]>,
    pub corner_verts: Vec<i32>,
    pub corner_tris: Vec<[i32; 3]>,
}
/// BVH tree (brute-force fallback; Embree upstream when available).
#[derive(Clone, Debug, Default)]
pub struct Tree {
    pub elem_type: ElemType,
    positions: Vec<[f32; 3]>,
    edges: Vec<[i32; 2]>,
    tris: Vec<[i32; 3]>,
    /// Maps primitives to elements; empty when every element is present.
    index_map: Vec<i32>,
}
impl Tree {
    fn element(&self, prim_id: usize) -> i32 {
        if self.index_map.is_empty() { prim_id as i32 } else { self.index_map[prim_id] }
    }
    /// Tree from a subset of mesh faces. `mask` holds corner-tri
    /// indices; `map_global_indices` returns full-mesh indices.
    pub fn from_tris(mesh: &Mesh, mask: &[i32], map_global_indices: bool) -> Self {
        let tris: Vec<[i32; 3]> = mask.iter()
            .map(|&t| mesh.corner_tris[t as usize]
                .map(|c| mesh.corner_verts[c as usize]))
            .collect();
        Self {
            elem_type: ElemType::Tris,
            positions: mesh.vert_positions.clone(),
            tris,
            index_map: if map_global_indices { mask.to_vec() } else { Vec::new() },
            ..Default::default()
        }
    }
    pub fn from_single_mesh(mesh: &Mesh) -> Self {
        let mask: Vec<i32> = (0..mesh.corner_tris.len() as i32).collect();
        Self::from_tris(mesh, &mask, false)
    }
    /// Tree from a subset of points; results reference full-array indices.
    pub fn from_points(positions: &[[f32; 3]], mask: &[i32]) -> Self {
        Self {
            elem_type: ElemType::Points,
            positions: mask.iter().map(|&i| positions[i as usize]).collect(),
            index_map: mask.to_vec(),
            ..Default::default()
        }
    }
    /// Tree from a subset of edges; results reference full-array indices.
    pub fn from_edges(positions: &[[f32; 3]], edges: &[[i32; 2]], mask: &[i32]) -> Self {
        Self {
            elem_type: ElemType::Edges,
            positions: positions.to_vec(),
            edges: mask.iter().map(|&i| edges[i as usize]).collect(),
            index_map: mask.to_vec(),
            ..Default::default()
        }
    }
    fn tri_verts(&self, tri: usize) -> [[f32; 3]; 3] {
        self.tris[tri].map(|v| self.positions[v as usize])
    }
    /// Intersect a single ray. Only supported for `ElemType::Tris`.
    pub fn ray_intersect(&self, ray: &Ray) -> Option<RayHit> {
        let mut best: Option<RayHit> = None;
        self.ray_intersect_all(ray, |hit| {
            if best.map(|b| hit.distance < b.distance).unwrap_or(true) { best = Some(*hit); }
        });
        best
    }
    /// Call `func` for every ray intersection (tris only).
    pub fn ray_intersect_all(&self, ray: &Ray, mut func: impl FnMut(&RayHit)) {
        if self.elem_type != ElemType::Tris { return; }
        for tri in 0..self.tris.len() {
            let v = self.tri_verts(tri);
            if let Some((distance, bary)) = ray_tri(ray, v[0], v[1], v[2]) {
                func(&RayHit {
                    normal: cross(sub(v[1], v[0]), sub(v[2], v[0])),
                    bary_coord: bary,
                    index: self.element(tri),
                    distance,
                });
            }
        }
    }
    /// Closest surface point; elements at or beyond `radius` ignored.
    pub fn closest_point(&self, point: [f32; 3], radius: f32) -> Option<ClosestPointResult> {
        let mut best: Option<(f32, ClosestPointResult)> = None;
        let mut consider = |index: i32, position: [f32; 3], bary: [f32; 3]| {
            let d = dist(point, position);
            if d < radius && best.map(|(bd, _)| d < bd).unwrap_or(true) {
                best = Some((d, ClosestPointResult {
                    position, bary_coord: bary, index: index as u32, geom_id: 0,
                }));
            }
        };
        match self.elem_type {
            ElemType::Points => {
                for (i, &p) in self.positions.iter().enumerate() {
                    consider(self.element(i), p, [0.0; 3]);
                }
            }
            ElemType::Edges => {
                for (i, e) in self.edges.iter().enumerate() {
                    let p = closest_on_segment(point,
                        self.positions[e[0] as usize], self.positions[e[1] as usize]);
                    consider(self.element(i), p, [0.0; 3]);
                }
            }
            ElemType::Tris => {
                for tri in 0..self.tris.len() {
                    let v = self.tri_verts(tri);
                    let (p, bary) = closest_on_triangle(point, v[0], v[1], v[2]);
                    consider(self.element(tri), p, bary);
                }
            }
        }
        best.map(|(_, result)| result)
    }
    /// Call `func` for every element within `radius`; returning false
    /// stops the query.
    pub fn range_query(&self, point: [f32; 3], radius: f32, mut func: impl FnMut(i32) -> bool) {
        let count = match self.elem_type {
            ElemType::Tris => self.tris.len(),
            ElemType::Points => self.positions.len(),
            ElemType::Edges => self.edges.len(),
        };
        for i in 0..count {
            let within = match self.elem_type {
                ElemType::Points => dist(point, self.positions[i]) <= radius,
                ElemType::Edges => {
                    let e = self.edges[i];
                    dist(point, closest_on_segment(point,
                        self.positions[e[0] as usize], self.positions[e[1] as usize])) <= radius
                }
                ElemType::Tris => {
                    let v = self.tri_verts(i);
                    dist(point, closest_on_triangle(point, v[0], v[1], v[2]).0) <= radius
                }
            };
            if within && !func(self.element(i)) { return; }
        }
    }
}
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dist(a: [f32; 3], b: [f32; 3]) -> f32 { dot(sub(a, b), sub(a, b)).sqrt() }
fn ray_tri(ray: &Ray, v0: [f32; 3], v1: [f32; 3], v2: [f32; 3]) -> Option<(f32, [f32; 3])> {
    let e1 = sub(v1, v0);
    let e2 = sub(v2, v0);
    let pvec = cross(ray.direction, e2);
    let det = dot(e1, pvec);
    if det.abs() < 1e-8 { return None; }
    let inv = 1.0 / det;
    let tvec = sub(ray.origin, v0);
    let u = dot(tvec, pvec) * inv;
    if !(0.0..=1.0).contains(&u) { return None; }
    let qvec = cross(tvec, e1);
    let v = dot(ray.direction, qvec) * inv;
    if v < 0.0 || u + v > 1.0 { return None; }
    let t = dot(e2, qvec) * inv;
    if t < 0.0 || t > ray.dist_max { None } else { Some((t, [1.0 - u - v, u, v])) }
}
fn closest_on_segment(p: [f32; 3], a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    let ab = sub(b, a);
    let denom = dot(ab, ab);
    let t = if denom > 0.0 { (dot(sub(p, a), ab) / denom).clamp(0.0, 1.0) } else { 0.0 };
    [a[0] + ab[0] * t, a[1] + ab[1] * t, a[2] + ab[2] * t]
}
fn closest_on_triangle(p: [f32; 3], v0: [f32; 3], v1: [f32; 3], v2: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    // Project onto the plane, clamp barycentrics, renormalize.
    let e1 = sub(v1, v0);
    let e2 = sub(v2, v0);
    let n = cross(e1, e2);
    let nl = dot(n, n).sqrt();
    if nl == 0.0 { return (v0, [1.0, 0.0, 0.0]); }
    let n = [n[0] / nl, n[1] / nl, n[2] / nl];
    let d = dot(sub(p, v0), n);
    let plane = [p[0] - n[0] * d, p[1] - n[1] * d, p[2] - n[2] * d];
    let w = sub(plane, v0);
    let (a, b, c) = (dot(e1, e1), dot(e1, e2), dot(e2, e2));
    let (d1, d2) = (dot(w, e1), dot(w, e2));
    let denom = a * c - b * b;
    let (mut u, mut v) = if denom != 0.0 {
        ((d1 * c - d2 * b) / denom, (d2 * a - d1 * b) / denom)
    } else { (0.0, 0.0) };
    u = u.clamp(0.0, 1.0);
    v = v.clamp(0.0, 1.0 - u);
    let bary = [1.0 - u - v, u, v];
    let point = [0, 1, 2].map(|i| v0[i] * bary[0] + v1[i] * bary[1] + v2[i] * bary[2]);
    (point, bary)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tris_points_edges() {
        let mesh = Mesh {
            vert_positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            corner_verts: vec![0, 1, 2],
            corner_tris: vec![[0, 1, 2]],
        };
        let tree = Tree::from_single_mesh(&mesh);
        let ray = Ray::new([0.25, 0.25, 1.0], [0.0, 0.0, -1.0]);
        let hit = tree.ray_intersect(&ray).unwrap();
        assert!((hit.distance - 1.0).abs() < 1e-6);
        assert_eq!(hit.position(&ray), [0.25, 0.25, 0.0]);
        let closest = tree.closest_point([0.25, 0.25, 2.0], f32::MAX).unwrap();
        assert_eq!(closest.position, [0.25, 0.25, 0.0]);
        let points = Tree::from_points(&mesh.vert_positions, &[2]);
        assert_eq!(points.closest_point([0.0, 0.9, 0.0], 1.0).unwrap().index, 2);
        let mut seen = Vec::new();
        points.range_query([0.0, 1.0, 0.0], 0.1, |i| { seen.push(i); true });
        assert_eq!(seen, vec![2]);
    }
}
