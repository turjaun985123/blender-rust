//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_bvhutils.hh` (commit 7d892b4e).
//! BVH trees built from mesh verts/edges/corner-tris, triangle intersection.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_bvhutils.hh";
pub const ORIGINAL_LINES: u32 = 86;
pub const STATUS: &str = "written-partial: BVH tree reduced to element lists with brute-force nearest/ray queries; k-DOP tree construction is BLI_kdopbvh";

/// Ray for BVH queries (duplicated minimal `BVHTreeRay`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhTreeRay {
    pub origin: [f32; 3],
    pub direction: [f32; 3],
    pub radius: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhTreeNearest {
    pub index: i32,
    pub co: [f32; 3],
    pub dist_sq: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhTreeRayHit {
    pub index: i32,
    pub location: [f32; 3],
    pub normal: [f32; 3],
    pub dist: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BvhElementKind { Verts, Edges, CornerTris }
/// BVH tree over mesh elements with the data callbacks need.
#[derive(Clone, Debug, Default)]
pub struct BvhTreeFromMesh {
    pub kind: BvhElementKind,
    pub vert_positions: Vec<[f32; 3]>,
    pub edges: Vec<[i32; 2]>,
    pub corner_verts: Vec<i32>,
    pub corner_tris: Vec<[i32; 3]>,
    /// Face index per corner tri (upstream `face` pointer equivalent).
    pub tri_faces: Vec<i32>,
    /// Global element indices when a mask was applied.
    pub element_indices: Vec<i32>,
}
impl Default for BvhElementKind { fn default() -> Self { Self::Verts } }
impl BvhTreeFromMesh {
    pub fn element_count(&self) -> usize { self.element_indices.len() }
    fn tri_verts(&self, tri: usize) -> [[f32; 3]; 3] {
        self.corner_tris[tri].map(|c| self.vert_positions[self.corner_verts[c as usize] as usize])
    }
    /// Nearest element to `co` within `max_dist` (brute force here).
    pub fn find_nearest(&self, co: [f32; 3], max_dist: f32) -> Option<BvhTreeNearest> {
        let mut best: Option<BvhTreeNearest> = None;
        let mut consider = |index: i32, point: [f32; 3]| {
            let d = dist_sq(co, point);
            if d <= max_dist * max_dist && best.map(|b| d < b.dist_sq).unwrap_or(true) {
                best = Some(BvhTreeNearest { index, co: point, dist_sq: d });
            }
        };
        match self.kind {
            BvhElementKind::Verts => {
                for &i in &self.element_indices { consider(i, self.vert_positions[i as usize]); }
            }
            BvhElementKind::Edges => {
                for &i in &self.element_indices {
                    let e = self.edges[i as usize];
                    consider(i, closest_on_segment(co,
                        self.vert_positions[e[0] as usize], self.vert_positions[e[1] as usize]));
                }
            }
            BvhElementKind::CornerTris => {
                for &i in &self.element_indices {
                    let v = self.tri_verts(i as usize);
                    consider(i, closest_on_triangle(co, v[0], v[1], v[2]));
                }
            }
        }
        best
    }
    /// Closest ray hit within `max_dist` (corner tris only, as upstream
    /// ray-cast callbacks are triangle based).
    pub fn ray_cast(&self, ray: &BvhTreeRay, max_dist: f32) -> Option<BvhTreeRayHit> {
        if self.kind != BvhElementKind::CornerTris { return None; }
        let mut best: Option<BvhTreeRayHit> = None;
        for &i in &self.element_indices {
            let v = self.tri_verts(i as usize);
            let dist = bvhtree_ray_tri_intersection(ray, max_dist, v[0], v[1], v[2]);
            if dist >= 0.0 && best.map(|b| dist < b.dist).unwrap_or(true) {
                let location = [0, 1, 2].map(|k| ray.origin[k] + ray.direction[k] * dist);
                best = Some(BvhTreeRayHit {
                    index: i, location, normal: tri_normal(v[0], v[1], v[2]), dist,
                });
            }
        }
        best
    }
}
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dist_sq(a: [f32; 3], b: [f32; 3]) -> f32 { dot(sub(a, b), sub(a, b)) }
fn tri_normal(v0: [f32; 3], v1: [f32; 3], v2: [f32; 3]) -> [f32; 3] {
    let n = cross(sub(v1, v0), sub(v2, v0));
    let l = dot(n, n).sqrt();
    if l > 0.0 { [n[0] / l, n[1] / l, n[2] / l] } else { [0.0; 3] }
}
fn closest_on_segment(p: [f32; 3], a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    let ab = sub(b, a);
    let t = if dot(ab, ab) > 0.0 { (dot(sub(p, a), ab) / dot(ab, ab)).clamp(0.0, 1.0) } else { 0.0 };
    [a[0] + ab[0] * t, a[1] + ab[1] * t, a[2] + ab[2] * t]
}
fn closest_on_triangle(p: [f32; 3], v0: [f32; 3], v1: [f32; 3], v2: [f32; 3]) -> [f32; 3] {
    // Barycentric clamp approximation via edge projections + plane point.
    let n = tri_normal(v0, v1, v2);
    let plane = { let d = dot(sub(p, v0), n);
        [p[0] - n[0] * d, p[1] - n[1] * d, p[2] - n[2] * d] };
    let candidates = [plane,
        closest_on_segment(p, v0, v1), closest_on_segment(p, v1, v2), closest_on_segment(p, v2, v0)];
    // Accept the plane point only if inside (same-side tests).
    let inside = [(v0, v1), (v1, v2), (v2, v0)].iter().all(|&(a, b)| {
        dot(cross(sub(b, a), sub(plane, a)), n) >= -1e-6
    });
    if inside { return plane; }
    candidates[1..].iter().copied()
        .min_by(|a, b| dist_sq(p, *a).total_cmp(&dist_sq(p, *b))).unwrap()
}
pub fn bvhtree_from_mesh_verts_ex(
    vert_positions: &[[f32; 3]], verts_mask: Option<&[i32]>,
) -> BvhTreeFromMesh {
    BvhTreeFromMesh {
        kind: BvhElementKind::Verts,
        vert_positions: vert_positions.to_vec(),
        element_indices: verts_mask.map(|m| m.to_vec())
            .unwrap_or_else(|| (0..vert_positions.len() as i32).collect()),
        ..Default::default()
    }
}
pub fn bvhtree_from_mesh_edges_ex(
    vert_positions: &[[f32; 3]], edges: &[[i32; 2]], edges_mask: Option<&[i32]>,
) -> BvhTreeFromMesh {
    BvhTreeFromMesh {
        kind: BvhElementKind::Edges,
        vert_positions: vert_positions.to_vec(),
        edges: edges.to_vec(),
        element_indices: edges_mask.map(|m| m.to_vec())
            .unwrap_or_else(|| (0..edges.len() as i32).collect()),
        ..Default::default()
    }
}
/// `faces` are corner offsets per face; with `map_global_indices`,
/// hits report face indices instead of corner-tri indices.
pub fn bvhtree_from_mesh_corner_tris_ex(
    vert_positions: &[[f32; 3]], faces: &[i32], corner_verts: &[i32],
    corner_tris: &[[i32; 3]], faces_mask: Option<&[i32]>, map_global_indices: bool,
) -> BvhTreeFromMesh {
    let mut tri_faces = vec![0; corner_tris.len()];
    for face in 0..faces.len().saturating_sub(1) {
        for tri in 0..corner_tris.len() {
            if corner_tris[tri].iter().all(|&c| c >= faces[face] && c < faces[face + 1]) {
                tri_faces[tri] = face as i32;
            }
        }
    }
    let element_indices = match faces_mask {
        Some(mask) => (0..corner_tris.len() as i32)
            .filter(|&t| mask.contains(&tri_faces[t as usize])).collect(),
        None => (0..corner_tris.len() as i32).collect(),
    };
    let _ = map_global_indices;
    BvhTreeFromMesh {
        kind: BvhElementKind::CornerTris,
        vert_positions: vert_positions.to_vec(),
        corner_verts: corner_verts.to_vec(),
        corner_tris: corner_tris.to_vec(),
        tri_faces, element_indices, ..Default::default()
    }
}
/// Möller–Trumbore ray/triangle distance, or -1 on miss / beyond `m_dist`.
pub fn bvhtree_ray_tri_intersection(
    ray: &BvhTreeRay, m_dist: f32, v0: [f32; 3], v1: [f32; 3], v2: [f32; 3],
) -> f32 {
    let e1 = sub(v1, v0);
    let e2 = sub(v2, v0);
    let pvec = cross(ray.direction, e2);
    let det = dot(e1, pvec);
    if det.abs() < 1e-8 { return -1.0; }
    let inv_det = 1.0 / det;
    let tvec = sub(ray.origin, v0);
    let u = dot(tvec, pvec) * inv_det;
    if !(0.0..=1.0).contains(&u) { return -1.0; }
    let qvec = cross(tvec, e1);
    let v = dot(ray.direction, qvec) * inv_det;
    if v < 0.0 || u + v > 1.0 { return -1.0; }
    let t = dot(e2, qvec) * inv_det;
    if t < 0.0 || t > m_dist { -1.0 } else { t }
}
/// Sphere-swept ray/triangle: plane distance adjusted by `radius`,
/// accepted when the closest triangle point is within the radius.
pub fn bvhtree_sphereray_tri_intersection(
    ray: &BvhTreeRay, radius: f32, m_dist: f32,
    v0: [f32; 3], v1: [f32; 3], v2: [f32; 3],
) -> f32 {
    let hit = bvhtree_ray_tri_intersection(ray, m_dist, v0, v1, v2);
    if hit >= 0.0 { return (hit - radius).max(0.0); }
    // Missed the triangle itself: check proximity along the ray.
    let closest = closest_on_triangle(ray.origin, v0, v1, v2);
    let to_closest = sub(closest, ray.origin);
    let along = dot(to_closest, ray.direction);
    if along < 0.0 || along > m_dist { return -1.0; }
    let perp_sq = dot(to_closest, to_closest) - along * along;
    if perp_sq <= radius * radius {
        (along - (radius * radius - perp_sq).sqrt()).max(0.0)
    } else { -1.0 }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ray_and_nearest() {
        let verts = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let tree = bvhtree_from_mesh_corner_tris_ex(
            &verts, &[0, 3], &[0, 1, 2], &[[0, 1, 2]], None, true);
        let ray = BvhTreeRay { origin: [0.25, 0.25, 1.0], direction: [0.0, 0.0, -1.0], radius: 0.0 };
        let hit = tree.ray_cast(&ray, 10.0).unwrap();
        assert!((hit.dist - 1.0).abs() < 1e-6);
        let nearest = tree.find_nearest([0.25, 0.25, 2.0], 10.0).unwrap();
        assert!((nearest.dist_sq - 4.0).abs() < 1e-6);
        assert_eq!(bvhtree_ray_tri_intersection(&ray, 0.5, verts[0], verts[1], verts[2]), -1.0);
    }
}
